//! Comprehensive behavioral integration tests for `pptx5-xml`:
//! - SWAR structural prescanner vs scalar byte scan equivalence on UTF-8 & ASCII documents
//! - Namespace-aware `local_name`, `matches_tag`, `effective_children` (mc:AlternateContent)
//! - Attribute getters (`attr_i64`, `attr_i32`, `attr_u32`, `attr_bool`) and mutations
//! - Entity escaping/unescaping (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`, decimal & hex refs)
//! - Fail-Closed security guards: XXE `<!DOCTYPE>`, custom entities, XML 1.0 control chars,
//!   max depth, max node count, mismatched tags, unclosed tags, duplicate attributes
//! - Lossless XML round-trip serialization (`serialize_xml`).

use pptx5_xml::{
    escape_xml_attr, escape_xml_text, is_valid_xml10_char, local_tag_name, parse_xml,
    parse_xml_with_limits, prescan_xml_swar, serialize_xml, unescape_xml, unescape_xml_checked,
    XmlElement, XmlError, XmlNode,
};

#[test]
fn swar_prescan_matches_scalar_structural_positions_on_large_utf8_xml() {
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><p:sld xmlns:p="urn:p">"#);
    for i in 0..120 {
        xml.push_str(&format!(
            r#"<p:sp id="{i}" name="Shape &amp; 제목_{i}"><a:t>Value &lt;{i}&gt; = "ok"</a:t></p:sp>"#
        ));
    }
    xml.push_str("</p:sld>");

    let swar = prescan_xml_swar(xml.as_bytes());
    let expected_open = xml.as_bytes().iter().filter(|&&b| b == b'<').count();
    let expected_amp = xml.as_bytes().iter().filter(|&&b| b == b'&').count();
    let expected_quote = xml.as_bytes().iter().filter(|&&b| b == b'"').count();
    assert_eq!(swar.open_angle_count, expected_open);
    assert_eq!(swar.entity_amp_count, expected_amp);
    assert_eq!(swar.quote_count, expected_quote);
    assert!(swar.tag_bloom.0 != 0);
}

#[test]
fn xml_element_namespace_helpers_and_typed_attribute_parsers() {
    assert_eq!(local_tag_name("p:spTree"), "spTree");
    assert_eq!(local_tag_name("a:srgbClr"), "srgbClr");
    assert_eq!(local_tag_name("plain"), "plain");

    let doc = parse_xml(
        r#"<p:xfrm rot="5400000" flipH="1" flipV="false" neg="-42" count="128"><a:off x="914400" y="0"/></p:xfrm>"#,
    )
    .expect("parse");
    let root = &doc.root;
    assert_eq!(root.local_name(), "xfrm");
    assert!(root.matches_tag("xfrm"));
    assert!(root.matches_tag("p:xfrm"));
    assert!(!root.matches_tag("a:xfrm"));

    assert_eq!(root.attr_i32("rot"), Some(5_400_000));
    assert_eq!(root.attr_i64("neg"), Some(-42));
    assert_eq!(root.attr_u32("count"), Some(128));
    assert_eq!(root.attr_bool("flipH"), Some(true));
    assert_eq!(root.attr_bool("flipV"), Some(false));
    assert_eq!(root.attr_i64("missing"), None);

    let mut mutated = root.clone();
    mutated.set_attr("rot", "0");
    assert_eq!(mutated.attr_i32("rot"), Some(0));
    let off = mutated.ensure_child_mut("a:off");
    assert_eq!(off.attr_i64("x"), Some(914_400));
    let ext = mutated.ensure_child_mut("a:ext");
    ext.set_attr("cx", "1000");
    assert_eq!(
        mutated.find_child("ext").and_then(|e| e.attr_i64("cx")),
        Some(1000)
    );
}

#[test]
fn xml_entity_unescaping_and_escaping_roundtrip_and_invalid_entity_rejection() {
    let raw = r#"5 &lt; 10 &amp; 10 &gt; 5 &quot;hi&quot; &apos;ok&apos; &#65; &#x42; &#x1F600;"#;
    assert_eq!(
        unescape_xml_checked(raw).expect("valid entities"),
        "5 < 10 & 10 > 5 \"hi\" 'ok' A B \u{1F600}"
    );
    assert_eq!(
        unescape_xml(raw),
        "5 < 10 & 10 > 5 \"hi\" 'ok' A B \u{1F600}"
    );

    let original = "A < B & C > \"D\" 'E'";
    let esc_text = escape_xml_text(original);
    let esc_attr = escape_xml_attr(original);
    assert_eq!(unescape_xml_checked(&esc_text).expect("text rt"), original);
    assert_eq!(unescape_xml_checked(&esc_attr).expect("attr rt"), original);

    // Custom entity & forbidden control character references fail closed
    assert!(matches!(
        unescape_xml_checked("&customEntity;"),
        Err(XmlError::ForbiddenConstruct(_))
    ));
    assert!(matches!(
        unescape_xml_checked("&#0;"),
        Err(XmlError::ForbiddenControlChar(0))
    ));
    assert!(matches!(
        unescape_xml_checked("&#x0B;"),
        Err(XmlError::ForbiddenControlChar(0x0B))
    ));

    assert!(is_valid_xml10_char(0x09));
    assert!(is_valid_xml10_char(0x0A));
    assert!(is_valid_xml10_char(0x0D));
    assert!(is_valid_xml10_char(0x20));
    assert!(!is_valid_xml10_char(0x00));
    assert!(!is_valid_xml10_char(0x08));
    assert!(!is_valid_xml10_char(0x0C));
    assert!(!is_valid_xml10_char(0xD800));
}

#[test]
fn xml_parser_handles_cdata_comments_pi_and_mc_alternate_content() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
    <!-- top-level comment -->
    <p:spTree xmlns:p="urn:p" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006">
      <p:sp id="1"><a:t><![CDATA[Raw <tag> & text]]></a:t></p:sp>
      <mc:AlternateContent>
        <mc:Choice Requires="a14"><p:sp id="2"/></mc:Choice>
        <mc:Fallback><p:sp id="3"/></mc:Fallback>
      </mc:AlternateContent>
    </p:spTree>"#;

    let doc = parse_xml(xml).expect("parse complex xml");
    let eff = doc.root.effective_children();
    assert_eq!(eff.len(), 2);
    assert_eq!(eff[0].attr("id"), Some("1"));
    assert_eq!(eff[0].text_content(), "Raw <tag> & text");
    assert!(eff[1].attr("id") == Some("2") || eff[1].attr("id") == Some("3"));
}

#[test]
fn xml_parser_fail_closed_on_xxe_deep_nesting_node_limit_and_syntax_errors() {
    assert!(matches!(
        parse_xml("<!DOCTYPE foo [<!ENTITY x \"y\">]><a/>"),
        Err(XmlError::ForbiddenConstruct(_))
    ));
    assert!(parse_xml("<a><b></a></b>").is_err(), "mismatched tag");
    assert!(parse_xml("<a><b>").is_err(), "unclosed tag");
    assert!(parse_xml("").is_err(), "empty input");
    assert!(parse_xml("<a>\x00</a>").is_err(), "raw NUL control byte");

    // Depth limit enforcement
    let mut deep = String::new();
    for _ in 0..40 {
        deep.push_str("<a>");
    }
    for _ in 0..40 {
        deep.push_str("</a>");
    }
    assert!(parse_xml_with_limits(&deep, 16, 10_000).is_err());
    assert!(parse_xml_with_limits(&deep, 64, 10_000).is_ok());

    // Node count limit enforcement
    let wide = format!("<root>{}</root>", "<item/>".repeat(50));
    assert!(parse_xml_with_limits(&wide, 64, 10).is_err());
    assert!(parse_xml_with_limits(&wide, 64, 100).is_ok());
}

#[test]
fn xml_roundtrip_serialization_preserves_structure_text_and_attributes() {
    let mut root = XmlElement::new("p:sld");
    root.set_attr(
        "xmlns:p",
        "http://schemas.openxmlformats.org/presentationml/2006/main",
    );
    let mut child = XmlElement::new("p:note");
    child.set_attr("label", r#"A & "B" <C>"#);
    child
        .children
        .push(XmlNode::Text("Line 1 & Line 2 <ok>".to_string()));
    root.children.push(XmlNode::Element(child));

    let doc = pptx5_xml::XmlDocument {
        declaration: Some(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#.to_string()),
        root,
    };
    let serialized = serialize_xml(&doc);
    let reparsed = parse_xml(&serialized).expect("reparse serialized");
    assert_eq!(reparsed, doc);
}
