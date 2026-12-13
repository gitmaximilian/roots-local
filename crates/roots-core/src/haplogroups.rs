//! Maternal (mtDNA) and paternal (Y) haplogroups read from the file itself.
//!
//! Maternal line: every haplogroup of PhyloTree Build 17 has an expected set
//! of differences from the reference sequence rCRS. Only positions the file
//! called count. A haplogroup scores with the Kulczynski measure Haplogrep
//! uses (Weissensteiner et al. 2016): the weighted share of its expected
//! differences found in the file, averaged with the weighted share of the
//! file's differences it explains. On equal scores a haplogroup keeps its
//! place against its subgroups, since the file cannot tell them apart, and
//! otherwise the one with fewer expected differences wins.
//!
//! Paternal line: every branch of the YFull tree carries up to three SNPs
//! with their ancestral and derived base. A branch scores the derived minus
//! the ancestral calls on the whole path from the root to it; the best
//! score wins, the shallowest branch on a tie. A single wrong call can add
//! one branch at most, because the other branches' SNPs on that path speak
//! against it.
use crate::import::{Build, Import};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

const DATA: &str = include_str!("../../../catalog/haplogroups.json");
/// Tree positions the file must call before a haplogroup is named.
const MIN_MT: usize = 50;
const MIN_Y: usize = 30;
/// Positions Haplogrep ignores because they change often in every lineage.
const MT_HOTSPOTS: [u32; 3] = [16182, 16183, 16519];
/// Unknown differences weigh like the most frequent tree changes.
const UNKNOWN_WEIGHT: f64 = 1.0;
/// Ancestors shown before the haplogroup itself.
const PATH: usize = 5;

#[derive(Deserialize)]
struct Data {
    mt: MtTree,
    y: YTree,
}

#[derive(Deserialize)]
struct MtTree {
    release: String,
    rcrs: String,
    /// Name, parent index (-1 for the root), changes from the parent such as
    /// "3010A"; a change to the rCRS base returns the position to it.
    nodes: Vec<(String, i32, Vec<String>)>,
    weights: HashMap<String, f64>,
}

#[derive(Deserialize)]
struct YTree {
    /// Names the tree, its licence and how it was shortened.
    release: String,
    /// Name, parent index (-1 for the root), SNPs as GRCh37 position (0 if
    /// unknown), GRCh38 position, ancestral and derived base.
    nodes: Vec<(String, i32, Vec<(u32, u32, String)>)>,
}

fn data() -> &'static Data {
    static SET: OnceLock<Data> = OnceLock::new();
    SET.get_or_init(|| serde_json::from_str(DATA).expect("valid built-in haplogroup trees"))
}

/// One line, maternal or paternal.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Lineage {
    pub haplogroup: String,
    /// Larger groups above it, oldest first.
    pub path: Vec<String>,
    /// mtDNA: the Kulczynski score, 0 to 1. Y: derived calls on the path as a
    /// share of all calls on the path.
    pub quality: f64,
    /// Tree positions the file called.
    pub tested: usize,
    /// mtDNA: expected differences found and expected at called positions.
    /// Y: derived and all calls on the path.
    pub found: usize,
    pub expected: usize,
    /// mtDNA: differences of the file the haplogroup does not explain. Y:
    /// derived calls off the path.
    pub extra: usize,
    pub release: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Lineages {
    pub maternal: Option<Lineage>,
    pub paternal: Option<Lineage>,
    /// Calls on the mitochondrion and on Y outside the pseudo-autosomal parts.
    pub mt_calls: usize,
    pub y_calls: usize,
    /// "xx" when the X chromosome shows two copies, so no Y line is expected.
    pub pattern: Option<&'static str>,
}

fn complement(base: char) -> char {
    match base {
        'A' => 'T',
        'T' => 'A',
        'C' => 'G',
        'G' => 'C',
        other => other,
    }
}

/// One base for a hemizygous call: "A" or "AA"; None for no-calls and mixed calls.
fn haploid(call: &str, reverse: bool) -> Option<char> {
    let mut bases = call.chars();
    let first = bases.next()?;
    if !"ACGT".contains(first) || bases.any(|b| b != first) || call.len() > 2 {
        return None;
    }
    Some(if reverse { complement(first) } else { first })
}

pub fn analyse(import: &Import) -> Lineages {
    let reverse = import.strand == "Rückwärtsstrang";
    let mut mt: HashMap<u32, Option<char>> = HashMap::new();
    let mut y: HashMap<u32, Option<char>> = HashMap::new();
    for row in &import.rows {
        let target = match row.chromosome.as_str() {
            "MT" => &mut mt,
            "Y" => &mut y,
            _ => continue,
        };
        let base = row.alleles.as_deref().and_then(|c| haploid(c, reverse));
        // A position listed twice with different calls is left out.
        target
            .entry(row.position)
            .and_modify(|seen| {
                if *seen != base {
                    *seen = None
                }
            })
            .or_insert(base);
    }
    let mt: HashMap<u32, char> = mt.into_iter().filter_map(|(p, b)| Some((p, b?))).collect();
    let y: HashMap<u32, char> = y.into_iter().filter_map(|(p, b)| Some((p, b?))).collect();
    let pattern = crate::analysis::sex_check(import).pattern;
    Lineages {
        maternal: maternal(&mt),
        paternal: if pattern == Some("xx") { None } else { import.build.and_then(|b| paternal(&y, b)) },
        mt_calls: mt.len(),
        y_calls: y.len(),
        pattern,
    }
}

fn ancestors<T>(nodes: &[(String, i32, T)], index: usize) -> Vec<usize> {
    let mut out = vec![index];
    while let Ok(parent) = usize::try_from(nodes[*out.last().unwrap()].1) {
        out.push(parent);
    }
    out.reverse();
    out
}

/// Readable larger groups on the way to a haplogroup, at most PATH of them:
/// without PhyloTree's merged groups (L3e3'4'5) and subgroups marked by a
/// single change (H4a1a+195).
fn display_path<T>(nodes: &[(String, i32, T)], index: usize) -> Vec<String> {
    let chain = ancestors(nodes, index);
    let mut names: Vec<String> = chain[..chain.len() - 1]
        .iter()
        .map(|&i| nodes[i].0.clone())
        .filter(|n| !n.contains(['\'', '*', '+']) && n != "Y-Adam")
        .collect();
    if names.len() > PATH {
        names.drain(..names.len() - PATH);
    }
    names
}

fn maternal(calls: &HashMap<u32, char>) -> Option<Lineage> {
    let tree = &data().mt;
    let rcrs = tree.rcrs.as_bytes();
    let reference = |p: u32| rcrs[p as usize - 1] as char;
    let calls: HashMap<u32, char> = calls
        .iter()
        .filter(|(p, _)| (1..=16_569).contains(*p) && !MT_HOTSPOTS.contains(p))
        .map(|(p, b)| (*p, *b))
        .collect();
    let in_tree: std::collections::HashSet<u32> = tree
        .nodes
        .iter()
        .flat_map(|n| n.2.iter().map(|c| c[..c.len() - 1].parse::<u32>().unwrap_or(0)))
        .collect();
    let tested = calls.keys().filter(|p| in_tree.contains(p)).count();
    if tested < MIN_MT {
        return None;
    }
    let weight = |p: u32, b: char| *tree.weights.get(&format!("{p}{b}")).unwrap_or(&UNKNOWN_WEIGHT);
    let sample: Vec<(u32, char)> = calls.iter().filter(|(p, b)| reference(**p) != **b).map(|(p, b)| (*p, *b)).collect();
    let sample_weight: f64 = sample.iter().map(|&(p, b)| weight(p, b)).sum();
    // Expected differences of each node, built from its parent (parents come first).
    let mut expected: Vec<HashMap<u32, char>> = Vec::with_capacity(tree.nodes.len());
    let mut best: Option<(f64, usize, usize, usize, usize, usize)> = None;
    for (index, (_, parent, changes)) in tree.nodes.iter().enumerate() {
        let mut state = usize::try_from(*parent).map(|p| expected[p].clone()).unwrap_or_default();
        for change in changes {
            let Some(base) = change.chars().last() else { continue };
            let Ok(position) = change[..change.len() - 1].parse::<u32>() else { continue };
            if base == reference(position) {
                state.remove(&position);
            } else {
                state.insert(position, base);
            }
        }
        let mut found_weight = 0.0;
        let mut expected_weight = 0.0;
        let (mut found, mut wanted) = (0, 0);
        for (&p, &b) in &state {
            if calls.contains_key(&p) {
                wanted += 1;
                expected_weight += weight(p, b);
                if calls[&p] == b {
                    found += 1;
                    found_weight += weight(p, b);
                }
            }
        }
        let first = if expected_weight > 0.0 { found_weight / expected_weight } else { 1.0 };
        let second = if sample_weight > 0.0 { found_weight / sample_weight } else { 1.0 };
        let quality = 0.5 * (first + second);
        let size = state.len();
        let better = match best {
            None => true,
            Some((q, s, current, ..)) => {
                quality > q + 1e-12
                    || ((quality - q).abs() <= 1e-12
                        && !ancestors(&tree.nodes, index).contains(&current)
                        && size < s)
            }
        };
        if better {
            best = Some((quality, size, index, found, wanted, sample.len() - found));
        }
        expected.push(state);
    }
    let (quality, _, index, found, wanted, extra) = best?;
    Some(Lineage {
        haplogroup: tree.nodes[index].0.clone(),
        path: display_path(&tree.nodes, index),
        quality,
        tested,
        found,
        expected: wanted,
        extra,
        release: tree.release.clone(),
    })
}

fn paternal(calls: &HashMap<u32, char>, build: Build) -> Option<Lineage> {
    let tree = &data().y;
    let position = |snp: &(u32, u32, String)| if build == Build::Grch37 { snp.0 } else { snp.1 };
    let mut tested = 0;
    // Derived and ancestral calls per branch.
    let counts: Vec<(usize, usize)> = tree
        .nodes
        .iter()
        .map(|(_, _, snps)| {
            let (mut derived, mut ancestral) = (0, 0);
            for snp in snps {
                let p = position(snp);
                let Some(&call) = calls.get(&p).filter(|_| p > 0) else { continue };
                let mut alleles = snp.2.chars();
                let (anc, der) = (alleles.next(), alleles.next());
                if Some(call) == der {
                    derived += 1;
                } else if Some(call) == anc {
                    ancestral += 1;
                } else {
                    continue;
                }
                tested += 1;
            }
            (derived, ancestral)
        })
        .collect();
    if tested < MIN_Y {
        return None;
    }
    let mut score = vec![0i64; tree.nodes.len()];
    let mut depth = vec![0usize; tree.nodes.len()];
    let mut best = 0usize;
    for (index, (_, parent, _)) in tree.nodes.iter().enumerate() {
        let (d, a) = counts[index];
        let (base, level) = usize::try_from(*parent).map(|p| (score[p], depth[p] + 1)).unwrap_or((0, 0));
        score[index] = base + d as i64 - a as i64;
        depth[index] = level;
        if score[index] > score[best] || (score[index] == score[best] && level < depth[best]) {
            best = index;
        }
    }
    // A branch below the root needs at least one derived call of its own on the path.
    if best == 0 {
        return None;
    }
    let chain = ancestors(&tree.nodes, best);
    let on_path: std::collections::HashSet<usize> = chain.iter().copied().collect();
    let (found, against) = chain.iter().fold((0, 0), |(d, a), &i| (d + counts[i].0, a + counts[i].1));
    let extra = counts.iter().enumerate().filter(|(i, _)| !on_path.contains(i)).map(|(_, c)| c.0).sum();
    Some(Lineage {
        haplogroup: tree.nodes[best].0.clone(),
        path: display_path(&tree.nodes, best),
        quality: found as f64 / (found + against).max(1) as f64,
        tested,
        found,
        expected: found + against,
        extra,
        release: tree.release.clone(),
    })
}

/// Every tree position on the mitochondrion and Y, so a whole-genome file reads them.
pub fn markers() -> Vec<crate::catalog::Marker> {
    let set = data();
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for change in set.mt.nodes.iter().flat_map(|n| n.2.iter()) {
        let Ok(p) = change[..change.len() - 1].parse::<u32>() else { continue };
        if seen.insert(("MT", p)) {
            out.push(crate::catalog::Marker(format!("mt{p}"), String::new(), "MT".into(), p, p, String::new()));
        }
    }
    for snp in set.y.nodes.iter().flat_map(|n| n.2.iter()) {
        if seen.insert(("Y", snp.1)) {
            out.push(crate::catalog::Marker(format!("y{}", snp.1), String::new(), "Y".into(), snp.0, snp.1, snp.2.clone()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::Variant;

    fn file(build: Build, rows: Vec<(&str, u32, String)>) -> Import {
        Import {
            build: Some(build),
            assumed_build: false,
            source: None,
            format: "test",
            strand: "Vorwärtsstrang",
            rows: rows
                .into_iter()
                .map(|(c, p, a)| Variant { id: format!("i{p}"), chromosome: c.into(), position: p, alleles: Some(a) })
                .collect(),
            skipped: 0,
        }
    }

    fn mt_profile(name: &str) -> HashMap<u32, char> {
        let tree = &data().mt;
        let index = tree.nodes.iter().position(|n| n.0 == name).unwrap();
        let mut state = HashMap::new();
        for i in ancestors(&tree.nodes, index) {
            for c in &tree.nodes[i].2 {
                let p: u32 = c[..c.len() - 1].parse().unwrap();
                state.insert(p, c.chars().last().unwrap());
            }
        }
        state
    }

    /// Calls at every second tree position: the haplogroup's base where it
    /// differs, the rCRS base elsewhere.
    fn mt_rows(name: &str) -> Vec<(&'static str, u32, String)> {
        let tree = &data().mt;
        let profile = mt_profile(name);
        let mut positions: Vec<u32> = tree
            .nodes
            .iter()
            .flat_map(|n| n.2.iter().map(|c| c[..c.len() - 1].parse::<u32>().unwrap()))
            .collect();
        positions.sort_unstable();
        positions.dedup();
        positions
            .into_iter()
            .enumerate()
            .filter(|(i, p)| i % 2 == 0 || profile.contains_key(p))
            .map(|(_, p)| {
                let base = profile.get(&p).copied().unwrap_or(tree.rcrs.as_bytes()[p as usize - 1] as char);
                ("MT", p, base.to_string())
            })
            .collect()
    }

    #[test]
    fn trees_are_consistent() {
        let set = data();
        assert_eq!(set.mt.rcrs.len(), 16_569);
        for (i, node) in set.mt.nodes.iter().enumerate() {
            assert!(node.1 < i as i32, "{} comes after its parent", node.0);
        }
        for (i, node) in set.y.nodes.iter().enumerate() {
            assert!(node.1 < i as i32, "{} comes after its parent", node.0);
            for snp in &node.2 {
                let b: Vec<char> = snp.2.chars().collect();
                assert!(b.len() == 2 && b[0] != b[1] && b.iter().all(|c| "ACGT".contains(*c)), "{}", node.0);
            }
        }
        // Well-known defining SNPs, GRCh37 and GRCh38 (ISOGG).
        let find = |name: &str| set.y.nodes.iter().find(|n| n.0 == name).unwrap();
        assert!(find("R-M269").2.contains(&(22_739_367, 20_577_481, "TC".into())));
        assert!(find("R-M417").2.contains(&(8_533_735, 8_665_694, "GA".into())));
    }

    #[test]
    fn maternal_haplogroups_are_found() {
        for name in ["H1", "U5a1", "J1c", "K1a", "L2a1", "T2b", "D4", "H2a2a1"] {
            let lineage = analyse(&file(Build::Grch37, mt_rows(name))).maternal.unwrap();
            let found = &lineage.haplogroup;
            // Either the group itself or a subgroup that the calls cannot tell apart.
            let chain: Vec<String> = {
                let tree = &data().mt;
                let index = tree.nodes.iter().position(|n| &n.0 == found).unwrap();
                ancestors(&tree.nodes, index).iter().map(|&i| tree.nodes[i].0.clone()).collect()
            };
            assert!(chain.iter().any(|n| n == name), "{name}: found {found}");
            assert!(lineage.quality > 0.95, "{name}: {lineage:?}");
        }
    }

    fn y_rows(name: &str, build: Build, flip: Option<u32>) -> Vec<(&'static str, u32, String)> {
        let tree = &data().y;
        let index = tree.nodes.iter().position(|n| n.0 == name).unwrap();
        let path: std::collections::HashSet<usize> = ancestors(&tree.nodes, index).into_iter().collect();
        let mut rows = Vec::new();
        for (i, node) in tree.nodes.iter().enumerate() {
            for snp in &node.2 {
                let p = if build == Build::Grch37 { snp.0 } else { snp.1 };
                if p == 0 || (i % 3 != 0 && !path.contains(&i)) {
                    continue;
                }
                let b: Vec<char> = snp.2.chars().collect();
                let mut base = if path.contains(&i) { b[1] } else { b[0] };
                if flip == Some(p) {
                    base = if base == b[0] { b[1] } else { b[0] };
                }
                rows.push(("Y", p, base.to_string()));
            }
        }
        rows
    }

    #[test]
    fn paternal_haplogroups_are_found() {
        for name in ["R-P312", "I-M223", "E-V13", "R-Z2103", "J2"] {
            for build in [Build::Grch37, Build::Grch38] {
                let lineage = analyse(&file(build, y_rows(name, build, None))).paternal.unwrap();
                let tree = &data().y;
                let index = tree.nodes.iter().position(|n| n.0 == lineage.haplogroup).unwrap();
                let chain: Vec<&str> = ancestors(&tree.nodes, index).iter().map(|&i| tree.nodes[i].0.as_str()).collect();
                assert!(chain.contains(&name), "{name}: found {}", lineage.haplogroup);
                assert_eq!(lineage.quality, 1.0);
            }
        }
    }

    #[test]
    fn one_wrong_y_call_does_not_move_the_result() {
        let tree = &data().y;
        // A wrong derived call on a branch of another lineage.
        let other = tree.nodes.iter().find(|n| n.0 == "E-V13").unwrap().2[0].0;
        let rows = y_rows("R-P312", Build::Grch37, Some(other));
        let lineage = analyse(&file(Build::Grch37, rows)).paternal.unwrap();
        let index = tree.nodes.iter().position(|n| n.0 == lineage.haplogroup).unwrap();
        assert!(ancestors(&tree.nodes, index).iter().any(|&i| tree.nodes[i].0 == "R-P312"), "{lineage:?}");
        assert_eq!(lineage.extra, 1);
    }

    #[test]
    fn women_get_no_paternal_line() {
        let mut rows = y_rows("R-P312", Build::Grch37, None);
        // Two copies of X: heterozygous calls outside the pseudo-autosomal parts.
        for i in 0..600u32 {
            rows.push(("X", 3_000_000 + i * 1000, if i % 4 == 0 { "AG".into() } else { "AA".into() }));
        }
        let result = analyse(&file(Build::Grch37, rows));
        assert_eq!(result.pattern, Some("xx"));
        assert!(result.paternal.is_none());
    }

    #[test]
    fn few_calls_stay_unresolved() {
        let rows: Vec<_> = mt_rows("H1").into_iter().take(10).collect();
        assert!(analyse(&file(Build::Grch37, rows)).maternal.is_none());
    }
}
