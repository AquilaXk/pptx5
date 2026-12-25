//! Genuine behavioral tests for `pptx5-xml` (SWAR scanner, strict limits, entities, DOM, serialization).

use pptx5_xml::{
    escape_xml_attr, escape_xml_text, local_tag_name, parse_xml, parse_xml_with_limits,
    prescan_xml_swar, serialize_xml, unescape_xml, unescape_xml_checked, XmlError,
};

#[test]
fn local_tag_name_strips_namespace_prefix() {
    assert_eq!(local_tag_name("p:sld"), "sld");
    assert_eq!(local_tag_name("a:srgbClr"), "srgbClr");
    assert_eq!(local_tag_name("plain"), "plain");
}

#[test]
fn entity_unescape_handles_named_decimal_and_hex_references() {
    assert_eq!(unescape_xml("&amp;&lt;&gt;&quot;&apos;"), "&<>\"'");
    assert_eq!(unescape_xml("A&#66;C&#x44;"), "ABCD");
    assert_eq!(unescape_xml("&#xD55C;&#xAE00;"), "한글");
    assert_eq!(
        unescape_xml_checked("safe &amp; &#x20AC;").expect("valid"),
        "safe & €"
    );
}

#[test]
fn entity_escape_roundtrips_special_chars_for_text_and_attr() {
    let raw = "5 < 10 & 10 > 5 \"quoted\" 'single'";
    let esc_t = escape_xml_text(raw);
    assert!(!esc_t.contains('<'));
    assert_eq!(unescape_xml(&esc_t), raw);

    let esc_a = escape_xml_attr(raw);
    assert!(!esc_a.contains('"'));
    assert_eq!(unescape_xml(&esc_a), raw);
}

#[test]
fn parse_xml_handles_nested_elements_attributes_and_text() {
    let src = r#"<?xml version="1.0" encoding="UTF-8"?>
<p:sld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" show="1">
  <p:cSld name="Slide &amp; 1">
    <p:spTree><p:sp id="7"><a:t>Hello 한글</a:t></p:sp></p:spTree>
  </p:cSld>
</p:sld>"#;
    let doc = parse_xml(src).expect("parse valid xml");
    assert_eq!(doc.root.local_name(), "sld");
    assert_eq!(doc.root.attr("show"), Some("1"));
    let csld = doc.root.find_child("cSld").expect("cSld");
    assert_eq!(csld.attr("name"), Some("Slide & 1"));
    let text = doc
        .root
        .find_child("cSld")
        .and_then(|c| c.find_child("spTree"))
        .and_then(|t| t.find_child("sp"))
        .and_then(|s| s.find_child("t"))
        .map(|t| t.text_content());
    assert_eq!(text.as_deref(), Some("Hello 한글"));
}

#[test]
fn parse_xml_handles_comments_cdata_and_processing_instructions() {
    let src = r#"<?xml version="1.0"?><!-- comment --><root><?pi data?><t><![CDATA[<raw>&text]]></t></root>"#;
    let doc = parse_xml(src).expect("parse cdata/comment");
    let t = doc.root.find_child("t").expect("t");
    assert_eq!(t.text_content(), "<raw>&text");
}

#[test]
fn parse_xml_rejects_xxe_doctype_entity_expansion_fail_closed() {
    let xxe = r#"<?xml version="1.0"?>
<!DOCTYPE foo [ <!ENTITY xxe SYSTEM "file:///etc/passwd"> ]>
<root>&xxe;</root>"#;
    assert!(
        parse_xml(xxe).is_err(),
        "DOCTYPE / XXE payload must be rejected Fail-Closed"
    );
}

#[test]
fn parse_xml_rejects_billion_laughs_entity_bomb() {
    let bomb = r#"<!DOCTYPE lolz [
  <!ENTITY lol "lol">
  <!ENTITY lol2 "&lol;&lol;&lol;&lol;">
]><lolz>&lol2;</lolz>"#;
    assert!(parse_xml(bomb).is_err());
}

#[test]
fn parse_xml_rejects_mismatched_and_unclosed_tags() {
    assert!(parse_xml("<a><b></a>").is_err());
    assert!(parse_xml("<a><b>").is_err());
    assert!(parse_xml("").is_err());
    assert!(parse_xml("   ").is_err());
    assert!(parse_xml("<a attr=\"unterminated>").is_err());
}

#[test]
fn parse_xml_with_limits_enforces_max_depth() {
    let mut deep = String::new();
    for _ in 0..80 {
        deep.push_str("<a>");
    }
    for _ in 0..80 {
        deep.push_str("</a>");
    }
    assert!(parse_xml_with_limits(&deep, 32, 1024 * 1024).is_err());
    assert!(parse_xml_with_limits(&deep, 128, 1024 * 1024).is_ok());
}

#[test]
fn parse_xml_with_limits_enforces_max_elements() {
    let doc = format!("<root>{}</root>", "<c/>".repeat(600));
    assert!(parse_xml_with_limits(&doc, 64, 512).is_err());
    assert!(parse_xml_with_limits(&doc, 64, 1024).is_ok());
}

#[test]
fn serialize_xml_roundtrips_complex_attributes_and_self_closing_nodes() {
    let src = r#"<p:sp id="42" name="A &amp; B"><p:nvSpPr/><a:t>Line 1 &lt;2&gt;</a:t></p:sp>"#;
    let doc = parse_xml(src).expect("parse");
    let out = serialize_xml(&doc);
    let doc2 = parse_xml(&out).expect("reparse");
    assert_eq!(doc2.root.attr("id"), Some("42"));
    assert_eq!(doc2.root.attr("name"), Some("A & B"));
    assert_eq!(
        doc2.root.find_child("t").expect("t").text_content(),
        "Line 1 <2>"
    );
}

#[test]
fn swar_prescan_exact_on_unaligned_and_multiword_buffers() {
    for len in 0..=40 {
        let mut buf = vec![b'a'; len];
        if len > 2 {
            buf[0] = b'<';
            buf[len / 2] = b'&';
            buf[len - 1] = b'"';
        }
        let stats = prescan_xml_swar(&buf);
        assert_eq!(
            stats.open_angle_count,
            buf.iter().filter(|&&b| b == b'<').count()
        );
        assert_eq!(
            stats.entity_amp_count,
            buf.iter().filter(|&&b| b == b'&').count()
        );
        assert_eq!(
            stats.quote_count,
            buf.iter().filter(|&&b| b == b'"').count()
        );
    }
}

#[test]
fn swar_prescan_counts_lines_accurately() {
    let stats = prescan_xml_swar(b"<a>\n<b>\n<c/>\n</b>\n</a>");
    assert_eq!(stats.line_count, 5);
    assert_eq!(stats.open_angle_count, 5);
}

#[test]
fn xml_element_attr_numeric_helpers_parse_cleanly() {
    let doc = parse_xml(r#"<a:off x="-12345" y="914400" sz="1800" rot="5400000"/>"#).expect("ok");
    assert_eq!(doc.root.attr_i64("x"), Some(-12345));
    assert_eq!(doc.root.attr_i64("y"), Some(914400));
    assert_eq!(doc.root.attr_u32("sz"), Some(1800));
    assert_eq!(doc.root.attr_i64("missing"), None);
}

#[test]
fn xml_error_implements_display_and_error_trait() {
    let err = parse_xml("<broken>").expect_err("must fail");
    let _: &dyn std::error::Error = &err;
    assert!(!format!("{}", err).is_empty());
    let _: XmlError = err;
}

#[test]
fn utf8_multibyte_cjk_rtl_and_emoji_survive_xml_roundtrip() {
    let src = "<a:t>한국어 日本語 العربية 🚀✨</a:t>";
    let doc = parse_xml(src).expect("parse utf8");
    let out = serialize_xml(&doc);
    let doc2 = parse_xml(&out).expect("reparse utf8");
    assert_eq!(doc2.root.text_content(), "한국어 日本語 العربية 🚀✨");
}
