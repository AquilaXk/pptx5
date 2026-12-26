//! End-to-end OOXML Namespace-URI resolution tests.
//!
//! Rewrites namespace prefixes across entire `.pptx` packages (`p:` -> `pres:`, `a:` -> `draw:`,
//! `r:` -> `rel:`, `c:` -> `cht:`, `dgm:` -> `diag:`, `dsp:` -> `dspd:`, `mc:` -> `compat:`)
//! and proves full parse + layout + pixel-identical (`100.0% 0-LSB`) rendering, plus default
//! namespace (`xmlns="..."`) and prefix-spoofing rejection invariants.

use pptx5_engine::{build_sample_presentation, ArchiveLimits, PresentationSession};
use pptx5_opc::OpcPackage;
use pptx5_xml::{ns, parse_xml, serialize_xml, XmlElement, XmlNode};
use std::path::Path;

fn rewrite_prefix_in_qname(qname: &str, mapping: &[(&str, &str)]) -> String {
    if let Some((pref, local)) = qname.split_once(':') {
        for &(old, new) in mapping {
            if pref == old {
                return format!("{new}:{local}");
            }
        }
    }
    qname.to_string()
}

fn rewrite_element_prefixes(el: &mut XmlElement, mapping: &[(&str, &str)]) {
    el.name = rewrite_prefix_in_qname(&el.name, mapping);
    for (k, v) in &mut el.attrs {
        if let Some(pref) = k.strip_prefix("xmlns:") {
            for &(old, new) in mapping {
                if pref == old {
                    *k = format!("xmlns:{new}");
                    break;
                }
            }
        } else {
            let new_k = rewrite_prefix_in_qname(k, mapping);
            if new_k == "Requires" || new_k.ends_with(":Ignorable") || new_k == "Ignorable" {
                let rewritten: Vec<String> = v
                    .split_whitespace()
                    .map(|tok| {
                        mapping
                            .iter()
                            .find(|&&(old, _)| old == tok)
                            .map(|&(_, new)| new.to_string())
                            .unwrap_or_else(|| tok.to_string())
                    })
                    .collect();
                *v = rewritten.join(" ");
            }
            *k = new_k;
        }
    }
    for child in &mut el.children {
        if let XmlNode::Element(ch) = child {
            rewrite_element_prefixes(ch, mapping);
        }
    }
}

fn rewrite_pptx_prefixes(bytes: &[u8], mapping: &[(&str, &str)]) -> Vec<u8> {
    let limits = ArchiveLimits {
        max_entries: 4_096,
        max_single_entry_bytes: 32 * 1024 * 1024,
        max_total_uncompressed_bytes: 128 * 1024 * 1024,
    };
    let mut pkg = OpcPackage::from_bytes(bytes, limits).expect("open source OPC");
    let names: Vec<String> = pkg.part_names().to_vec();
    for name in names {
        if !name.ends_with(".xml") && !name.ends_with(".rels") {
            continue;
        }
        let Ok(xml_str) = pkg.get_part_str(&name) else {
            continue;
        };
        let Ok(mut doc) = parse_xml(xml_str) else {
            continue;
        };
        rewrite_element_prefixes(&mut doc.root, mapping);
        let serialized = serialize_xml(&doc);
        pkg.set_part(&name, serialized.into_bytes());
    }
    pkg.to_bytes().expect("repack rewritten OPC")
}

#[test]
fn full_pptx_package_custom_namespace_prefixes_render_pixel_identical() {
    let mapping: &[(&str, &str)] = &[
        ("p", "pres"),
        ("a", "draw"),
        ("r", "rel"),
        ("c", "cht"),
        ("dgm", "diag"),
        ("dsp", "dspd"),
        ("mc", "compat"),
        ("m", "omml"),
    ];

    let sample_bytes = build_sample_presentation()
        .expect("build sample")
        .export_pptx()
        .expect("export sample");

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let smartart_bytes =
        std::fs::read(root.join("tests/fixtures/upstream_samples/apache-poi/SmartArt.pptx"))
            .expect("read SmartArt.pptx");
    let chart_bytes =
        std::fs::read(root.join("tests/fixtures/upstream_samples/apache-poi/line-chart.pptx"))
            .expect("read line-chart.pptx");
    let math_bytes =
        std::fs::read(root.join("tests/fixtures/targeted_samples/math_quadratic_formula.pptx"))
            .expect("read math_quadratic_formula.pptx");
    let uncached_sa_bytes = std::fs::read(
        root.join("tests/fixtures/targeted_samples/uncached_smartart_hierarchy_org.pptx"),
    )
    .expect("read uncached_smartart_hierarchy_org.pptx");

    let limits = ArchiveLimits {
        max_entries: 4_096,
        max_single_entry_bytes: 32 * 1024 * 1024,
        max_total_uncompressed_bytes: 128 * 1024 * 1024,
    };

    for (label, orig_bytes) in [
        ("init-sample", sample_bytes),
        ("SmartArt.pptx", smartart_bytes),
        ("line-chart.pptx", chart_bytes),
        ("math_quadratic_formula.pptx", math_bytes),
        ("uncached_smartart_hierarchy_org.pptx", uncached_sa_bytes),
    ] {
        let rewritten_bytes = rewrite_pptx_prefixes(&orig_bytes, mapping);

        // Verify the rewritten package actually uses the custom prefixes (not legacy p:/a:/r:).
        let rewritten_pkg =
            OpcPackage::from_bytes(&rewritten_bytes, limits).expect("open rewritten pkg");
        let pres_xml = rewritten_pkg
            .get_part_str("ppt/presentation.xml")
            .expect("presentation.xml");
        assert!(
            pres_xml.contains("<pres:presentation") && pres_xml.contains("xmlns:pres="),
            "{label}: expected rewritten pres: prefix in presentation.xml"
        );
        assert!(
            !pres_xml.contains("<p:presentation"),
            "{label}: legacy p: prefix must be gone from presentation.xml"
        );

        let orig_sess = PresentationSession::open(&orig_bytes, limits).expect("open original");
        let rewr_sess =
            PresentationSession::open(&rewritten_bytes, limits).expect("open rewritten");
        assert_eq!(
            orig_sess.slide_count(),
            rewr_sess.slide_count(),
            "{label}: slide count mismatch"
        );

        for s_idx in 0..orig_sess.slide_count() {
            let orig_surf = orig_sess
                .render_slide_raster(s_idx, 72.0)
                .expect("render original");
            let rewr_surf = rewr_sess
                .render_slide_raster(s_idx, 72.0)
                .expect("render rewritten");
            let parity = pptx5_raster::compare_raster_surfaces(&orig_surf, &rewr_surf);
            assert_eq!(
                orig_surf.pixels, rewr_surf.pixels,
                "{label}#{s_idx}: pixel mismatch after namespace prefix rewrite (exact={:.4}%, ssim={:.6})",
                parity.exact_0lsb_pct, parity.ssim
            );
        }
    }
}

#[test]
fn xml_dom_namespace_uri_supports_default_xmlns_and_rejects_prefix_spoofing() {
    let default_ns_xml = format!(
        r#"<sld xmlns="{pml}" xmlns:rel="{rel}"><cSld><spTree><sp><nvSpPr><cNvPr id="7" name="Box"/></nvSpPr><blip rel:embed="rId9"/></sp></spTree></cSld></sld>"#,
        pml = ns::PML,
        rel = ns::REL
    );
    let doc = parse_xml(&default_ns_xml).expect("parse default xmlns");
    assert!(doc.root.matches_tag("p:sld"));
    assert!(doc.root.matches_ns(ns::PML, "sld"));
    let csld = doc
        .root
        .find_child("p:cSld")
        .expect("find p:cSld via default xmlns");
    let sp_tree = csld
        .find_child_uri(ns::PML, "spTree")
        .expect("find spTree via URI");
    let sp = sp_tree.find_child("p:sp").expect("find p:sp");
    let blip = sp.find_child("blip").expect("find blip");
    assert_eq!(blip.attr("r:embed"), Some("rId9"));
    assert_eq!(blip.attr_uri(ns::REL, "embed"), Some("rId9"));

    // Spoofed `p:` prefix bound to a non-OOXML URI must NOT match `p:sld` or `ns::PML`.
    let spoof_xml = r#"<p:sld xmlns:p="http://example.invalid/spoof" xmlns:r="http://example.invalid/not-rel"><p:cSld r:id="rId1"/></p:sld>"#;
    let spoof = parse_xml(spoof_xml).expect("parse spoof");
    assert!(!spoof.root.matches_tag("p:sld"));
    assert!(!spoof.root.matches_ns(ns::PML, "sld"));
    assert!(spoof.root.find_child("p:cSld").is_none());
    let raw_child = spoof.root.child_elements().next().expect("child");
    assert_eq!(raw_child.attr("r:id"), None);
    assert_eq!(raw_child.attr_uri(ns::REL, "id"), None);
}
