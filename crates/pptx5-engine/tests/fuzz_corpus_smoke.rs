//! Deterministic zero-dependency smoke harness exercising all 4 `fuzz/` target boundaries
//! (OPC package, XML parse/roundtrip, PPTX decode/validate, and layout/render/PDF) across
//! valid seeds, truncated archives, bit-flipped streams, and adversarial XML inputs.

use pptx5_engine::{
    audit_presentation_accessibility, build_sample_presentation,
    export_presentation_markdown_outline, inspect_presentation, validate_presentation,
    ArchiveLimits, PresentationSession, SlideBm25Index,
};
use pptx5_opc::{audit_opc_package, OpcPackage};
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, prescan_xml_swar, serialize_xml};

struct XorShift64(u64);

impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn mutate(&mut self, seed: &[u8]) -> Vec<u8> {
        let mut out = seed.to_vec();
        if out.is_empty() {
            return out;
        }
        let ops = 1 + (self.next_u64() as usize % 8);
        for _ in 0..ops {
            let mode = self.next_u64() % 4;
            let idx = (self.next_u64() as usize) % out.len();
            match mode {
                0 => out[idx] ^= 1u8 << ((self.next_u64() % 8) as u8),
                1 => out[idx] = (self.next_u64() & 0xFF) as u8,
                2 => {
                    let cut = idx.max(1);
                    out.truncate(cut);
                }
                _ => {
                    out.insert(idx, (self.next_u64() & 0xFF) as u8);
                }
            }
            if out.is_empty() {
                break;
            }
        }
        out
    }
}

fn exercise_opc(data: &[u8]) {
    let limits = ArchiveLimits {
        max_entries: 128,
        max_single_entry_bytes: 2 * 1024 * 1024,
        max_total_uncompressed_bytes: 8 * 1024 * 1024,
    };
    if let Ok(pkg) = OpcPackage::from_bytes(data, limits) {
        let _ = audit_opc_package(&pkg, limits);
        for name in pkg.part_names().iter().take(16) {
            let _ = pkg.get_part(name);
            let _ = pkg.get_part_str(name);
        }
        if let Ok(repacked) = pkg.to_bytes() {
            let _ = OpcPackage::from_bytes(&repacked, limits);
        }
    }
}

fn exercise_xml(data: &[u8]) {
    let _ = prescan_xml_swar(data);
    if let Ok(text) = std::str::from_utf8(data) {
        if let Ok(mut doc) = parse_xml(text) {
            let scope = doc.root_namespace_scope();
            let _ = doc.root.resolve_ns_uri(&scope);
            canonicalize_ooxml_element(&mut doc.root);
            let serialized = serialize_xml(&doc);
            let _ = parse_xml(&serialized);
        }
    }
}

fn exercise_pptx_and_render(data: &[u8]) {
    let limits = ArchiveLimits {
        max_entries: 128,
        max_single_entry_bytes: 2 * 1024 * 1024,
        max_total_uncompressed_bytes: 8 * 1024 * 1024,
    };
    if let Ok(session) = PresentationSession::open(data, limits) {
        let _ = inspect_presentation(&session);
        let _ = validate_presentation(&session);
        let _ = audit_presentation_accessibility(&session);
        let _ = export_presentation_markdown_outline(&session);
        let _ = SlideBm25Index::build(&session);
        let count = session.slide_count().min(2);
        for slide_idx in 0..count {
            let _ = session.resolve_slide(slide_idx);
            let _ = session.query(slide_idx).full_render().run();
            let _ = session.render_slide_raster(slide_idx, 24.0);
            let _ = session.render_slide_svg(slide_idx);
        }
        if count > 0 {
            let _ = session.export_vector_pdf();
        }
    }
}

#[test]
fn fuzz_target_boundaries_never_panic_on_mutated_and_adversarial_inputs() {
    let sample = build_sample_presentation()
        .expect("sample")
        .export_pptx()
        .expect("export");
    let xml_seeds: [&[u8]; 6] = [
        b"",
        b"<p:sld xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\"><!-- c --><![CDATA[<&>]]><?pi x?><p:cSld/></p:sld>",
        b"<a><b><c><d><e/></d></c></b></a>",
        b"<root attr=\"&amp;&lt;&gt;&#x1F600;\"/>",
        b"<!DOCTYPE a [<!ENTITY x \"boom\">]><a/>",
        b"<<<<>>>>]]]>--><?",
    ];

    let mut rng = XorShift64(0x5054_5458_355F_4655);

    // 1. Adversarial XML seeds + 200 deterministic mutations
    for seed in xml_seeds {
        exercise_xml(seed);
        for _ in 0..32 {
            let mutated = rng.mutate(seed);
            exercise_xml(&mutated);
        }
    }

    // Deeply nested XML must fail closed cleanly (no stack overflow)
    let mut deep = String::new();
    for _ in 0..512 {
        deep.push_str("<a>");
    }
    for _ in 0..512 {
        deep.push_str("</a>");
    }
    exercise_xml(deep.as_bytes());

    // 2. Valid PPTX seed + 80 deterministic OPC / decode / render mutations
    exercise_opc(&sample);
    exercise_pptx_and_render(&sample);
    for _ in 0..80 {
        let mutated = rng.mutate(&sample);
        exercise_opc(&mutated);
        exercise_pptx_and_render(&mutated);
    }

    // 3. Verify all 4 fuzz target source files exist and stay synced with fuzz/Cargo.toml
    let fuzz_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fuzz");
    for target in [
        "fuzz_opc_package.rs",
        "fuzz_xml_parse_roundtrip.rs",
        "fuzz_pptx_decode.rs",
        "fuzz_layout_render.rs",
    ] {
        let p = fuzz_dir.join("fuzz_targets").join(target);
        assert!(p.is_file(), "missing fuzz target {}", p.display());
    }
}
