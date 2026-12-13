use crate::{
    catalog::Marker,
    import::{chromosome, Build},
};
use md5::{Digest, Md5};
use noodles::{cram, fasta, sam};
use sam::header::record::value::map::reference_sequence::md5_checksum::Md5Checksum;
use serde::Serialize;
use std::{
    collections::HashMap,
    io,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc, OnceLock,
    },
};

#[derive(Clone, Debug, Serialize)]
pub struct Target {
    pub id: String,
    pub coordinate: String,
    pub depth: u64,
    pub bases: [u64; 4],
    /// The genotype the reads support, such as "AG", when they are clear enough.
    pub call: Option<String>,
    /// Genotype quality: how sure the call is, on the Phred scale (20 = 1 in 100 wrong).
    pub quality: u8,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Merge {
    /// Positions where the raw data file had no result and the reads gave one.
    pub filled: usize,
    /// Positions where the reads and the raw data file agree.
    pub confirmed: usize,
    /// Positions where they disagree. The raw data file is kept there.
    pub conflicts: usize,
    /// False when the CRAM and the raw data file use different reference builds.
    pub applied: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct Coverage {
    pub build: Build,
    pub reads: u64,
    pub targets: Vec<Target>,
    /// Positions read, including score variants not shown in `targets`.
    #[serde(default)]
    pub sites: usize,
    /// Positions with a confident genotype.
    #[serde(default)]
    pub called: usize,
    /// Median read depth over all positions read.
    #[serde(default)]
    pub median_depth: u64,
    #[serde(default)]
    pub merge: Merge,
}

/// Fewest reads for a genotype call.
pub const MIN_DEPTH: u64 = 8;
/// Lowest genotype quality for a call (1 in 100 wrong).
pub const MIN_QUALITY: u8 = 20;

/// Calls a genotype from base counts at one position.
///
/// The two most frequent bases are the candidate alleles. Each read is taken
/// to show the true base with error 1 %, the floor the quality filter allows.
/// The three genotypes get equal prior weight; the quality is the Phred-scaled
/// chance that the best genotype is wrong.
pub fn genotype(bases: [u64; 4]) -> (Option<String>, u8) {
    let depth: u64 = bases.iter().sum();
    if depth == 0 {
        return (None, 0);
    }
    let mut order = [0usize, 1, 2, 3];
    order.sort_by(|a, b| bases[*b].cmp(&bases[*a]).then(a.cmp(b)));
    let (a, b) = (order[0], order[1]);
    let (na, nb) = (bases[a] as f64, bases[b] as f64);
    let other = depth as f64 - na - nb;
    let error: f64 = 0.01;
    let right = (1.0 - error).ln();
    let wrong = (error / 3.0).ln();
    let half = (0.5 - error / 3.0).ln();
    let logs = [
        na * right + (nb + other) * wrong,
        (na + nb) * half + other * wrong,
        nb * right + (na + other) * wrong,
    ];
    let best = logs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let weights: Vec<f64> = logs.iter().map(|l| (l - best).exp()).collect();
    let total: f64 = weights.iter().sum();
    let (index, top) = weights
        .iter()
        .enumerate()
        .max_by(|x, y| x.1.total_cmp(y.1))
        .expect("three genotypes");
    let wrong_chance = (1.0 - top / total).max(1e-10);
    let quality = (-10.0 * wrong_chance.log10()).round().clamp(0.0, 99.0) as u8;
    if depth < MIN_DEPTH || quality < MIN_QUALITY {
        return (None, quality);
    }
    let letters = b"ACGT";
    let mut call = match index {
        0 => [letters[a], letters[a]],
        1 => [letters[a], letters[b]],
        _ => [letters[b], letters[b]],
    };
    call.sort_unstable();
    (Some(String::from_utf8_lossy(&call).into_owned()), quality)
}

fn complement_call(call: &str) -> String {
    let mut bases: Vec<char> = call
        .chars()
        .map(|b| match b {
            'A' => 'T',
            'T' => 'A',
            'C' => 'G',
            'G' => 'C',
            other => other,
        })
        .collect();
    bases.sort_unstable();
    bases.into_iter().collect()
}

fn sorted(call: &str) -> String {
    let mut bases: Vec<char> = call.chars().collect();
    bases.sort_unstable();
    bases.into_iter().collect()
}

/// The raw data with genotypes from the reads added where the file has none,
/// and the counts of filled, confirmed, and conflicting positions in `coverage`.
///
/// The raw data file wins where both have a call: its genotypes come from a
/// validated array, and a disagreement is reported rather than resolved.
pub fn merge(data: &crate::import::Import, coverage: &mut Coverage) -> crate::import::Import {
    let mut merged = data.clone();
    coverage.merge = Merge::default();
    if data.build != Some(coverage.build) {
        return merged;
    }
    coverage.merge.applied = true;
    let reverse = data.strand == "Rückwärtsstrang";
    let mut index: HashMap<(String, u32), usize> = HashMap::new();
    for (i, row) in merged.rows.iter().enumerate() {
        index.entry((row.chromosome.clone(), row.position)).or_insert(i);
    }
    for target in &coverage.targets {
        let Some(call) = &target.call else { continue };
        let Some((chrom, position)) = target.coordinate.split_once(':') else {
            continue;
        };
        let Ok(position) = position.parse::<u32>() else { continue };
        let call = if reverse { complement_call(call) } else { call.clone() };
        match index.get(&(chrom.to_owned(), position)) {
            Some(&i) => match &merged.rows[i].alleles {
                Some(existing) if sorted(existing) == call => coverage.merge.confirmed += 1,
                Some(_) => coverage.merge.conflicts += 1,
                None => {
                    merged.rows[i].alleles = Some(call);
                    coverage.merge.filled += 1;
                }
            },
            None => {
                index.insert((chrom.to_owned(), position), merged.rows.len());
                merged.rows.push(crate::import::Variant {
                    id: target.id.clone(),
                    chromosome: chrom.to_owned(),
                    position,
                    alleles: Some(call),
                });
                coverage.merge.filled += 1;
            }
        }
    }
    merged
}

/// What a CRAM header says about the reference it was made with.
#[derive(Clone, Debug, Serialize)]
pub struct Reference {
    /// Recognized from the lengths of chromosomes 1 and 2.
    pub build: Option<Build>,
    /// Whether chromosomes are named `chr1` rather than `1`.
    pub prefixed: bool,
    /// The assembly name (`AS`) of chromosome 1, if recorded.
    pub assembly: Option<String>,
    /// Where the reference came from (`UR`) for chromosome 1, if recorded.
    pub source: Option<String>,
    /// The MD5 checksum (`M5`) of chromosome 1, if recorded.
    pub md5: Option<String>,
    pub sequences: usize,
}

/// Reads only the CRAM header and reports the reference it names.
pub fn reference(cram: impl io::Read) -> Result<Reference, String> {
    use sam::header::record::value::map::reference_sequence::tag::{
        ASSEMBLY_ID, MD5_CHECKSUM, URI,
    };
    let header = cram::io::Reader::new(cram)
        .read_header()
        .map_err(|_| "Die CRAM-Datei konnte nicht gelesen werden.")?;
    let sequences = header.reference_sequences();
    let length = |names: [&[u8]; 2]| {
        sequences
            .iter()
            .find(|(name, _)| names.contains(&name.as_slice()))
            .map(|(_, entry)| entry.length().get())
    };
    let build = match (length([b"1", b"chr1"]), length([b"2", b"chr2"])) {
        (Some(249250621), Some(243199373)) => Some(Build::Grch37),
        (Some(248956422), Some(242193529)) => Some(Build::Grch38),
        _ => None,
    };
    let first = sequences
        .iter()
        .find(|(name, _)| matches!(name.as_slice(), b"1" | b"chr1"));
    let field = |tag| {
        first
            .and_then(|(_, entry)| entry.other_fields().get(&tag))
            .map(|value| String::from_utf8_lossy(value).into_owned())
    };
    Ok(Reference {
        build,
        prefixed: first.is_some_and(|(name, _)| name.starts_with(b"chr")),
        assembly: field(ASSEMBLY_ID),
        source: field(URI),
        md5: field(MD5_CHECKSUM),
        sequences: sequences.len(),
    })
}

const READ_ERROR: &str =
    "CRAM konnte mit dieser lokalen Referenz nicht vollständig gelesen werden.";

type ReferenceDictionary = HashMap<Vec<u8>, (usize, Option<Vec<u8>>)>;

struct CheckedReference<A> {
    source: A,
    dictionary: Arc<OnceLock<ReferenceDictionary>>,
}

impl<A: fasta::repository::Adapter> fasta::repository::Adapter for CheckedReference<A> {
    fn get(&mut self, name: &[u8]) -> Option<io::Result<fasta::Record>> {
        let record = self.source.get(name)?;
        Some(record.and_then(|record| {
            let invalid = || io::Error::new(io::ErrorKind::InvalidData, "CRAM reference mismatch");
            let (length, checksum) = self
                .dictionary
                .get()
                .and_then(|dict| dict.get(name))
                .ok_or_else(invalid)?;
            let sequence = record.sequence().as_ref();
            if sequence.len() != *length {
                return Err(invalid());
            }
            if let Some(expected) = checksum {
                let mut digest = Md5::new();
                let mut buffer = [0u8; 8192];
                for chunk in sequence.chunks(buffer.len()) {
                    buffer[..chunk.len()].copy_from_slice(chunk);
                    buffer[..chunk.len()].make_ascii_uppercase();
                    digest.update(&buffer[..chunk.len()]);
                }
                if !Md5Checksum::from(<[u8; 16]>::from(digest.finalize()))
                    .to_string()
                    .as_bytes()
                    .eq_ignore_ascii_case(expected)
                {
                    return Err(invalid());
                }
            }
            Ok(record)
        }))
    }
}

/// Measures catalog marker coverage in a CRAM file.
///
/// `reference` is an uncompressed FASTA and `index` its `.fai` index. Both are
/// read with random access, so only the requested regions are loaded. Without
/// a `.fai` the FASTA is read once to build the index. With a
/// `.crai` index only the containers around each marker are decoded;
/// without one the whole CRAM is read once.
pub fn coverage<R, F>(
    cram: R,
    mut reference: F,
    index: Option<impl io::Read>,
    crai: Option<impl io::Read>,
    markers: &[Marker],
    cancel: &AtomicBool,
) -> Result<Coverage, String>
where
    R: io::Read + io::Seek,
    F: io::BufRead + io::Seek + Send + Sync + 'static,
{
    const CRAI_ERROR: &str = "Der .crai-Index konnte nicht gelesen werden.";
    let crai = crai
        .map(|source| cram::crai::io::Reader::new(source).read_index())
        .transpose()
        .map_err(|_| CRAI_ERROR)?;
    use fasta::repository::adapters::IndexedReader;
    const FASTA_ERROR: &str =
        "Die FASTA-Datei konnte nicht gelesen werden. Sie muss entpackt sein und gleich lange Zeilen haben.";
    const REFERENCE_ERROR: &str =
        "Eine lokale FASTA-Datei mit zugehörigem .fai-Index ist erforderlich.";
    let index = match index {
        Some(index) => fasta::fai::io::Reader::new(io::BufReader::new(index))
            .read_index()
            .map_err(|_| REFERENCE_ERROR)?,
        None => {
            let mut indexer = fasta::io::Indexer::new(&mut reference);
            let mut records = Vec::new();
            loop {
                if cancel.load(Relaxed) {
                    return Err("CRAM-Auswertung abgebrochen.".into());
                }
                match indexer.index_record() {
                    Ok(Some(record)) => records.push(record),
                    Ok(None) => break,
                    Err(_) => return Err(FASTA_ERROR.into()),
                }
            }
            if records.is_empty() {
                return Err(FASTA_ERROR.into());
            }
            reference.seek(io::SeekFrom::Start(0)).map_err(|_| FASTA_ERROR)?;
            fasta::fai::Index::from(records)
        }
    };
    let reference = fasta::io::IndexedReader::new(reference, index);
    let dictionary = Arc::new(OnceLock::new());
    let mut reader = cram::io::reader::Builder::default()
        .set_reference_sequence_repository(fasta::Repository::new(CheckedReference {
            source: IndexedReader::new(reference),
            dictionary: dictionary.clone(),
        }))
        .build_from_reader(cram);
    let header = reader.read_header().map_err(|_| READ_ERROR)?;
    use sam::header::record::value::map::reference_sequence::tag::MD5_CHECKSUM;
    dictionary
        .set(
            header
                .reference_sequences()
                .iter()
                .map(|(name, entry)| {
                    let checksum = entry
                        .other_fields()
                        .get(&MD5_CHECKSUM)
                        .map(|value| value.to_vec());
                    (name.to_vec(), (entry.length().get(), checksum))
                })
                .collect(),
        )
        .map_err(|_| READ_ERROR)?;
    let chr1: Vec<_> = header
        .reference_sequences()
        .iter()
        .filter(|(name, _)| matches!(name.as_slice(), b"1" | b"chr1"))
        .map(|(_, data)| data.length().get())
        .collect();
    let chr2: Vec<_> = header
        .reference_sequences()
        .iter()
        .filter(|(name, _)| matches!(name.as_slice(), b"2" | b"chr2"))
        .map(|(_, data)| data.length().get())
        .collect();
    let build = match (chr1.as_slice(), chr2.as_slice()) {
        ([249250621], [243199373]) => Build::Grch37,
        ([248956422], [242193529]) => Build::Grch38,
        _ => return Err(
            "Die CRAM-Referenz entspricht anhand der Chromosomenlängen keinem unterstützten Build."
                .into(),
        ),
    };
    let mut sites = Vec::new();
    // Chromosome name → index of its first reference sequence, e.g. "1" for "chr1".
    let mut contigs: HashMap<String, usize> = HashMap::new();
    for (index, (key, sequence)) in header.reference_sequences().iter().enumerate() {
        if let Some(name) = std::str::from_utf8(key.as_ref()).ok().and_then(chromosome) {
            // The haplogroup tree counts positions on rCRS; the old hg19
            // chrM (16,571 bases, another sequence) is left out.
            if name == "MT" && sequence.length().get() != 16_569 {
                continue;
            }
            contigs.entry(name).or_insert(index);
        }
    }
    let mut seen = std::collections::HashSet::new();
    for marker in markers {
        if let Some(&index) = contigs.get(&marker.2) {
            let pos = if build == Build::Grch37 {
                marker.3
            } else {
                marker.4
            } as usize;
            if pos == 0 || !seen.insert((index, pos)) {
                continue;
            }
            sites.push((
                index,
                pos,
                Target {
                    id: marker.0.clone(),
                    coordinate: format!("{}:{pos}", marker.2),
                    depth: 0,
                    bases: [0; 4],
                    call: None,
                    quality: 0,
                },
            ));
        }
    }
    sites.sort_by_key(|(reference, position, _)| (*reference, *position));
    let reads = match &crai {
        None => count(reader.records(&header), &mut sites, cancel)?,
        Some(crai) => {
            // Nearby positions share one query, so a CRAM is decoded about
            // once even for tens of thousands of positions. The ancestry sets
            // alone put a site every 55 kb on average, so wide gaps are rare
            // and a generous limit costs few extra reads but saves hundreds
            // of queries (each one slow in WebKit).
            const GAP: usize = 2_000_000;
            let mut reads = 0;
            let mut start = 0;
            while start < sites.len() {
                let mut end = start;
                while end + 1 < sites.len()
                    && sites[end + 1].0 == sites[start].0
                    && sites[end + 1].1 - sites[end].1 <= GAP
                {
                    end += 1;
                }
                let (reference, first, _) = sites[start];
                let last = sites[end].1;
                let name = header
                    .reference_sequences()
                    .get_index(reference)
                    .map(|(name, _)| name.clone())
                    .ok_or(READ_ERROR)?;
                let from = noodles::core::Position::new(first).ok_or(READ_ERROR)?;
                let to = noodles::core::Position::new(last).ok_or(READ_ERROR)?;
                let region = noodles::core::Region::new(name, from..=to);
                let query = reader.query(&header, crai, &region).map_err(|_| READ_ERROR)?;
                // Each query counts only its own positions, so a read that
                // covers positions of two queries is counted once for each.
                reads += count(query.records(), &mut sites[start..=end], cancel)?;
                start = end + 1;
            }
            reads
        }
    };
    let mut targets: Vec<Target> = sites.into_iter().map(|(_, _, t)| t).collect();
    for target in &mut targets {
        let (call, quality) = genotype(target.bases);
        target.call = call;
        target.quality = quality;
    }
    let mut depths: Vec<u64> = targets.iter().map(|t| t.depth).collect();
    depths.sort_unstable();
    Ok(Coverage {
        build,
        reads,
        sites: targets.len(),
        called: targets.iter().filter(|t| t.call.is_some()).count(),
        median_depth: depths.get(depths.len() / 2).copied().unwrap_or(0),
        merge: Merge::default(),
        targets,
    })
}

fn count(
    records: impl Iterator<Item = io::Result<sam::alignment::RecordBuf>>,
    sites: &mut [(usize, usize, Target)],
    cancel: &AtomicBool,
) -> Result<u64, String> {
    let mut by_reference: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    for (index, (reference, position, _)) in sites.iter().enumerate() {
        by_reference
            .entry(*reference)
            .or_default()
            .push((*position, index));
    }
    for entries in by_reference.values_mut() {
        entries.sort_unstable();
    }
    let mut reads = 0;
    for item in records {
        if cancel.load(Relaxed) {
            return Err("CRAM-Auswertung abgebrochen.".into());
        }
        let read = item.map_err(|_| READ_ERROR)?;
        reads += 1;
        let flags = read.flags();
        if flags.is_unmapped()
            || flags.is_secondary()
            || flags.is_supplementary()
            || flags.is_duplicate()
            || flags.is_qc_fail()
        {
            continue;
        }
        if !read.mapping_quality().is_some_and(|q| q.get() >= 30) {
            continue;
        }
        let Some(reference) = read.reference_sequence_id() else {
            continue;
        };
        let Some(targets) = by_reference.get(&reference) else {
            continue;
        };
        let Some(start) = read.alignment_start() else {
            continue;
        };
        let mut genome = start.get();
        let mut offset = 0usize;
        let sequence = read.sequence();
        let quality: &[u8] = read.quality_scores().as_ref();
        for op in read.cigar().as_ref() {
            let reference = op.kind().consumes_reference();
            let query = op.kind().consumes_read();
            let end = if reference {
                genome.checked_add(op.len()).ok_or(READ_ERROR)?
            } else {
                genome
            };
            if reference && query {
                let before = targets.partition_point(|(position, _)| *position < genome);
                for &(position, index) in targets[before..]
                    .iter()
                    .take_while(|(position, _)| *position < end)
                {
                    let base = offset.checked_add(position - genome).ok_or(READ_ERROR)?;
                    if quality.get(base).is_some_and(|q| *q != 255 && *q >= 20) {
                        if let Some(index_base) = sequence.get(base).and_then(|base| {
                            b"ACGT".iter().position(|b| *b == base.to_ascii_uppercase())
                        }) {
                            sites[index].2.depth += 1;
                            sites[index].2.bases[index_base] += 1;
                        }
                    }
                }
            }
            genome = end;
            if query {
                offset = offset.checked_add(op.len()).ok_or(READ_ERROR)?;
            }
        }
    }
    Ok(reads)
}

#[cfg(test)]
mod tests {
    use super::*;
    use noodles::{
        core::Position,
        sam::alignment::{
            io::Write,
            record::{
                cigar::{op::Kind, Op},
                Flags, MappingQuality,
            },
            record_buf::Sequence,
            RecordBuf,
        },
    };
    use std::fs;

    #[test]
    fn calls_genotypes_from_base_counts() {
        assert_eq!(genotype([0, 0, 0, 0]), (None, 0));
        assert_eq!(genotype([12, 0, 0, 0]).0.as_deref(), Some("AA"));
        assert_eq!(genotype([0, 7, 6, 0]).0.as_deref(), Some("CG"));
        assert_eq!(genotype([1, 0, 0, 14]).0.as_deref(), Some("TT"));
        // Too few reads for a call, however clear.
        assert_eq!(genotype([5, 0, 0, 0]).0, None);
        // One read of nine for the second base is too unclear to call.
        assert_eq!(genotype([8, 0, 1, 0]).0, None);
        assert!(genotype([20, 0, 0, 0]).1 >= 50);
    }

    #[test]
    fn merges_calls_into_raw_data() {
        use crate::import::{Import, Variant};
        let row = |id: &str, position, alleles: Option<&str>| Variant {
            id: id.into(),
            chromosome: "1".into(),
            position,
            alleles: alleles.map(Into::into),
        };
        let data = Import {
            build: Some(Build::Grch37),
            assumed_build: false,
            source: None,
            format: "test",
            strand: "Vorwärtsstrang",
            rows: vec![row("rs1", 10, Some("GA")), row("rs2", 20, None), row("rs3", 30, Some("CC"))],
            skipped: 0,
        };
        let target = |id: &str, position: u32, call: &str| Target {
            id: id.into(),
            coordinate: format!("1:{position}"),
            depth: 20,
            bases: [0; 4],
            call: Some(call.into()),
            quality: 60,
        };
        let mut coverage = Coverage {
            build: Build::Grch37,
            reads: 0,
            targets: vec![target("rs1", 10, "AG"), target("rs2", 20, "TT"), target("rs3", 30, "CT"), target("rs4", 40, "AA")],
            sites: 4,
            called: 4,
            median_depth: 20,
            merge: Merge::default(),
        };
        let merged = merge(&data, &mut coverage);
        assert!(coverage.merge.applied);
        assert_eq!((coverage.merge.filled, coverage.merge.confirmed, coverage.merge.conflicts), (2, 1, 1));
        assert_eq!(merged.rows[1].alleles.as_deref(), Some("TT"));
        assert_eq!(merged.rows[2].alleles.as_deref(), Some("CC"), "the raw data file wins");
        assert_eq!(merged.rows[3].id, "rs4");
        coverage.build = Build::Grch38;
        assert_eq!(merge(&data, &mut coverage).rows.len(), 3);
        assert!(!coverage.merge.applied);
    }

    #[test]
    fn rejects_mismatched_reference_checksum() {
        use fasta::repository::Adapter;
        let name = b"chr1";
        let references = vec![fasta::Record::new(
            fasta::record::Definition::new("chr1", None),
            fasta::record::Sequence::from(b"acgt".to_vec()),
        )];
        let reference = |checksum: &str| CheckedReference {
            source: references.clone(),
            dictionary: Arc::new(OnceLock::from(HashMap::from([(
                name.to_vec(),
                (4, Some(checksum.as_bytes().to_vec())),
            )]))),
        };
        assert!(reference("f1f8f4bf413b16ad135722aa4591043e")
            .get(name)
            .unwrap()
            .is_ok());
        assert!(reference("00000000000000000000000000000000")
            .get(name)
            .unwrap()
            .is_err());
    }

    #[test]
    fn measures_only_high_quality_bases_from_local_cram() {
        let directory = tempfile::tempdir().unwrap();
        let cram = directory.path().join("synthetic.cram");
        let fasta = directory.path().join("reference.fa");
        fs::write(&fasta, ">chr22\nACCTAGGA\n").unwrap();
        fs::write(
            directory.path().join("reference.fa.fai"),
            "chr22\t8\t7\t8\t9\n",
        )
        .unwrap();
        let references = vec![fasta::Record::new(
            fasta::record::Definition::new("chr22", None),
            fasta::record::Sequence::from(b"ACCTAGGA".to_vec()),
        )];
        let reference_entry = |length: usize| {
            use sam::header::record::value::map::reference_sequence::tag::MD5_CHECKSUM;
            use sam::header::record::value::{map::ReferenceSequence, Map};
            let mut entry = Map::<ReferenceSequence>::new(length.try_into().unwrap());
            // No alignments use these dictionary entries. Their lengths select GRCh37.
            entry
                .other_fields_mut()
                .insert(MD5_CHECKSUM, "00000000000000000000000000000000".into());
            entry
        };
        let header =
            sam::Header::builder()
                .add_reference_sequence("chr1", reference_entry(249250621))
                .add_reference_sequence("chr2", reference_entry(243199373))
                .add_reference_sequence(
                    "chr22",
                    sam::header::record::value::Map::<
                        sam::header::record::value::map::ReferenceSequence,
                    >::new(8.try_into().unwrap()),
                )
                .build();
        let mut buffer = Vec::new();
        let repo = fasta::Repository::new(references);
        let mut writer = cram::io::writer::Builder::default()
            .set_reference_sequence_repository(repo)
            .build_from_writer(&mut buffer);
        writer.write_header(&header).unwrap();
        for (bases, flag, quality) in [
            (b"ACCTAGGA", Flags::empty(), 40),
            (b"AGCTAGGA", Flags::empty(), 40),
            (b"AGCTAGGA", Flags::DUPLICATE, 40),
            (b"ATCTAGGA", Flags::empty(), 10),
        ] {
            let read = RecordBuf::builder()
                .set_flags(flag)
                .set_reference_sequence_id(2)
                .set_alignment_start(Position::MIN)
                .set_mapping_quality(MappingQuality::new(60).unwrap())
                .set_cigar([Op::new(Kind::Match, 8)].into_iter().collect())
                .set_sequence(Sequence::from(bases.as_slice()))
                .set_quality_scores([quality; 8].into_iter().collect())
                .build();
            writer.write_alignment_record(&header, &read).unwrap();
        }
        writer.try_finish(&header).unwrap();
        drop(writer);
        fs::write(&cram, buffer).unwrap();
        let markers = [Marker(
            "synthetic".into(),
            "TEST".into(),
            "22".into(),
            2,
            0,
            "CG".into(),
        )];
        let cancel = AtomicBool::new(false);
        let crai = directory.path().join("synthetic.cram.crai");
        cram::crai::fs::write(&crai, &cram::fs::index(&cram).unwrap()).unwrap();
        let open = |path: &std::path::Path| fs::File::open(path).unwrap();
        let run_with = |crai: Option<fs::File>| {
            coverage(
                open(&cram),
                io::BufReader::new(open(&fasta)),
                Some(open(&directory.path().join("reference.fa.fai"))),
                crai,
                &markers,
                &cancel,
            )
        };
        let run = || run_with(None);
        let named = reference(open(&cram)).unwrap();
        assert_eq!(named.build, Some(Build::Grch37));
        assert!(named.prefixed);
        assert_eq!(named.md5.as_deref(), Some("00000000000000000000000000000000"));
        assert_eq!(named.sequences, 3);
        let result = run().unwrap();
        let indexed = run_with(Some(open(&crai))).unwrap();
        // Without a .fai the FASTA is indexed on the fly.
        let unindexed = coverage(
            open(&cram),
            io::BufReader::new(open(&fasta)),
            None::<fs::File>,
            Some(open(&crai)),
            &markers,
            &cancel,
        )
        .unwrap();
        assert_eq!(unindexed.targets[0].bases, [0, 1, 1, 0]);
        assert_eq!(indexed.reads, 4);
        assert_eq!(indexed.targets[0].depth, 2);
        assert_eq!(indexed.targets[0].bases, [0, 1, 1, 0]);
        // Keeps the synthetic files for the browser test in e2e/cram.spec.ts.
        if let Some(target) = std::env::var_os("ROOTS_KEEP_CRAM") {
            let target = std::path::Path::new(&target);
            fs::create_dir_all(target).unwrap();
            for name in [
                "synthetic.cram",
                "synthetic.cram.crai",
                "reference.fa",
                "reference.fa.fai",
            ] {
                fs::copy(directory.path().join(name), target.join(name)).unwrap();
            }
        }
        assert_eq!(result.reads, 4);
        assert_eq!(result.targets[0].depth, 2);
        assert_eq!(result.targets[0].bases, [0, 1, 1, 0]);
        fs::write(&fasta, ">chr22\nTCCTAGGA\n").unwrap();
        assert!(run().is_err());
    }
}
