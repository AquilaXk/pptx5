#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use pptx5_xml::{canonicalize_ooxml_element, parse_xml, prescan_xml_swar, serialize_xml};

fuzz_target!(|data: &[u8]| {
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
});
