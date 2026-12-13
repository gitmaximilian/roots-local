use roots_core::{analysis, catalog::Catalog, clinical, cram, external, import, lineage, report};
use std::{env, fs::File, io::BufReader, path::Path, sync::atomic::AtomicBool};

fn open(path: impl AsRef<Path>) -> Result<File, String> {
    File::open(path).map_err(|_| "File could not be opened.".into())
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let [Some(input), Some(output)] = [args.next(), args.next()] else {
        return Err("Usage: roots-check <raw-data> <report.pdf> [--synthetic] [--german] [--short] [--include-calls] [--include-clinical] [--catalog <package> <public-key>] [--clinvar <vcf> [--clingen <csv>]] [--parents <first> <second>] [--cram <cram> <indexed-fasta>] [--lineage <summary-json> [--include-lineage]]".into());
    };
    let mut example = false;
    let mut language = roots_core::locale::Language::En;
    let mut include_calls = false;
    let mut include_clinical = false;
    let mut include_lineage = false;
    let mut short = false;
    let mut pass = false;
    let mut test_qr = false;
    let mut model_json: Option<std::ffi::OsString> = None;
    let mut catalog = None;
    let mut clinvar = None;
    let mut clingen = None;
    let mut parents = None;
    let mut sequencing = None;
    let mut maternal = None;
    let mut partner = None;
    while let Some(option) = args.next() {
        match option.to_str() {
            Some("--synthetic") if !example => example = true,
            Some("--german") => language = roots_core::locale::Language::De,
            Some("--include-calls") => include_calls = true,
            Some("--include-clinical") => include_clinical = true,
            Some("--include-lineage") => include_lineage = true,
            Some("--short") => short = true,
            Some("--pass") => pass = true,
            Some("--test-qr") => test_qr = true,
            Some("--model-json") if model_json.is_none() => {
                model_json = Some(args.next().ok_or("Missing model JSON path.")?);
            }
            Some("--clinvar") if clinvar.is_none() => {
                clinvar = Some(args.next().ok_or("Missing ClinVar VCF file.")?);
            }
            Some("--clingen") if clingen.is_none() => {
                clingen = Some(args.next().ok_or("Missing ClinGen CSV file.")?);
            }
            Some("--parents") if parents.is_none() => {
                let first = args.next().ok_or("Missing first parent file.")?;
                let second = args.next().ok_or("Missing second parent file.")?;
                parents = Some((first, second));
            }
            Some("--cram") if sequencing.is_none() => {
                let path = args.next().ok_or("Missing CRAM file.")?;
                let reference = args.next().ok_or("Missing indexed FASTA file.")?;
                sequencing = Some((path, reference));
            }
            Some("--partner") if partner.is_none() => {
                partner = Some(args.next().ok_or("Missing partner file.")?);
            }
            Some("--lineage") if maternal.is_none() => {
                maternal = Some(args.next().ok_or("Missing Haplogrep summary JSON.")?);
            }
            Some("--catalog") if catalog.is_none() => {
                let path = args.next().ok_or("Missing catalog file.")?;
                let key = args
                    .next()
                    .and_then(|v| v.into_string().ok())
                    .ok_or("Missing catalog public key.")?;
                catalog = Some(roots_core::catalog::package(open(&path)?, &key)?);
            }
            _ => return Err("Unknown or repeated option.".into()),
        }
    }
    let cancel = AtomicBool::new(false);
    let data = import::file(open(&input)?, &cancel)?;
    let catalog = match catalog {
        Some(catalog) => catalog,
        None => Catalog::starter()?,
    };
    let mut model = report::Model::new(
        analysis::summary(&data),
        catalog.version.clone(),
        Vec::new(),
        example,
    );
    model.apply_catalog(&data, &catalog)?;
    if let Some(path) = clinvar {
        let mut matches = clinical::file(open(&path)?, &data, &cancel)?;
        println!("{} matching ClinVar records", matches.variants.len());
        if let Some(path) = clingen {
            let validity = clinical::gene_validity(open(&path)?, &matches, &cancel)?;
            println!("{} matching ClinGen curations", validity.records.len());
            matches.gene_validity = Some(validity);
        }
        model.clinical = Some(matches);
    } else if clingen.is_some() {
        return Err("ClinGen import requires a ClinVar file.".into());
    }
    if let Some((first, second)) = parents {
        let first = import::file(open(&first)?, &cancel)?;
        let second = import::file(open(&second)?, &cancel)?;
        let result = external::trio(&data, &first, &second, &catalog.markers()?, &cancel)?;
        println!("{} shared trio markers", result.compared);
        model.apply_trio(result);
    }
    if let Some((path, reference)) = sequencing {
        let mut index = reference.clone();
        index.push(".fai");
        // Uses the CRAM's .crai index when it lies next to the CRAM.
        let mut crai = path.clone();
        crai.push(".crai");
        let crai = std::path::Path::new(&crai).exists().then(|| open(&crai)).transpose()?;
        let coverage = cram::coverage(
            open(&path)?,
            BufReader::new(open(&reference)?),
            Some(open(&index)?),
            crai,
            &[catalog.markers()?, roots_core::trait_scores::markers(), roots_core::ancestry::markers(), roots_core::haplogroups::markers()].concat(),
            &cancel,
        )?;
        println!(
            "{} positions read, {} genotypes called, median depth {}",
            coverage.sites, coverage.called, coverage.median_depth
        );
        let covered = coverage
            .targets
            .iter()
            .filter(|site| site.depth > 0)
            .count();
        println!(
            "{covered}/{} positions with qualifying bases",
            coverage.targets.len()
        );
        model.apply_sequence(&data, &catalog, &coverage)?;
        if let Some(sequence) = &model.sequence {
            println!(
                "{} filled, {} confirmed, {} conflicting positions",
                sequence.merge.filled, sequence.merge.confirmed, sequence.merge.conflicts
            );
        }
    }
    if let Some(path) = partner {
        let theirs = analysis::evaluate(&import::file(open(&path)?, &cancel)?, &catalog)?;
        model.couple = Some(roots_core::couple::compare(&model.findings, &theirs));
    }
    if let Some(path) = maternal {
        model.maternal_lineage = Some(lineage::maternal_file(open(&path)?)?);
    }
    let pdf = render(
        &model,
        report::Options {
            language,
            include_calls,
            include_clinical,
            include_lineage,
            short,
            pass,
            // A fixed test pattern stands in for the QR code the app draws.
            qr: (pass && test_qr).then(|| (0..25).map(|r| (0..25).map(|c| if (r * 7 + c * 3) % 5 < 2 || r < 7 && c < 7 { '1' } else { '0' }).collect()).collect()),
            ..Default::default()
        },
    )?;
    std::fs::write(&output, pdf).map_err(|_| "PDF could not be written.")?;
    if let Some(path) = &model_json {
        let json = serde_json::to_vec(&model).map_err(|_| "Model could not be serialized.")?;
        std::fs::write(path, json).map_err(|_| "Model JSON could not be written.")?;
    }
    println!(
        "{} chapters · {} sections · {} results · {} genotype rows",
        model.chapters.len(),
        model
            .chapters
            .iter()
            .map(|c| c.sections.len())
            .sum::<usize>(),
        model.findings.len(),
        model.summary.rows
    );
    if model.gwas_total > 0 {
        let hits = model
            .findings
            .iter()
            .filter(|f| f.item.study.is_some())
            .count();
        println!(
            "{hits} matching GWAS entries out of {} catalog associations",
            model.gwas_total
        );
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn render(model: &report::Model, options: report::Options) -> Result<Vec<u8>, String> {
    let prepared = report::prepare(model, options)?;
    roots_pdf::render(prepared.pass, prepared.data, roots_pdf::Fonts::bundled())
}
