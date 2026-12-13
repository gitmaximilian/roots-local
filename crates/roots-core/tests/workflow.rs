use ed25519_dalek::{Signer, SigningKey};
use roots_core::{
    analysis::{self, Status},
    catalog::{self, Catalog, Confidence},
    clinical, external, import, lineage, report,
};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path, sync::atomic::AtomicBool};

const SAMPLE: &[u8] = include_bytes!("../../../fixtures/synthetic-myheritage.txt");
const MATERNAL: &str = include_str!("../../../fixtures/synthetic-maternal.json");
const COLUMNS: &str = "##reference=build37\nRSID,CHROMOSOME,POSITION,RESULT\n";

#[test]
fn maternal_summary_rejects_other_references_and_invalid_coverage() {
    let file = tempfile::NamedTempFile::new().unwrap();
    fs::write(file.path(), MATERNAL).unwrap();
    assert!(lineage::maternal_file(fs::File::open(file.path()).unwrap()).is_ok());
    for invalid in [
        MATERNAL.replace("phylotree-rcrs@17.3", "phylotree-rsrs@17.2"),
        MATERNAL.replace("1200", "16570"),
        MATERNAL.replace("0.8351", "0.02"),
        MATERNAL.replace("H100", "unsupported markup"),
    ] {
        fs::write(file.path(), invalid).unwrap();
        assert!(lineage::maternal_file(fs::File::open(file.path()).unwrap()).is_err());
    }
}

#[test]
fn trio_counts_unique_ambiguous_and_inconsistent_transmissions() {
    let parse = |rows: &str| {
        import::parse(
            format!("{COLUMNS}{rows}").as_bytes(),
            &AtomicBool::new(false),
        )
        .unwrap()
    };
    let child = parse("rs1,2,1,AG\nrs2,2,2,AG\nrs3,2,3,AA\nrs4,2,4,GG\nrs5,2,5,AG\n");
    let first = parse("rs1,2,1,AA\nrs2,2,2,AG\nrs3,2,3,AG\nrs4,2,4,AA\nrs5,2,5,AA\nrs5,2,5,GG\n");
    let second = parse("rs1,2,1,GG\nrs2,2,2,AG\nrs3,2,3,AA\nrs4,2,4,GG\nrs5,2,5,GG\n");
    let markers = [catalog::Marker(
        "rs1".into(),
        "Synthetic".into(),
        "2".into(),
        1,
        0,
        "AG".into(),
    )];
    let result =
        external::trio(&child, &first, &second, &markers, &AtomicBool::new(false)).unwrap();
    assert_eq!(result.compared, 4);
    assert_eq!(result.phased_heterozygous, 1);
    assert_eq!(result.ambiguous, 1);
    assert_eq!(result.homozygous, 1);
    assert_eq!(result.inconsistent, 1);
    assert_eq!(result.assignments.len(), 1);
    assert_eq!(
        (result.assignments[0].first, result.assignments[0].second),
        ('A', 'G')
    );
}

#[test]
fn kinship_uses_shared_biallelic_markers_after_coverage_gate() {
    let mut first = COLUMNS.to_owned();
    let mut second = COLUMNS.to_owned();
    for chromosome in 1..=20 {
        for position in 1..=1000 {
            let marker = chromosome * 1000 + position;
            let second_call = if position <= 500 { "AG" } else { "AA" };
            first.push_str(&format!("rs{marker},{chromosome},{position},AG\n"));
            second.push_str(&format!(
                "rs{marker},{chromosome},{position},{second_call}\n"
            ));
        }
    }
    let cancel = AtomicBool::new(false);
    let first = import::parse(first.as_bytes(), &cancel).unwrap();
    let mut second = import::parse(second.as_bytes(), &cancel).unwrap();
    let full = external::compare(&first, &second).unwrap();
    assert_eq!(full.kinship, Some(0.25));
    assert_eq!(full.kinship_markers, 20_000);
    second.rows.truncate(19_000);
    assert_eq!(external::compare(&first, &second).unwrap().kinship, None);
}

#[test]
fn clinvar_vcf_requires_consistent_assembly_identifier_and_alleles() {
    let cancel = AtomicBool::new(false);
    let data = import::parse(
        format!("{COLUMNS}rs1,2,1,AG\nrs2,2,2,AA\nrs3,2,3,AG\nrs4,2,4,AG\nrs4,2,4,GG\n").as_bytes(),
        &cancel,
    )
    .unwrap();
    let file = tempfile::NamedTempFile::new().unwrap();
    let source = concat!(
        "##fileformat=VCFv4.1\n##source=ClinVar\n##fileDate=2026-01-01\n##reference=GRCh37\n",
        "#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\n",
        "2\t1\t999999991\tA\tG\t.\t.\tRS=1;CLNSIG=Conflicting_classifications_of_pathogenicity;CLNSIGCONF=Pathogenic(1)|Benign(2);CLNREVSTAT=criteria_provided;CLNDN=Synthetic_condition;GENEINFO=TESTGENE:123;CLNDISDB=MONDO:MONDO:9999999\n",
        "2\t2\t999999992\tA\tG\t.\t.\tRS=2;CLNSIG=Pathogenic;CLNREVSTAT=criteria_provided\n",
        "2\t3\t999999993\tA\tG\t.\t.\tRS=10;CLNSIG=Pathogenic;CLNREVSTAT=criteria_provided\n",
        "2\t4\t999999994\tA\tG\t.\t.\tRS=4;CLNSIG=Pathogenic;CLNREVSTAT=criteria_provided\n",
    );
    let mut compressed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    compressed.write_all(source.as_bytes()).unwrap();
    fs::write(file.path(), compressed.finish().unwrap()).unwrap();
    let matched = clinical::file(fs::File::open(file.path()).unwrap(), &data, &cancel).unwrap();
    assert_eq!(matched.variants.len(), 1);
    assert_eq!(matched.variants[0].copies, 1);
    assert_eq!(
        matched.variants[0].conflicting_classifications,
        "Pathogenic(1) · Benign(2)"
    );
    let validity = concat!(
        "CLINGEN GENE DISEASE VALIDITY CURATIONS\nFILE CREATED: 2026-01-01\nWEBPAGE: example\n+++++\n",
        "GENE SYMBOL,GENE ID (HGNC),DISEASE LABEL,DISEASE ID (MONDO),MOI,SOP,CLASSIFICATION,ONLINE REPORT\n+++++\n",
        "TESTGENE,HGNC:123,Synthetic condition,MONDO:9999999,AR,SOP12,Strong,https://search.clinicalgenome.org/kb/gene-validity/test-1\n",
        "TESTGENE,HGNC:123,Other condition,MONDO:9999998,AR,SOP12,Strong,https://search.clinicalgenome.org/kb/gene-validity/test-2\n",
    );
    fs::write(file.path(), validity).unwrap();
    let evidence =
        clinical::gene_validity(fs::File::open(file.path()).unwrap(), &matched, &cancel).unwrap();
    assert_eq!(evidence.records.len(), 1);
    assert_eq!(evidence.records[0].mondo, "MONDO:9999999");
    fs::write(file.path(), source.replace("GRCh37", "GRCh38")).unwrap();
    assert!(clinical::file(fs::File::open(file.path()).unwrap(), &data, &cancel).is_err());
}

#[test]
fn full_taxonomy_and_four_reviewed_interpretations() {
    let catalog = Catalog::starter().unwrap();
    let data = import::parse(SAMPLE, &AtomicBool::new(false)).unwrap();
    let findings = analysis::evaluate(&data, &catalog).unwrap();
    let mut rules: Vec<_> = findings
        .iter()
        .filter(|x| x.status == Status::Personal)
        .map(|x| x.item.id.as_str())
        .collect();
    rules.sort_unstable();
    // The example profile covers every catalog rule.
    assert_eq!(
        rules,
        [
            "abcg2-urate",
            "abo",
            "ackr1-duffy-null",
            "actn3",
            "adh1b",
            "adora2a-caffeine-anxiety",
            "ahr-coffee-intake",
            "alcohol",
            "apoe",
            "apol1",
            "ar-hair-loss",
            "arms2-a69s",
            "asparagus-smell",
            "bche-atypical",
            "bco1-beta-carotene",
            "bitter",
            "cad-9p21",
            "caffeine",
            "cfh-y402h",
            "chrna5-nicotine",
            "cilantro",
            "clotting-study",
            "comt-val158met",
            "cyp2b6",
            "cyp2c19",
            "cyp2c19-clopidogrel",
            "cyp2c9",
            "cyp3a5",
            "cyp3a5-tacrolimus",
            "cyp4f2-warfarin",
            "diabetes",
            "dpyd",
            "dpyd-ile560ser-fluoropyrimidines",
            "dpyd-splice-fluoropyrimidines",
            "earwax",
            "edar-hair",
            "eye",
            "fads1-omega",
            "foxo3-longevity",
            "fto-weight",
            "fut2-secretor",
            "g6pd",
            "gc-vitamin-d",
            "hbb-sickle",
            "hfe-h63d",
            "hla-b27",
            "hla-b5701",
            "hla-dq2-celiac",
            "hla-dq8-celiac",
            "hmga2-height",
            "ifnl3",
            "irf4-freckles",
            "iron",
            "kitlg-blond",
            "lactase",
            "lactase-evolution",
            "lpa-lipoprotein-a",
            "mc1r-r160w",
            "mc1r-red-hair",
            "mc4r-weight",
            "mthfr-c677t",
            "nat2",
            "nod2-r702w",
            "nudt15",
            "oca2-r419q",
            "or7d4-androstenone",
            "pcsk9-r46l",
            "pitx2-atrial-fibrillation",
            "prothrombin",
            "serpina1-pi-s",
            "serpina1-pi-z",
            "slc24a5-skin",
            "slco",
            "tchh-hair-shape",
            "tpmt",
            "tyr-light-eyes",
            "tyr-s192y",
            "ugt1a1-gilbert",
            "vkorc1",
            "warfarin",
        ]
    );
    let by_id = |id: &str| findings.iter().find(|f| f.item.id == id).unwrap();
    assert_eq!(
        by_id("lactase").conclusion.as_deref(),
        Some("Der Marker spricht für Laktasepersistenz im Erwachsenenalter")
    );
    assert_eq!(by_id("lactase").confidence, Some(Confidence::Moderate));
    assert_eq!(
        by_id("lactase").headline.as_deref(),
        Some("Du verträgst Milch wahrscheinlich gut")
    );
    assert!(by_id("lactase").share.is_some_and(|s| s > 0.5 && s < 1.0));
    assert!(by_id("lactase").tip.is_none());
    assert!(by_id("slco").tip.is_some());
    assert!(by_id("diabetes").tip.is_some());
    assert_eq!(
        by_id("earwax").conclusion.as_deref(),
        Some("Trockenes Ohrenschmalz")
    );
    assert_eq!(by_id("slco").dosage, Some(1));
    assert_eq!(by_id("alcohol").dosage, Some(0));
    assert_eq!(by_id("diabetes").dosage, Some(1));
    assert!(by_id("caffeine").conclusion.is_some() && by_id("caffeine").headline.is_some());
    assert_eq!(by_id("cyp2c19-clopidogrel").dosage, Some(1));
    let model = report::Model::new(analysis::summary(&data), catalog.version, findings, true);
    assert_eq!(
        model
            .chapters
            .iter()
            .map(|c| c.sections.len())
            .sum::<usize>(),
        76
    );
    assert_eq!(model.chapters.len(), 17);
    assert_eq!(model.summary.rows, 123241);
    assert_eq!(model.summary.no_call, 1);
    assert_eq!(
        model
            .findings
            .iter()
            .filter(|x| x.status == Status::Research)
            .count(),
        0
    );
}

#[test]
fn curated_hair_associations_match_supported_builds_and_alleles() {
    let catalog = Catalog::starter().unwrap();
    for (build_header, mc1r, tchh) in [
        ("GRCh37", 89986117, 152083325),
        ("GRCh38", 89919709, 152110849),
    ] {
        for (id, section, chromosome, position, observed, reference, unsupported, matched) in [
            (
                "rs1805007",
                "04.1",
                16,
                mc1r,
                "CT",
                "CC",
                "CG",
                Status::Personal,
            ),
            (
                "rs11803731",
                "04.2",
                1,
                tchh,
                "AT",
                "AA",
                "AC",
                Status::Personal,
            ),
        ] {
            for (marker, coordinate, call, expected) in [
                (id, position, observed, matched.clone()),
                (id, position, reference, matched.clone()),
                (id, position, unsupported, Status::Missing),
                (id, position + 1, observed, Status::Missing),
                ("", position, observed, Status::Missing),
                (id, position, "--", Status::Missing),
            ] {
                let raw = format!("# reference={build_header}\nRSID,CHROMOSOME,POSITION,RESULT\n{marker},{chromosome},{coordinate},{call}\n");
                let data = import::parse(raw.as_bytes(), &AtomicBool::new(false)).unwrap();
                let findings = analysis::evaluate(&data, &catalog).unwrap();
                let finding = findings
                    .iter()
                    .find(|finding| finding.item.section == section && finding.checks[0].id == id)
                    .unwrap();
                assert_eq!(
                    finding.status, expected,
                    "{build_header} {marker} {coordinate} {call}"
                );
            }
        }
    }
}

#[test]
fn missing_and_incompatible_data_do_not_create_calls() {
    let input = format!("{COLUMNS}rs4988235,2,136608646,AG\nrs4988235,2,136608646,AA\nrs17822931,16,48258198,--\nrs1815739,11,66560624,CT\n");
    let data = import::parse(input.as_bytes(), &AtomicBool::new(false)).unwrap();
    let out = analysis::evaluate(&data, &Catalog::starter().unwrap()).unwrap();
    let reason = |id: &str| out.iter().find(|f| f.item.id == id).unwrap().checks[0].status;
    assert_eq!(reason("lactase"), "Widersprüchliche Einträge");
    assert_eq!(reason("earwax"), "Position ohne Genotyp");
    assert_eq!(
        reason("actn3"),
        "Position oder Referenzbuild stimmt nicht überein"
    );
    assert_eq!(reason("bitter"), "Position fehlt");
    assert!(out.iter().all(|f| f.status == Status::Missing));
    assert_eq!(analysis::summary(&data).conflicts, 1);
    let unknown =
        b"rsID\tChromosome\tPosition\tAllele 1\tAllele 2\nrs4988235\t2\t136608646\tA\tG\n";
    let data = import::parse(&unknown[..], &AtomicBool::new(false)).unwrap();
    assert!(out.iter().all(|f| f.status == Status::Missing));
    assert_eq!(
        analysis::evaluate(&data, &Catalog::starter().unwrap())
            .unwrap()
            .iter()
            .find(|f| f.item.id == "lactase")
            .unwrap()
            .checks[0]
            .status,
        "Referenzgenom unbekannt"
    );
}

#[test]
fn build_38_bom_and_unphased_bitter_markers() {
    let input = "\u{feff}# assembly GRCh38\r\nrsID\tChromosome\tPosition\tAllele 1\tAllele 2\r\nrs4988235\tchr2\t135851076\tG\tA\r\nrs713598\t7\t141973545\tC\tG\r\nrs1726866\t7\t141972905\tA\tG\r\nrs10246939\t7\t141972804\tC\tT\r\n";
    let data = import::parse(input.as_bytes(), &AtomicBool::new(false)).unwrap();
    let findings = analysis::evaluate(&data, &Catalog::starter().unwrap()).unwrap();
    assert_eq!(
        findings
            .iter()
            .find(|f| f.item.id == "lactase")
            .unwrap()
            .status,
        Status::Personal
    );
    let bitter = findings.iter().find(|f| f.item.id == "bitter").unwrap();
    assert_eq!(bitter.status, Status::Missing);
    assert!(bitter.checks.iter().all(|c| c.call.is_some()));
}

#[test]
fn phased_bitter_result_tracks_the_current_parent_files() {
    let cancel = AtomicBool::new(false);
    let from_rows =
        |rows: &str| import::parse(format!("{COLUMNS}{rows}").as_bytes(), &cancel).unwrap();
    let child =
        from_rows("rs713598,7,141673345,CG\nrs1726866,7,141672705,AG\nrs10246939,7,141672604,CT\n");
    let pav =
        from_rows("rs713598,7,141673345,GG\nrs1726866,7,141672705,AA\nrs10246939,7,141672604,CC\n");
    let avi =
        from_rows("rs713598,7,141673345,CC\nrs1726866,7,141672705,GG\nrs10246939,7,141672604,TT\n");
    let catalog = Catalog::starter().unwrap();
    let markers = catalog.markers().unwrap();
    let mut findings = analysis::evaluate(&child, &catalog).unwrap();
    let bitter = findings
        .iter()
        .position(|entry| entry.item.id == "bitter")
        .unwrap();
    assert_eq!(findings[bitter].status, Status::Missing);
    analysis::resolve_bitter_phase(
        &mut findings,
        &external::trio(&child, &pav, &avi, &markers, &cancel).unwrap(),
    );
    assert_eq!(findings[bitter].status, Status::Personal);
    assert!(findings[bitter].message.contains("AVI/PAV"));
    analysis::resolve_bitter_phase(
        &mut findings,
        &external::trio(&child, &child, &child, &markers, &cancel).unwrap(),
    );
    assert_eq!(findings[bitter].status, Status::Missing);
}

#[test]
fn zip_and_cancellation_are_safe_and_repeatable() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("Öffnen – Beispieldatei.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    zip.start_file("export/dna.txt", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(SAMPLE).unwrap();
    zip.finish().unwrap();
    assert!(import::file(fs::File::open(&path).unwrap(), &AtomicBool::new(true)).is_err());
    for _ in 0..2 {
        let imported =
            import::file(fs::File::open(&path).unwrap(), &AtomicBool::new(false)).unwrap();
        assert_eq!(imported.rows.len(), 123241);
        assert_eq!(imported.format, "ZIP / CSV");
    }
    fs::write(&path, b"PK\x03\x04not a zip").unwrap();
    assert!(import::file(fs::File::open(&path).unwrap(), &AtomicBool::new(false)).is_err());
}

#[test]
fn local_origins_matches_segments_and_family() {
    let roots = external::origins("Region; 42,5%\nGruppe").unwrap();
    assert_eq!(roots.origins[0].percent, Some(42.5));
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("matches.csv");
    fs::write(
        &path,
        "Name,Shared DNA (cM),Relationship\nSynthetisch,400,Cousin\n",
    )
    .unwrap();
    assert_eq!(
        external::supporting_file(fs::File::open(&path).unwrap())
            .unwrap()
            .matches
            .len(),
        1
    );
    fs::write(&path, "Name,Chromosome,Start Location,End Location,Segment Size (cM)\nSynthetisch,2,125,440,4.6\n").unwrap();
    assert_eq!(
        external::supporting_file(fs::File::open(&path).unwrap())
            .unwrap()
            .segments
            .len(),
        1
    );
    let child = import::parse(SAMPLE, &AtomicBool::new(false)).unwrap();
    let parent = format!("{COLUMNS}rs4988235,2,136608646,AA\nrs17822931,16,48258198,CC\n");
    let parent = import::parse(parent.as_bytes(), &AtomicBool::new(false)).unwrap();
    let compare = external::compare(&child, &parent).unwrap();
    assert_eq!(
        (compare.compared, compare.compatible, compare.discordant),
        (2, 1, 1)
    );
}

#[test]
fn signed_catalog_rejects_tampering() {
    let key = SigningKey::from_bytes(&[42; 32]);
    let hex = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let pubkey = hex(key.verifying_key().as_bytes());
    let mut payload: serde_json::Value = serde_json::from_str(catalog::STARTER).unwrap();
    payload["markers"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!([
            "rs90000001",
            "GWAS-Lokus",
            "1",
            12000,
            14000,
            "ACGT"
        ]));
    payload["traits"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "id": "gwas-synthetic",
            "section": "09.1",
            "title": "Synthetischer Test",
            "markers": ["rs90000001"],
            "method": "gwas",
            "evidence": "Test",
            "summary": "Test",
            "limits": "Test",
            "population": "Test",
            "sources": [["Test", "https://example.org"]],
            "study": {
                "reported_trait": "Synthetischer Test",
                "accession": "GCST000001",
                "p_value": "2E-28539",
                "effect": "1.4",
                "effect_context": "OR"
            }
        }));
    let version = payload["version"].as_str().unwrap().to_owned();
    let payload = payload.to_string();
    let manifest = serde_json::json!({"schema":1,"version":version,"origin":"Test",
        "license":"Apache-2.0","builds":["GRCh37","GRCh38"],"sha256":format!("{:x}",Sha256::digest(payload.as_bytes()))}).to_string();
    let signature = hex(&key.sign(manifest.as_bytes()).to_bytes());
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("catalog.json");
    let mut package =
        serde_json::json!({"manifest":manifest,"payload":payload,"signature":signature});
    fs::write(&path, package.to_string()).unwrap();
    let verified = catalog::package(fs::File::open(&path).unwrap(), &pubkey).unwrap();
    assert_eq!(verified.version, version);
    for (row, matched) in [
        ("rs90000001,1,12000,AG", true),
        ("rs90000001,1,12001,AG", false),
        (",1,12000,AG", false),
        ("rs90000001,1,12000,--", false),
    ] {
        let input = format!("{COLUMNS}{row}\n");
        let data = import::parse(input.as_bytes(), &AtomicBool::new(false)).unwrap();
        let (total, findings) = analysis::evaluate_with_coverage(&data, &verified).unwrap();
        assert_eq!(total, 1);
        let hit = findings.iter().find(|finding| finding.item.study.is_some());
        assert_eq!(
            hit.map(|finding| &finding.status),
            matched.then_some(&Status::Research)
        );
    }
    package["payload"] = serde_json::Value::String(format!("{payload} "));
    fs::write(&path, package.to_string()).unwrap();
    assert!(catalog::package(fs::File::open(&path).unwrap(), &pubkey).is_err());
}

#[test]
fn pdf_full_and_short() {
    let catalog = Catalog::starter().unwrap();
    let data = import::parse(SAMPLE, &AtomicBool::new(false)).unwrap();
    let mut model = report::Model::new(
        analysis::summary(&data),
        catalog.version.clone(),
        analysis::evaluate(&data, &catalog).unwrap(),
        true,
    );
    model.sequence = Some(roots_core::cram::Coverage {
        build: import::Build::Grch37,
        reads: 4,
        targets: vec![roots_core::cram::Target {
            id: "synthetic".into(),
            coordinate: "22:2".into(),
            depth: 2,
            bases: [0, 1, 1, 0],
            call: None,
            quality: 0,
        }],
        sites: 1,
        called: 0,
        median_depth: 2,
        merge: Default::default(),
    });
    let full = render(&model, report::Options::default()).unwrap();
    let short = render(
        &model,
        report::Options {
            short: true,
            include_calls: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(full.starts_with(b"%PDF") && short.starts_with(b"%PDF"));
    assert!(full.len() > short.len());
    // ROOTS_PDF_OUT=dir keeps the files for a look at the layout.
    if let Ok(dir) = std::env::var("ROOTS_PDF_OUT") {
        let medical = render(
            &model,
            report::Options {
                short: true,
                include_clinical: true,
                language: roots_core::locale::Language::De,
                ..Default::default()
            },
        )
        .unwrap();
        for (name, bytes) in [
            ("full", &full),
            ("short", &short),
            ("short-medical", &medical),
        ] {
            std::fs::write(format!("{dir}/report-{name}.pdf"), bytes).unwrap();
        }
    }
}

/// No result card breaks across pages and no heading ends a page, in the
/// full, short and medical reports of both languages.
#[test]
fn pdf_cards_and_headings_stay_whole() {
    use roots_core::locale::Language;
    let catalog = Catalog::starter().unwrap();
    let data = import::parse(SAMPLE, &AtomicBool::new(false)).unwrap();
    let model = report::Model::new(
        analysis::summary(&data),
        catalog.version.clone(),
        analysis::evaluate(&data, &catalog).unwrap(),
        true,
    );
    for language in [Language::De, Language::En] {
        for (short, include_clinical) in
            [(false, false), (true, false), (false, true), (true, true)]
        {
            let options = report::Options {
                short,
                include_clinical,
                language,
                ..Default::default()
            };
            let prepared = report::prepare(&model, options).unwrap();
            let problems =
                roots_pdf::layout_problems(prepared.data, roots_pdf::Fonts::bundled()).unwrap();
            assert!(
                problems.is_empty(),
                "{language:?} short={short} medical={include_clinical}: {problems:?}"
            );
        }
    }
}

#[test]
fn additive_score_requires_full_matching_build_and_alleles() {
    use roots_core::pgs::{calculate, Score, Term};
    let model = Score {
        id: "synthetic".into(),
        title: "Synthetic model".into(),
        build: import::Build::Grch37,
        population: "Synthetic".into(),
        source: "https://example.org/test".into(),
        terms: vec![
            Term {
                chromosome: "2".into(),
                position: 136608646,
                effect: 'A',
                other: 'G',
                weight: 0.25,
            },
            Term {
                chromosome: "16".into(),
                position: 48258198,
                effect: 'T',
                other: 'C',
                weight: 0.5,
            },
        ],
    };
    let input = import::parse(SAMPLE, &AtomicBool::new(false)).unwrap();
    let result = calculate(&input, std::slice::from_ref(&model));
    assert_eq!(result[0].raw, Some(1.25));
    let malformed = format!("{COLUMNS}rs4988235,2,136608646,AG\nrs17822931,16,48258198,AA\n");
    let malformed = import::parse(malformed.as_bytes(), &AtomicBool::new(false)).unwrap();
    let result = calculate(&malformed, std::slice::from_ref(&model));
    assert_eq!((result[0].matched, result[0].raw), (1, None));

    {
        let catalog = Catalog::starter().unwrap();
        let mut pdf = report::Model::new(
            analysis::summary(&input),
            catalog.version.clone(),
            analysis::evaluate(&input, &catalog).unwrap(),
            true,
        );
        pdf.scores = calculate(&input, std::slice::from_ref(&model));
        let mut incomplete = calculate(&malformed, &[model]).remove(0);
        incomplete.title = "Incomplete synthetic score".into();
        pdf.scores.push(incomplete);
        // A normal finding in the same section must not suppress the score.
        pdf.findings
            .iter_mut()
            .find(|entry| entry.item.id == "lactase")
            .unwrap()
            .item
            .section = "14.4".into();
        for short in [false, true] {
            let data = render(
                &pdf,
                report::Options {
                    short,
                    ..Default::default()
                },
            )
            .unwrap();
            assert!(data.starts_with(b"%PDF"));
        }
        if let Some(python) = std::env::var_os("ROOTS_TEST_PYTHON") {
            verify_pdf_contents(&mut pdf, &input, Path::new(&python));
        }
    }
}

fn verify_pdf_contents(pdf: &mut report::Model, input: &import::Import, python: &Path) {
    use roots_core::locale::Language;
    let directory = tempfile::tempdir().unwrap();
    let vcf = directory.path().join("reference.vcf");
    fs::write(&vcf, concat!(
        "##fileformat=VCFv4.1\n##source=ClinVar\n##fileDate=2026-01-01\n##reference=GRCh37\n",
        "#CHROM\tPOS\tID\tREF\tALT\tQUAL\tFILTER\tINFO\n",
        "2\t136608646\t999999991\tA\tG\t.\t.\tRS=4988235;CLNSIG=Pathogenic;CLNREVSTAT=criteria_provided;CLNDN=Synthetic_condition\n",
    )).unwrap();
    let mut clinical = clinical::file(
        fs::File::open(&vcf).unwrap(),
        input,
        &AtomicBool::new(false),
    )
    .unwrap();
    clinical.gene_validity = Some(clinical::GeneValidity {
        date: "2026-01-01".into(),
        records: vec![clinical::GeneDisease {
            gene: "TESTGENE".into(),
            hgnc: "HGNC:999999".into(),
            disease: "Synthetic curation".into(),
            mondo: "MONDO:9999999".into(),
            inheritance: "AR".into(),
            classification: "Strong".into(),
            evidence_url: "https://search.clinicalgenome.org/kb/gene-validity/synthetic-test"
                .into(),
        }],
    });
    pdf.clinical = Some(clinical);
    let maternal = directory.path().join("maternal.json");
    fs::write(&maternal, MATERNAL).unwrap();
    pdf.maternal_lineage =
        Some(lineage::maternal_file(fs::File::open(&maternal).unwrap()).unwrap());
    for (language, score, coverage, marker, unavailable) in [
        (
            Language::En,
            "Raw score 1.25",
            "2 / 2 model positions",
            "Digesting milk as an adult",
            "A raw score requires complete coverage",
        ),
        (
            Language::De,
            "Rohscore 1.25",
            "2 / 2 Modellpositionen",
            "Milch vertragen als Erwachsener",
            "Kein Rohscore bei unvollständiger Abdeckung",
        ),
    ] {
        for short in [false, true] {
            for (include_clinical, include_calls) in
                [(false, false), (false, true), (true, false), (true, true)]
            {
                let path = directory.path().join("report.pdf");
                let bytes = render(
                    pdf,
                    report::Options {
                        language,
                        short,
                        include_clinical,
                        include_calls,
                        include_lineage: !include_clinical,
                        ..Default::default()
                    },
                )
                .unwrap();
                fs::write(&path, bytes).unwrap();
                let result = std::process::Command::new(python)
                    .env("PYTHONIOENCODING", "utf-8")
                    .arg("-c")
                    .arg("from pypdf import PdfReader; import sys; print(' '.join(' '.join(p.extract_text() for p in PdfReader(sys.argv[1]).pages).split()))")
                    .arg(&path)
                    .output().unwrap();
                assert!(
                    result.status.success(),
                    "{}",
                    String::from_utf8_lossy(&result.stderr)
                );
                let text = String::from_utf8(result.stdout).unwrap();
                for required in [
                    score,
                    coverage,
                    marker,
                    unavailable,
                    "Synthetic model",
                    "Incomplete synthetic score",
                ] {
                    assert!(
                        text.contains(required),
                        "Missing {required:?} in {language:?}, short={short}"
                    );
                }
                for clinical_detail in [
                    "ClinVar 999999991",
                    "Synthetic condition",
                    "Synthetic curation",
                ] {
                    assert_eq!(
                        text.contains(clinical_detail),
                        include_clinical,
                        "Unexpected {clinical_detail} in {language:?}, short={short}"
                    );
                }
                assert_eq!(text.contains("G × 1"), include_clinical && include_calls);
                assert_eq!(text.contains("H100 · 83.51 %"), !include_clinical);
                assert_eq!(text.contains("phylotree-rcrs@17.3"), !include_clinical);
                let unresolved = language.select(
                    "The assignment remains unresolved.",
                    "Die Zuordnung bleibt offen.",
                );
                assert_eq!(text.contains(unresolved), !include_clinical);
                if !short {
                    let (conclusion, medical) = language.select2(
                        (
                            "The marker supports lactase persistence in adulthood",
                            "TCF7L2 risk allele T",
                        ),
                        (
                            "Der Marker spricht für Laktasepersistenz im Erwachsenenalter",
                            "TCF7L2-Risikoallels T",
                        ),
                    );
                    assert!(
                        text.contains(conclusion),
                        "Missing conclusion in {language:?}"
                    );
                    assert_eq!(
                        text.contains(medical),
                        include_clinical,
                        "Medical conclusion gating failed in {language:?}"
                    );
                    // The everyday headline and the tip follow the same gate.
                    for gated in [
                        language.select(
                            "Slightly raised diabetes risk",
                            "Leicht erhöhtes Diabetesrisiko",
                        ),
                        language.select(
                            "regularly at your check-ups",
                            "Vorsorgeuntersuchung regelmäßig",
                        ),
                    ] {
                        assert_eq!(
                            text.contains(gated),
                            include_clinical,
                            "Gating of {gated:?} failed in {language:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn multi_marker_types_resolve_known_combinations_only() {
    let catalog = Catalog::starter().unwrap();
    let evaluate = |rows: &str| {
        let raw = format!("# reference=GRCh37\nRSID,CHROMOSOME,POSITION,RESULT\n{rows}");
        let data = import::parse(raw.as_bytes(), &AtomicBool::new(false)).unwrap();
        analysis::evaluate(&data, &catalog).unwrap()
    };
    let find = |findings: &[analysis::Finding], id: &str| {
        findings.iter().find(|f| f.item.id == id).cloned().unwrap()
    };
    let apoe = |a: &str, b: &str| {
        find(
            &evaluate(&format!(
                "rs429358,19,45411941,{a}\nrs7412,19,45412079,{b}\n"
            )),
            "apoe",
        )
    };
    let e34 = apoe("CT", "CC");
    assert_eq!(e34.status, Status::Personal);
    assert_eq!(e34.conclusion.as_deref(), Some("APOE ε3/ε4: eine ε4-Kopie"));
    assert!(e34.item.is_clinical());
    assert_eq!(
        apoe("TT", "CC").conclusion.as_deref(),
        Some("APOE ε3/ε3, der häufigste Typ")
    );
    assert_eq!(apoe("CT", "CT").status, Status::Missing);
    assert!(apoe("CT", "CT").conclusion.is_none());
    // ε4 homozygous plus a heterozygous ε2 site is not a supported pattern.
    assert_eq!(apoe("CC", "CT").status, Status::Missing);
    assert_eq!(apoe("CT", "--").status, Status::Missing);

    let cyp2c9 = find(
        &evaluate("rs1799853,10,96702047,CT\nrs1057910,10,96741053,AC\n"),
        "cyp2c9",
    );
    assert_eq!(
        cyp2c9.conclusion.as_deref(),
        Some("CYP2C9: *2-Marker ×1, *3-Marker ×1")
    );
    assert!(cyp2c9.message.contains("derselben Genkopie"));
    let cyp2c19 = find(
        &evaluate("rs4244285,10,96541616,GG\nrs12248560,10,96521657,CT\n"),
        "cyp2c19",
    );
    assert_eq!(
        cyp2c19.conclusion.as_deref(),
        Some("CYP2C19: *2-Marker ×0, *17-Marker ×1")
    );
    let tpmt = find(
        &evaluate("rs1800460,6,18139228,CT\nrs1142345,6,18130918,CT\n"),
        "tpmt",
    );
    assert_eq!(
        tpmt.conclusion.as_deref(),
        Some("TPMT: *3B-Marker ×1, *3C-Marker ×1")
    );
    assert!(tpmt.message.contains("derselben Genkopie"));
    let anonymous_apoe = find(
        &evaluate("local,19,45411941,CT\nrs7412,19,45412079,CC\n"),
        "apoe",
    );
    assert_eq!(anonymous_apoe.status, Status::Missing);
    assert_eq!(
        anonymous_apoe.checks[0].status,
        "Genomort ohne bestätigte rsID"
    );
    let reference_only = find(
        &evaluate("rs4244285,10,96541616,GG\nrs12248560,10,96521657,CC\n"),
        "cyp2c19",
    );
    assert_eq!(
        reference_only.conclusion.as_deref(),
        Some("CYP2C19: *2-Marker ×0, *17-Marker ×0")
    );
    assert!(reference_only.item.limits.contains("keinen vollständigen"));
    let adh1b = find(&evaluate("rs1229984,4,100239319,CT\n"), "adh1b");
    assert_eq!(adh1b.dosage, Some(1));
    assert!(!adh1b.item.is_clinical());
}

#[test]
fn sex_check_and_reverse_strand() {
    let rows = |het_every: usize| {
        let mut raw = String::from("# reference=GRCh37\nRSID,CHROMOSOME,POSITION,RESULT\n");
        for i in 0..600 {
            let call = if het_every > 0 && i % het_every == 0 {
                "AG"
            } else {
                "AA"
            };
            raw.push_str(&format!(
                "rs{},X,{},{call}\n",
                900_000 + i,
                10_000_000 + i * 100
            ));
        }
        // Pseudoautosomal positions never count.
        raw.push_str("rs1,X,100000,AG\n");
        import::parse(raw.as_bytes(), &AtomicBool::new(false)).unwrap()
    };
    let male = analysis::sex_check(&rows(0));
    assert_eq!(
        (male.x_called, male.x_heterozygous, male.pattern),
        (600, 0, Some("xy"))
    );
    assert_eq!(analysis::sex_check(&rows(3)).pattern, Some("xx"));
    assert_eq!(analysis::sex_check(&rows(20)).pattern, None);

    let catalog = Catalog::starter().unwrap();
    let reverse = "# reference=GRCh37\n# strand: reverse\nRSID,CHROMOSOME,POSITION,RESULT\nrs671,12,112241766,CT\nrs713598,7,141673345,GG\n";
    let data = import::parse(reverse.as_bytes(), &AtomicBool::new(false)).unwrap();
    let findings = analysis::evaluate(&data, &catalog).unwrap();
    let alcohol = findings.iter().find(|f| f.item.id == "alcohol").unwrap();
    // C/T on the reverse strand is G/A on the plus strand: one copy of ALDH2*2.
    assert_eq!(alcohol.checks[0].call.as_deref(), Some("AG"));
    assert_eq!(alcohol.dosage, Some(1));
    let bitter = findings.iter().find(|f| f.item.id == "bitter").unwrap();
    assert_eq!(bitter.checks[0].call, None);
}

#[test]
fn medicine_pass_is_one_page_and_includes_medicines() {
    let Some(python) = std::env::var_os("ROOTS_TEST_PYTHON") else {
        return;
    };
    let catalog = Catalog::starter().unwrap();
    // The example carries CYP2C9 *1/*3 and one VKORC1 copy.
    let data = import::parse(SAMPLE, &AtomicBool::new(false)).unwrap();
    let model = report::Model::new(
        analysis::summary(&data),
        catalog.version.clone(),
        analysis::evaluate(&data, &catalog).unwrap(),
        true,
    );
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("pass.pdf");
    // No clinical opt-in in the options: exporting the pass is the opt-in.
    let bytes = render(
        &model,
        report::Options {
            pass: true,
            ..Default::default()
        },
    )
    .unwrap();
    fs::write(&path, bytes).unwrap();
    let result = std::process::Command::new(python)
        .env("PYTHONIOENCODING", "utf-8")
        .arg("-c")
        .arg("from pypdf import PdfReader; import sys; r = PdfReader(sys.argv[1]); print(len(r.pages)); print(' '.join(r.pages[0].extract_text().split()))")
        .arg(&path)
        .output()
        .unwrap();
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(text.starts_with("1\n"), "{text}");
    for expected in [
        "Medicine pass",
        "For information only",
        "*2 marker ×0, *3 marker ×1",
        "VKORC1",
        "SLCO1B1",
    ] {
        assert!(text.contains(expected), "Missing {expected:?} in {text}");
    }
    assert!(!text.contains("Lactase"));
}

#[test]
fn medicine_pass_fits_full_starter_coverage_in_both_languages() {
    let Some(python) = std::env::var_os("ROOTS_TEST_PYTHON") else {
        return;
    };
    let catalog = Catalog::starter().unwrap();
    let mut raw = COLUMNS.to_owned();
    for marker in catalog.markers().unwrap() {
        let [allele, ..] = marker.5.as_bytes() else {
            continue;
        };
        if marker.3 > 0 {
            let allele = char::from(*allele);
            raw.push_str(&format!(
                "{},{},{},{allele}{allele}\n",
                marker.0, marker.2, marker.3
            ));
        }
    }
    let data = import::parse(raw.as_bytes(), &AtomicBool::new(false)).unwrap();
    let model = report::Model::new(
        analysis::summary(&data),
        catalog.version.clone(),
        analysis::evaluate(&data, &catalog).unwrap(),
        true,
    );
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("pass.pdf");
    for language in [
        roots_core::locale::Language::En,
        roots_core::locale::Language::De,
    ] {
        fs::write(
            &path,
            render(
                &model,
                report::Options {
                    language,
                    pass: true,
                    ..Default::default()
                },
            )
            .unwrap(),
        )
        .unwrap();
        let report = std::process::Command::new(&python)
            .args([
                "-c",
                "from pypdf import PdfReader; import sys; print(len(PdfReader(sys.argv[1]).pages))",
            ])
            .arg(&path)
            .output()
            .unwrap();
        assert!(report.status.success(), "{:?}", report.stderr);
        assert_eq!(
            String::from_utf8_lossy(&report.stdout).trim(),
            "1",
            "{language:?}"
        );
    }
}

/// Renders through the same Typst crate and fonts the web app uses.
fn render(model: &report::Model, options: report::Options) -> Result<Vec<u8>, String> {
    let prepared = report::prepare(model, options)?;
    roots_pdf::render(prepared.pass, prepared.data, roots_pdf::Fonts::bundled())
}

/// The same synthetic genotypes in the layouts of five providers give the same
/// findings. A file without a declared build stays unresolved until the user
/// confirms one.
#[test]
fn provider_layouts_give_identical_findings() {
    let catalog = Catalog::starter().unwrap();
    let conclusions = |data: &import::Import| {
        analysis::evaluate(data, &catalog)
            .unwrap()
            .into_iter()
            .map(|f| (f.item.id, f.status, f.conclusion))
            .collect::<Vec<_>>()
    };
    let cancel = AtomicBool::new(false);
    let reference = import::parse(SAMPLE, &cancel).unwrap();
    let expected = conclusions(&reference);
    assert!(expected
        .iter()
        .any(|(_, status, _)| *status == Status::Personal));
    for (name, source) in [
        ("synthetic-23andme.txt", "23andMe"),
        ("synthetic-ancestrydna.txt", "AncestryDNA"),
        ("synthetic-livingdna.txt", "Living DNA"),
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/formats")
            .join(name);
        let data = import::file(fs::File::open(&path).unwrap(), &cancel).unwrap();
        assert_eq!(data.source, Some(source), "{name}");
        assert_eq!(data.build, Some(import::Build::Grch37), "{name}");
        assert_eq!(data.rows.len(), reference.rows.len(), "{name}");
        assert_eq!(conclusions(&data), expected, "{name}");
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/formats/synthetic-familytreedna.csv");
    let mut data = import::file(fs::File::open(&path).unwrap(), &cancel).unwrap();
    assert_eq!(data.build, None);
    assert!(conclusions(&data)
        .iter()
        .all(|(_, status, _)| *status != Status::Personal));
    data.assume_build(import::Build::Grch37).unwrap();
    assert!(data.assumed_build);
    assert_eq!(conclusions(&data), expected);
    // A declared build cannot be overridden.
    let mut declared = import::parse(SAMPLE, &cancel).unwrap();
    assert!(declared.assume_build(import::Build::Grch38).is_err());
}

/// Catalog 1.6.0 effect-allele rules give zero, one, and two copies on both
/// builds. Coordinates and plus-strand alleles were checked against dbSNP.
#[test]
fn catalog_1_6_rules_count_effect_alleles_on_both_builds() {
    let catalog = Catalog::starter().unwrap();
    let cases = [
        (
            "slc24a5-skin",
            "rs1426654",
            "15",
            48426484,
            48134287,
            ["GG", "AG", "AA"],
        ),
        (
            "fut2-secretor",
            "rs601338",
            "19",
            49206674,
            48703417,
            ["GG", "AG", "AA"],
        ),
        (
            "gc-vitamin-d",
            "rs2282679",
            "4",
            72608383,
            71742666,
            ["TT", "GT", "GG"],
        ),
        (
            "edar-hair",
            "rs3827760",
            "2",
            109513601,
            108897145,
            ["AA", "AG", "GG"],
        ),
        (
            "mthfr-c677t",
            "rs1801133",
            "1",
            11856378,
            11796321,
            ["GG", "AG", "AA"],
        ),
        (
            "mc1r-r160w",
            "rs1805008",
            "16",
            89986144,
            89919736,
            ["CC", "CT", "TT"],
        ),
    ];
    for (id, rs, chr, b37, b38, calls) in cases {
        for (build, position) in [("37", b37), ("38", b38)] {
            for (copies, call) in calls.iter().enumerate() {
                let raw = format!(
                    "##reference=build{build}\nRSID,CHROMOSOME,POSITION,RESULT\n{rs},{chr},{position},{call}\n"
                );
                let data = import::parse(raw.as_bytes(), &AtomicBool::new(false)).unwrap();
                let finding = analysis::evaluate(&data, &catalog)
                    .unwrap()
                    .into_iter()
                    .find(|f| f.item.id == id)
                    .unwrap();
                assert_eq!(
                    finding.dosage,
                    Some(copies as u8),
                    "{id} build {build} {call}"
                );
                assert!(finding.conclusion.is_some(), "{id} build {build} {call}");
            }
        }
    }
}

/// Every single-marker effect-allele rule in the starter catalog counts zero,
/// one, and two copies on both builds, using the coordinates and bases the
/// catalog declares.
#[test]
fn every_effect_rule_counts_copies_on_both_builds() {
    let catalog = Catalog::starter().unwrap();
    let raw: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog/starter.json")).unwrap();
    let markers: std::collections::HashMap<&str, &serde_json::Value> = raw["markers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| (m[0].as_str().unwrap(), m))
        .collect();
    let mut checked = 0;
    for rule in raw["traits"].as_array().unwrap() {
        let Some(effect) = rule.get("effect") else {
            continue;
        };
        if rule["markers"].as_array().unwrap().len() != 1 {
            continue;
        }
        let id = rule["id"].as_str().unwrap();
        let rs = effect["marker"].as_str().unwrap();
        let allele = effect["allele"].as_str().unwrap().chars().next().unwrap();
        let marker = markers[rs];
        let other = marker[5]
            .as_str()
            .unwrap()
            .chars()
            .find(|&c| c != allele)
            .unwrap();
        let sorted = |a: char, b: char| {
            if a <= b {
                format!("{a}{b}")
            } else {
                format!("{b}{a}")
            }
        };
        let calls = [
            sorted(other, other),
            sorted(other, allele),
            sorted(allele, allele),
        ];
        for (build, position) in [("37", &marker[3]), ("38", &marker[4])] {
            for (copies, call) in calls.iter().enumerate() {
                let raw = format!(
                    "##reference=build{build}\nRSID,CHROMOSOME,POSITION,RESULT\n{rs},{},{position},{call}\n",
                    marker[2].as_str().unwrap()
                );
                let data = import::parse(raw.as_bytes(), &AtomicBool::new(false)).unwrap();
                let finding = analysis::evaluate(&data, &catalog)
                    .unwrap()
                    .into_iter()
                    .find(|f| f.item.id == id)
                    .unwrap();
                assert_eq!(
                    finding.dosage,
                    Some(copies as u8),
                    "{id} build {build} {call}"
                );
                assert!(finding.conclusion.is_some(), "{id} build {build} {call}");
            }
        }
        checked += 1;
    }
    assert!(checked >= 50, "only {checked} effect rules");
}

/// Built-in genetic scores: a file carrying every score-raising allele lands
/// at the top, one carrying none at the bottom, on both builds; findings only
/// appear for scores with genotyped variants.
#[test]
fn trait_scores_follow_effect_alleles_on_both_builds() {
    let raw: serde_json::Value =
        serde_json::from_str(include_str!("../../../catalog/gwas-scores.json")).unwrap();
    let score = raw["traits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "score-oba-vt0001253")
        .expect("height score");
    let id = score["id"].as_str().unwrap();
    for (build, column) in [("37", 2), ("38", 3)] {
        let mut percentiles = Vec::new();
        for raising in [true, false] {
            let mut file = format!("##reference=build{build}\nRSID,CHROMOSOME,POSITION,RESULT\n");
            for v in score["variants"].as_array().unwrap() {
                // The effect allele raises the score when its weight is positive.
                let effect = (v[6].as_f64().unwrap() > 0.0) == raising;
                let base = v[if effect { 4 } else { 5 }].as_str().unwrap();
                file += &format!(
                    "{},{},{},{base}{base}\n",
                    v[0].as_str().unwrap(),
                    v[1].as_str().unwrap(),
                    v[column]
                );
            }
            let data = import::parse(file.as_bytes(), &AtomicBool::new(false)).unwrap();
            let findings = roots_core::trait_scores::evaluate(&data);
            let finding = findings.iter().find(|f| f.item.id == id).unwrap();
            assert_eq!(finding.status, analysis::Status::Personal);
            let detail = finding.score.as_ref().unwrap();
            assert_eq!(detail.matched, detail.total);
            percentiles.push(detail.percentile.unwrap());
        }
        assert!(
            percentiles[0] == 99.0 && percentiles[1] == 1.0,
            "build {build}: {percentiles:?}"
        );
    }
    let data = import::parse(SAMPLE, &AtomicBool::new(false)).unwrap();
    assert!(roots_core::trait_scores::evaluate(&data).iter().all(|f| f
        .score
        .as_ref()
        .unwrap()
        .matched
        > 0));
}

#[test]
fn context_orders_steps_and_new_results_reach_the_pdf() {
    let catalog = Catalog::starter().unwrap();
    let data = import::parse(SAMPLE, &AtomicBool::new(false)).unwrap();
    let mut model = report::Model::new(
        analysis::summary(&data),
        catalog.version.clone(),
        analysis::evaluate(&data, &catalog).unwrap(),
        true,
    );
    assert!(model.overview.steps.iter().all(|s| s.fits.is_empty()));
    // The example carries CYP2C9 *1/*3, so a painkiller in the context fits the medicine pass.
    model.context = serde_json::from_str(
        r#"{"age":null,"sex":"male","smoking":null,"medicines":["painkiller"]}"#,
    )
    .unwrap();
    model.refresh_overview();
    let first = &model.overview.steps[0];
    assert_eq!(first.action.id, "medicine-pass");
    assert_eq!(first.fits, ["Du nimmst gerade Ibuprofen oder Celecoxib."]);
    let Some(python) = std::env::var_os("ROOTS_TEST_PYTHON") else {
        return;
    };
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("report.pdf");
    let bytes = render(
        &model,
        report::Options {
            include_clinical: true,
            language: roots_core::locale::Language::En,
            ..Default::default()
        },
    )
    .unwrap();
    fs::write(&path, bytes).unwrap();
    let result = std::process::Command::new(python)
        .env("PYTHONIOENCODING", "utf-8")
        .arg("-c")
        .arg("from pypdf import PdfReader; import sys; r = PdfReader(sys.argv[1]); print(' '.join(' '.join(p.extract_text().split()) for p in r.pages))")
        .arg(&path)
        .output()
        .unwrap();
    let text = String::from_utf8(result.stdout).unwrap();
    for expected in [
        "Fits what you told us: You are taking ibuprofen or celecoxib.",
        "Probably blood group A",
        "Usual DPD breakdown (activity score 2)",
        "Increased sensitivity to warfarin",
        "No sign of G6PD deficiency",
        "No APOL1 risk variant",
    ] {
        assert!(text.contains(expected), "Missing {expected:?}");
    }
}
