//! Comprehensive behavioral integration tests for `pptx5-opc`:
//! - ZIP store & DEFLATE round-trip archive writing and reading
//! - CRC-32 checksum verification & Fail-Closed corruption detection
//! - Zlib compression/decompression + Fail-Closed bomb size limit
//! - Path traversal (`../`, absolute paths, NUL bytes) Fail-Closed rejection
//! - `ArchiveLimits` max entries & max uncompressed bytes enforcement
//! - OPC path normalization (`normalize_opc_path`, `rels_path_for`, `resolve_rels_target`)
//! - Part mutation (`set_part`, `set_part_stored`, `remove_part`, `is_dirty`)
//! - `audit_opc_package` dangling target & cycle detection.

use pptx5_opc::{
    audit_opc_package, crc32_checksum, normalize_opc_part_name, normalize_opc_path, rels_path_for,
    resolve_rels_target, validate_opc_entry_path, zlib_compress, zlib_decompress, ArchiveLimits,
    OpcError, OpcPackage, ZipSecurityPolicy,
};

#[test]
fn crc32_matches_ieee_standard_test_vector() {
    // IEEE 802.3 standard check value for ASCII "123456789" is 0xCBF43926
    assert_eq!(crc32_checksum(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32_checksum(b""), 0x0000_0000);
}

#[test]
fn zlib_roundtrip_across_empty_small_and_repetitive_payloads() {
    for payload in [
        b"".to_vec(),
        b"Hello OOXML OPC!".to_vec(),
        b"ABCD".repeat(4_096),
        (0u8..=255).cycle().take(8_192).collect::<Vec<u8>>(),
    ] {
        let compressed = zlib_compress(&payload).expect("compress");
        let restored = zlib_decompress(&compressed, payload.len() + 64).expect("decompress");
        assert_eq!(restored, payload);
    }
}

#[test]
fn zlib_decompress_rejects_oversized_payload_and_corrupt_adler32_fail_closed() {
    let big = vec![b'Z'; 65_536];
    let compressed = zlib_compress(&big).expect("compress");
    assert!(
        zlib_decompress(&compressed, 1024).is_err(),
        "decompression exceeding expected_limit must fail closed"
    );

    let mut corrupt = compressed;
    let last = corrupt.len() - 1;
    corrupt[last] ^= 0x55;
    assert!(
        zlib_decompress(&corrupt, 131_072).is_err(),
        "corrupted Adler-32 trailer must fail closed"
    );
}

#[test]
fn opc_package_roundtrip_preserves_stored_and_deflated_parts_and_dirty_tracking() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part_stored(
        "mimetype",
        b"application/vnd.oasis.opendocument.presentation".to_vec(),
    );
    pkg.set_part(
        "[Content_Types].xml",
        br#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>"#.to_vec(),
    );
    pkg.set_part("ppt/presentation.xml", b"<p:presentation/>".repeat(200));

    assert!(pkg.is_dirty("mimetype"));
    assert!(pkg.is_dirty("ppt/presentation.xml"));
    assert_eq!(pkg.part_names().len(), 3);

    let bytes = pkg.to_bytes().expect("serialize zip");
    let reopened = OpcPackage::from_bytes(&bytes, ArchiveLimits::default()).expect("reopen zip");
    assert_eq!(reopened.part_names().len(), 3);
    assert_eq!(
        reopened.get_part("mimetype").as_deref(),
        Some(&b"application/vnd.oasis.opendocument.presentation"[..])
    );
    assert_eq!(
        reopened.get_part("ppt/presentation.xml").as_deref(),
        Some(&b"<p:presentation/>".repeat(200)[..])
    );
    assert!(reopened.get_part_str("[Content_Types].xml").is_ok());

    let mut mutated = reopened;
    mutated.remove_part("mimetype");
    assert!(mutated.get_part("mimetype").is_none());
    let bytes2 = mutated.to_bytes().expect("re-serialize after delete");
    let reopened2 = OpcPackage::from_bytes(&bytes2, ArchiveLimits::default()).expect("reopen 2");
    assert_eq!(reopened2.part_names().len(), 2);
}

#[test]
fn opc_package_corrupted_crc_and_truncated_archive_fail_closed() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part(
        "ppt/slides/slide1.xml",
        b"<p:sld><p:cSld/></p:sld>".repeat(40),
    );
    let raw = pkg.to_bytes().expect("zip");

    // Truncated archive must fail closed
    assert!(OpcPackage::from_bytes(&raw[..16], ArchiveLimits::default()).is_err());

    // Mutate payload byte to invalidate CRC-32 / deflate stream
    let mut tampered = raw.clone();
    let idx = 40.min(tampered.len() - 1);
    tampered[idx] ^= 0xFF;
    let res = OpcPackage::from_bytes(&tampered, ArchiveLimits::default());
    if let Ok(p) = res {
        // Lazy decompression catches corruption on read
        assert!(
            p.get_part("ppt/slides/slide1.xml").is_none()
                || p.get_part_str("ppt/slides/slide1.xml").is_err()
        );
    }
}

#[test]
fn archive_limits_enforce_max_entries_and_max_total_bytes_fail_closed() {
    let mut pkg = OpcPackage::new_empty();
    for i in 0..8 {
        pkg.set_part(&format!("ppt/slides/slide{}.xml", i), vec![b'X'; 512]);
    }
    let bytes = pkg.to_bytes().expect("zip");

    let tight_entries = ArchiveLimits {
        max_entries: 4,
        ..ArchiveLimits::default()
    };
    assert!(
        matches!(
            OpcPackage::from_bytes(&bytes, tight_entries),
            Err(OpcError::LimitExceeded(_))
        ),
        "exceeding max_entries must return LimitExceeded"
    );

    let tight_bytes = ArchiveLimits {
        max_total_uncompressed_bytes: 1024,
        ..ArchiveLimits::default()
    };
    assert!(
        matches!(
            OpcPackage::from_bytes(&bytes, tight_bytes),
            Err(OpcError::LimitExceeded(_))
        ),
        "exceeding max_total_uncompressed_bytes must return LimitExceeded"
    );
}

#[test]
fn path_validation_and_normalization_reject_traversal_and_resolve_relative_targets() {
    assert_eq!(
        validate_opc_entry_path("ppt/slides/slide1.xml", true).expect("valid"),
        "ppt/slides/slide1.xml"
    );
    assert!(validate_opc_entry_path("../etc/passwd", true).is_err());
    assert!(validate_opc_entry_path("ppt/../../secret.txt", true).is_err());
    assert!(validate_opc_entry_path("ppt/slides/\0bad.xml", true).is_err());

    assert_eq!(
        normalize_opc_path("ppt/slides/slide1.xml", "../media/image1.png"),
        "ppt/media/image1.png"
    );
    assert_eq!(
        normalize_opc_path("ppt/presentation.xml", "slides/slide1.xml"),
        "ppt/slides/slide1.xml"
    );
    assert_eq!(
        rels_path_for("ppt/slides/slide1.xml"),
        "ppt/slides/_rels/slide1.xml.rels"
    );
    assert_eq!(rels_path_for(""), "_rels/.rels");

    assert_eq!(
        normalize_opc_part_name("/ppt/slides//slide1.xml"),
        Ok("ppt/slides/slide1.xml".to_string())
    );
    assert_eq!(
        resolve_rels_target("ppt/slides/slide1.xml", "../charts/chart1.xml"),
        Ok("ppt/charts/chart1.xml".to_string())
    );
    assert!(resolve_rels_target("ppt/slides/slide1.xml", "../../../../escape.xml").is_err());
}

#[test]
fn security_audit_detects_dangling_rels_targets_and_accepts_clean_package() {
    let mut clean = OpcPackage::new_empty();
    clean.set_part(
        "[Content_Types].xml",
        br#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/></Types>"#.to_vec(),
    );
    clean.set_part(
        "_rels/.rels",
        br#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/></Relationships>"#.to_vec(),
    );
    clean.set_part("ppt/presentation.xml", b"<p:presentation/>".to_vec());

    let clean_report = audit_opc_package(&clean, ArchiveLimits::default());
    assert!(clean_report.valid);
    assert_eq!(clean_report.dangling_targets, 0);
    assert_eq!(clean_report.rels_edges_checked, 1);

    // Add a dangling relationship pointing to a missing slide
    clean.set_part(
        "ppt/_rels/presentation.xml.rels",
        br#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId9" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/missing.xml"/></Relationships>"#.to_vec(),
    );
    let bad_report = audit_opc_package(&clean, ArchiveLimits::default());
    assert_eq!(bad_report.dangling_targets, 1);
    assert!(!bad_report.findings.is_empty());
}

#[test]
fn zip_security_policy_enforces_single_entry_limit_and_compression_ratio() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/zero.bin", vec![0u8; 2 * 1024 * 1024]);
    let bytes = pkg.to_bytes().expect("zip");

    let strict_size = ZipSecurityPolicy {
        max_single_entry_bytes: 512 * 1024,
        ..ZipSecurityPolicy::default()
    };
    assert!(OpcPackage::from_bytes_with_policy(&bytes, strict_size).is_err());

    let strict_ratio = ZipSecurityPolicy {
        max_compression_ratio: 10,
        ..ZipSecurityPolicy::default()
    };
    assert!(OpcPackage::from_bytes_with_policy(&bytes, strict_ratio).is_err());

    let relaxed = ZipSecurityPolicy {
        max_compression_ratio: 5000,
        ..ZipSecurityPolicy::default()
    };
    assert!(OpcPackage::from_bytes_with_policy(&bytes, relaxed).is_ok());
}
