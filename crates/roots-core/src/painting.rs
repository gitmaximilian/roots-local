//! Ancestry along the chromosomes, for whole-genome files.
//!
//! A hidden Markov model walks along each autosome over the world reference
//! positions of the ancestry estimate. The hidden state is the pair of world
//! groups of the two copies of the chromosome at that place, unordered,
//! because a single genome does not say which copy came from which parent.
//! Each copy changes group at a rate of GENERATIONS crossovers per Morgan,
//! taking 1 cM per Mb, and the new group is drawn from the person's own
//! ancestry shares. A genotype has the probability expected from the two
//! group frequencies, with a small error rate. The most probable pair at each
//! position, from the forward and backward pass, gives the segments.
//!
//! The method follows local-ancestry HMMs such as HAPMIX and LAMP in a
//! reduced form: unphased genotypes, one marker per 50 kb and six groups. It
//! is meant for whole genomes; a chip reads too few of the positions. The
//! simulation test measures how often the pair is right.

use crate::import::Import;
use serde::Serialize;

/// Crossovers per Morgan since the groups mixed: a few hundred years.
const GENERATIONS: f64 = 8.0;
/// Chance that a genotype is wrong or does not fit the group frequencies.
const ERROR: f64 = 0.01;
/// Share of the world reference positions a file must read.
const MIN_COVERED: f64 = 0.9;
/// Groups below this share are left out of the model.
const MIN_SHARE: f64 = 0.01;
/// Runs of fewer markers are joined to the segment before them.
const MIN_RUN: usize = 4;
/// Share of positions with the right pair in the simulation test (at least).
pub const ACCURACY: f64 = 0.8;

/// Painting colours. Europe, the Middle East and South Asia share one: in
/// simulated 50/50 mixtures of two of them the pair was right at only 69 to
/// 75 % of the positions, against 83 to 96 % for every other pair of groups.
const CLASSES: [(&str, &[&str]); 4] =
    [("AFR", &["AFR"]), ("WEA", &["EUR", "MID", "SAS"]), ("EAS", &["EAS"]), ("AMR", &["AMR"])];

/// Share of each painting colour and the weight of each world group within
/// it: the person's own shares, or equal weights when they have none.
fn classes(ids: &[String], shares: &[f64]) -> (Vec<f64>, Vec<Vec<(usize, f64)>>) {
    CLASSES
        .iter()
        .map(|(_, members)| {
            let groups: Vec<usize> = members.iter().filter_map(|m| ids.iter().position(|g| g == m)).collect();
            let total: f64 = groups.iter().map(|&g| shares.get(g).copied().unwrap_or(0.0)).sum();
            let weights = groups
                .iter()
                .map(|&g| (g, if total > 0.0 { shares[g] / total } else { 1.0 / groups.len() as f64 }))
                .collect();
            (total, weights)
        })
        .unzip()
}

fn class_freqs(f: &[f64], weights: &[Vec<(usize, f64)>]) -> Vec<f64> {
    weights.iter().map(|w| w.iter().map(|&(g, x)| x * f[g]).sum()).collect()
}

/// One stretch of a chromosome with the same pair of groups.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Segment {
    pub chromosome: String,
    pub start: u32,
    pub end: u32,
    /// Painting colours of the two copies (AFR, WEA, EAS or AMR); the same
    /// id twice when both match.
    pub first: String,
    pub second: String,
    /// Mean probability of this pair over the segment's positions, 0 to 1.
    pub certainty: f64,
}

/// The painting of all autosomes.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Painting {
    pub markers: usize,
    /// Autosome lengths in the file's build, in order.
    pub lengths: Vec<(String, u32)>,
    pub segments: Vec<Segment>,
    /// Share of the painted genome per colour, largest first.
    pub shares: Vec<(String, f64)>,
    /// Share of positions with the right pair in simulations.
    pub accuracy: f64,
}

const GRCH37: [u32; 22] = [
    249_250_621, 243_199_373, 198_022_430, 191_154_276, 180_915_260, 171_115_067, 159_138_663, 146_364_022,
    141_213_431, 135_534_747, 135_006_516, 133_851_895, 115_169_878, 107_349_540, 102_531_392, 90_354_753,
    81_195_210, 78_077_248, 59_128_983, 63_025_520, 48_129_895, 51_304_566,
];
const GRCH38: [u32; 22] = [
    248_956_422, 242_193_529, 198_295_559, 190_214_555, 181_538_259, 170_805_979, 159_345_973, 145_138_636,
    138_394_717, 133_797_422, 135_086_622, 133_275_309, 114_364_328, 107_043_718, 101_991_189, 90_338_345,
    83_257_441, 80_373_285, 58_617_616, 64_444_167, 46_709_983, 50_818_468,
];

/// One position on one chromosome: base pairs, copies of the counted allele,
/// group frequencies of the counted allele.
pub(crate) type Call<'a> = (u32, u8, &'a [f64]);

/// The unordered pairs of `m` groups, (a, b) with a <= b.
fn pairs(m: usize) -> Vec<(usize, usize)> {
    (0..m).flat_map(|a| (a..m).map(move |b| (a, b))).collect()
}

fn emission(copies: u8, fa: f64, fb: f64) -> f64 {
    let (fa, fb) = (fa.clamp(0.005, 0.995), fb.clamp(0.005, 0.995));
    let p = match copies {
        0 => (1.0 - fa) * (1.0 - fb),
        1 => fa * (1.0 - fb) + fb * (1.0 - fa),
        _ => fa * fb,
    };
    (1.0 - ERROR) * p + ERROR / 3.0
}

/// The most probable pair index and its probability at each position of one
/// chromosome. `groups` are indices into each call's frequencies, `q` their
/// shares (summing to 1).
pub(crate) fn decode(calls: &[Call], groups: &[usize], q: &[f64]) -> Vec<(usize, f64)> {
    let m = groups.len();
    let states = pairs(m);
    let k = states.len();
    let n = calls.len();
    if n == 0 {
        return Vec::new();
    }
    let prior: Vec<f64> = states.iter().map(|&(a, b)| if a == b { q[a] * q[a] } else { 2.0 * q[a] * q[b] }).collect();
    let emit = |i: usize| -> Vec<f64> {
        let (_, copies, f) = calls[i];
        states.iter().map(|&(a, b)| emission(copies, f[groups[a]], f[groups[b]])).collect()
    };
    // Transition between two positions d base pairs apart.
    let transition = |d: u32| -> Vec<f64> {
        let r = 1.0 - (-GENERATIONS * f64::from(d) * 1e-8).exp();
        let h = |x: usize, y: usize| (if x == y { 1.0 - r } else { 0.0 }) + r * q[y];
        let mut t = vec![0.0; k * k];
        for (i, &(a, b)) in states.iter().enumerate() {
            for (j, &(c, d)) in states.iter().enumerate() {
                t[i * k + j] = if c == d { h(a, c) * h(b, c) } else { h(a, c) * h(b, d) + h(a, d) * h(b, c) };
            }
        }
        t
    };
    let mut forward = vec![vec![0.0; k]; n];
    let mut scale = vec![0.0; n];
    let e0 = emit(0);
    for s in 0..k {
        forward[0][s] = prior[s] * e0[s];
    }
    scale[0] = forward[0].iter().sum();
    forward[0].iter_mut().for_each(|v| *v /= scale[0]);
    let mut steps = Vec::with_capacity(n);
    steps.push(Vec::new());
    for i in 1..n {
        let t = transition(calls[i].0.saturating_sub(calls[i - 1].0));
        let e = emit(i);
        let mut next = vec![0.0; k];
        for (s, value) in forward[i - 1].iter().enumerate() {
            for (u, slot) in next.iter_mut().enumerate() {
                *slot += value * t[s * k + u];
            }
        }
        for (slot, e) in next.iter_mut().zip(&e) {
            *slot *= e;
        }
        scale[i] = next.iter().sum();
        next.iter_mut().for_each(|v| *v /= scale[i]);
        forward[i] = next;
        steps.push(t);
    }
    let mut backward = vec![1.0; k];
    let mut out = vec![(0, 0.0); n];
    for i in (0..n).rev() {
        let posterior: Vec<f64> = forward[i].iter().zip(&backward).map(|(f, b)| f * b).collect();
        let total: f64 = posterior.iter().sum();
        let (best, p) = posterior
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map(|(s, p)| (s, p / total))
            .unwrap_or((0, 0.0));
        out[i] = (best, p);
        if i > 0 {
            let t = &steps[i];
            let e = emit(i);
            let mut previous = vec![0.0; k];
            for (s, slot) in previous.iter_mut().enumerate() {
                for u in 0..k {
                    *slot += t[s * k + u] * e[u] * backward[u];
                }
                *slot /= scale[i];
            }
            backward = previous;
        }
    }
    out
}

/// Joins runs shorter than MIN_RUN to the run before them (or after, at the start).
fn smooth(states: &mut [(usize, f64)]) {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for &(s, _) in states.iter() {
        match runs.last_mut() {
            Some((state, len)) if *state == s => *len += 1,
            _ => runs.push((s, 1)),
        }
    }
    if runs.len() < 2 {
        return;
    }
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (state, len) in runs {
        match merged.last_mut() {
            Some(last) if len < MIN_RUN => last.1 += len,
            Some(last) if last.0 == state => last.1 += len,
            _ => merged.push((state, len)),
        }
    }
    if merged.len() > 1 && merged[0].1 < MIN_RUN {
        let first = merged.remove(0);
        merged[0].1 += first.1;
    }
    let mut i = 0;
    for (state, len) in merged {
        for slot in &mut states[i..i + len] {
            if slot.0 != state {
                slot.0 = state;
                slot.1 = 0.0;
            }
        }
        i += len;
    }
}

/// Paints every autosome; None for files that read too few world positions.
/// `shares` are the world shares of the ancestry estimate, in group order.
pub fn paint(data: &Import, shares: &[f64]) -> Option<Painting> {
    let (ids, calls) = crate::ancestry::world_calls(data)?;
    if (calls.len() as f64) < MIN_COVERED * crate::ancestry::world_size() as f64 {
        return None;
    }
    let lengths = match data.build? {
        crate::import::Build::Grch37 => GRCH37,
        crate::import::Build::Grch38 => GRCH38,
    };
    let (class_shares, weights) = classes(ids, shares);
    let mut groups: Vec<usize> = (0..CLASSES.len()).filter(|&c| class_shares[c] >= MIN_SHARE).collect();
    if groups.is_empty() {
        groups = vec![(0..CLASSES.len()).max_by(|&a, &b| class_shares[a].total_cmp(&class_shares[b]))?];
    }
    let total: f64 = groups.iter().map(|&c| class_shares[c]).sum();
    let q: Vec<f64> = groups.iter().map(|&c| if total > 0.0 { class_shares[c] / total } else { 1.0 }).collect();
    let ids: Vec<String> = CLASSES.iter().map(|c| c.0.to_owned()).collect();
    let states = pairs(groups.len());
    let mut segments = Vec::new();
    let mut painted = vec![0.0; ids.len()];
    let mut used = 0;
    for (c, &length) in lengths.iter().enumerate() {
        let name = (c + 1).to_string();
        let mut sites: Vec<(u32, u8, Vec<f64>)> = calls
            .iter()
            .filter(|call| call.chromosome == name && call.position <= length)
            .map(|call| (call.position, call.copies, class_freqs(call.freqs, &weights)))
            .collect();
        sites.sort_by_key(|site| site.0);
        let chromosome: Vec<Call> = sites.iter().map(|s| (s.0, s.1, s.2.as_slice())).collect();
        if chromosome.is_empty() {
            continue;
        }
        used += chromosome.len();
        let mut decoded = decode(&chromosome, &groups, &q);
        smooth(&mut decoded);
        let mut start = 0;
        while start < decoded.len() {
            let mut end = start;
            while end + 1 < decoded.len() && decoded[end + 1].0 == decoded[start].0 {
                end += 1;
            }
            let from = if start == 0 { 1 } else { (chromosome[start - 1].0 + chromosome[start].0) / 2 };
            let to = if end + 1 == decoded.len() { length } else { (chromosome[end].0 + chromosome[end + 1].0) / 2 };
            let (a, b) = states[decoded[start].0];
            let run = &decoded[start..=end];
            painted[groups[a]] += f64::from(to - from) / 2.0;
            painted[groups[b]] += f64::from(to - from) / 2.0;
            segments.push(Segment {
                chromosome: name.clone(),
                start: from,
                end: to,
                first: ids[groups[a]].clone(),
                second: ids[groups[b]].clone(),
                certainty: (run.iter().map(|r| r.1).sum::<f64>() / run.len() as f64 * 100.0).round() / 100.0,
            });
            start = end + 1;
        }
    }
    let sum: f64 = painted.iter().sum();
    if sum <= 0.0 {
        return None;
    }
    let mut painted: Vec<(String, f64)> = ids
        .iter()
        .zip(&painted)
        .filter(|(_, v)| **v > 0.0)
        .map(|(id, v)| (id.clone(), (v / sum * 1000.0).round() / 1000.0))
        .collect();
    painted.sort_by(|a, b| b.1.total_cmp(&a.1));
    Some(Painting {
        markers: used,
        lengths: lengths.iter().enumerate().map(|(c, &l)| ((c + 1).to_string(), l)).collect(),
        segments,
        shares: painted,
        accuracy: ACCURACY,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rng(u64);
    impl Rng {
        fn unit(&mut self) -> f64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        fn pick(&mut self, q: &[f64]) -> usize {
            let mut x = self.unit();
            for (i, p) in q.iter().enumerate() {
                if x < *p {
                    return i;
                }
                x -= p;
            }
            q.len() - 1
        }
        /// The frequency in a sample of 2n alleles, so the person's own
        /// population is not the reference sample.
        fn drift(&mut self, f: f64, n: usize) -> f64 {
            (0..n).filter(|_| self.unit() < f).count() as f64 / n as f64
        }
    }

    /// Share of positions whose pair is right, over all autosomes, for one
    /// simulated person mixed from `mix` (group id, share) `generations` ago.
    fn simulate(mix: &[(&str, f64)], generations: f64, seed: u64) -> f64 {
        let ids = crate::ancestry::world_groups();
        let groups: Vec<usize> = mix.iter().map(|(id, _)| ids.iter().position(|g| g == id).expect(id)).collect();
        let q: Vec<f64> = mix.iter().map(|m| m.1).collect();
        let world = crate::ancestry::world_variants();
        let mut rng = Rng(seed);
        let (mut right, mut all) = (0usize, 0usize);
        for c in 1..=22 {
            let name = c.to_string();
            let mut sites: Vec<(u32, &[f64])> =
                world.iter().filter(|v| v.0 == name).map(|v| (v.1, v.2)).collect();
            sites.sort_by_key(|s| s.0);
            let mut truth = Vec::new();
            let mut calls = Vec::new();
            let mut hap = [rng.pick(&q), rng.pick(&q)];
            let mut last = 0;
            for &(position, f) in &sites {
                let r = 1.0 - (-generations * f64::from(position - last) * 1e-8).exp();
                for h in &mut hap {
                    if rng.unit() < r {
                        *h = rng.pick(&q);
                    }
                }
                last = position;
                let own: Vec<f64> = groups.iter().map(|&g| rng.drift(f[g], 60)).collect();
                let copies = hap.iter().filter(|&&h| rng.unit() < own[h]).count() as u8;
                truth.push((hap[0].min(hap[1]), hap[0].max(hap[1])));
                calls.push((position, copies, f));
            }
            let mut shares = vec![0.0; ids.len()];
            for (&g, &x) in groups.iter().zip(&q) {
                shares[g] = x;
            }
            let (class_shares, weights) = classes(ids, &shares);
            let used: Vec<usize> = (0..CLASSES.len()).filter(|&c| class_shares[c] >= MIN_SHARE).collect();
            let uq: Vec<f64> = used.iter().map(|&c| class_shares[c]).collect();
            let class_of = |g: usize| used.iter().position(|&c| weights[c].iter().any(|w| w.0 == g)).expect("class");
            let truth: Vec<(usize, usize)> = truth
                .iter()
                .map(|&(a, b)| {
                    let (x, y) = (class_of(groups[a]), class_of(groups[b]));
                    (x.min(y), x.max(y))
                })
                .collect();
            let sites: Vec<Vec<f64>> = calls.iter().map(|c| class_freqs(c.2, &weights)).collect();
            let calls: Vec<Call> = calls.iter().zip(&sites).map(|(c, f)| (c.0, c.1, f.as_slice())).collect();
            let states = pairs(used.len());
            let mut decoded = decode(&calls, &used, &uq);
            smooth(&mut decoded);
            right += decoded.iter().zip(&truth).filter(|(d, t)| states[d.0] == **t).count();
            all += truth.len();
        }
        right as f64 / all as f64
    }

    #[test]
    fn emission_sums_to_one() {
        for (fa, fb) in [(0.1, 0.9), (0.5, 0.5), (0.0, 1.0)] {
            let total: f64 = (0..3).map(|g| emission(g, fa, fb)).sum();
            assert!((total - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn simulated_mixtures_are_painted() {
        let cases: [&[(&str, f64)]; 5] = [
            &[("EUR", 0.5), ("AFR", 0.5)],
            &[("EUR", 0.5), ("EAS", 0.5)],
            &[("EUR", 0.6), ("AMR", 0.3), ("AFR", 0.1)],
            &[("EAS", 0.5), ("SAS", 0.5)],
            &[("AFR", 0.5), ("MID", 0.5)],
        ];
        let results: Vec<f64> = cases.iter().enumerate().map(|(i, mix)| simulate(mix, 8.0, 7 + i as u64)).collect();
        for (mix, accuracy) in cases.iter().zip(&results) {
            eprintln!("painting {mix:?}: {accuracy:.3}");
        }
        for (mix, accuracy) in cases.iter().zip(&results) {
            assert!(*accuracy >= ACCURACY, "{mix:?}: {accuracy}");
        }
    }

    #[test]
    #[ignore]
    fn every_pair() {
        let ids = ["AFR", "EUR", "EAS", "SAS", "MID", "AMR"];
        for a in 0..6 {
            for b in a + 1..6 {
                let accuracy = simulate(&[(ids[a], 0.5), (ids[b], 0.5)], 8.0, 100 + a as u64 * 6 + b as u64);
                eprintln!("pair {} {}: {accuracy:.3}", ids[a], ids[b]);
            }
        }
    }

    #[test]
    fn one_group_stays_one_group() {
        let accuracy = simulate(&[("EUR", 0.97), ("AFR", 0.03)], 8.0, 3);
        eprintln!("painting EUR 97 %: {accuracy:.3}");
        assert!(accuracy >= 0.95);
    }
}
