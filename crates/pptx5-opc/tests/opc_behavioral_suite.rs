//! Genuine behavioral tests for `pptx5-opc` (ZIP, DEFLATE, CRC32, OPC security & limits).

use pptx5_opc::{
    audit_opc_package, crc32_checksum, normalize_opc_path, rels_path_for, validate_opc_entry_path,
    zlib_compress, zlib_decompress, ArchiveLimits, OpcError, OpcPackage,
};

#[test]
fn crc32_matches_ieee_known_vectors() {
    assert_eq!(crc32_checksum(b""), 0x0000_0000);
    assert_eq!(crc32_checksum(b"123456789"), 0xCBF4_3926);
    assert_ne!(crc32_checksum(b"pptx5"), crc32_checksum(b"pptx6"));
}

#[test]
fn zlib_compress_decompress_roundtrip_empty_and_large() {
    let empty_c = zlib_compress(b"").expect("compress empty");
    assert_eq!(
        zlib_decompress(&empty_c, 64).expect("decompress empty"),
        b""
    );

    let payload: Vec<u8> = (0..16_384)
        .map(|i| ((i * 37 + (i >> 4)) & 0xFF) as u8)
        .collect();
    let compressed = zlib_compress(&payload).expect("compress 16KiB");
    assert!(compressed.len() < payload.len());
    let restored = zlib_decompress(&compressed, payload.len()).expect("decompress 16KiB");
    assert_eq!(restored, payload);
}

#[test]
fn zlib_decompress_rejects_bomb_over_limit_fail_closed() {
    let zeros = vec![0u8; 65_536];
    let compressed = zlib_compress(&zeros).expect("compress zeros");
    assert!(compressed.len() < 1024);
    let err = zlib_decompress(&compressed, 4096);
    assert!(err.is_err(), "zlib bomb exceeding limit must fail closed");
}

#[test]
fn zlib_decompress_rejects_corrupted_stream() {
    assert!(zlib_decompress(b"not-a-zlib-stream", 1024).is_err());
    assert!(zlib_decompress(&[0x78, 0x9C, 0xFF, 0xFF], 1024).is_err());
}

#[test]
fn validate_opc_entry_path_blocks_zip_slip_traversal() {
    assert!(validate_opc_entry_path("../etc/passwd", true).is_err());
    assert!(validate_opc_entry_path("ppt/../../secret.txt", true).is_err());
    assert!(validate_opc_entry_path("..\\windows\\system32", true).is_err());
    assert!(validate_opc_entry_path("/absolute/path.xml", true).is_err());
    assert!(validate_opc_entry_path("ppt/slides/slide1.xml", true).is_ok());
}

#[test]
fn validate_opc_entry_path_normalizes_clean_relative_paths() {
    let p = validate_opc_entry_path("ppt/slides/slide1.xml", true).expect("valid");
    assert_eq!(p, "ppt/slides/slide1.xml");
}

#[test]
fn normalize_opc_path_resolves_parent_segments() {
    assert_eq!(
        normalize_opc_path("ppt/slides/slide1.xml", "../slideLayouts/slideLayout1.xml"),
        "ppt/slideLayouts/slideLayout1.xml"
    );
    assert_eq!(
        normalize_opc_path("ppt/slides/slide1.xml", "../media/image1.png"),
        "ppt/media/image1.png"
    );
    assert_eq!(
        normalize_opc_path("ppt/presentation.xml", "slides/slide1.xml"),
        "ppt/slides/slide1.xml"
    );
    assert_eq!(
        normalize_opc_path("ppt/slides/slide1.xml", "/ppt/theme/theme1.xml"),
        "ppt/theme/theme1.xml"
    );
}

#[test]
fn rels_path_for_computes_standard_ecma376_rels_paths() {
    assert_eq!(rels_path_for(""), "_rels/.rels");
    assert_eq!(
        rels_path_for("ppt/presentation.xml"),
        "ppt/_rels/presentation.xml.rels"
    );
    assert_eq!(
        rels_path_for("ppt/slides/slide1.xml"),
        "ppt/slides/_rels/slide1.xml.rels"
    );
}

#[test]
fn opc_package_create_write_read_roundtrip_multiple_parts() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("[Content_Types].xml", b"<Types/>".to_vec());
    pkg.set_part("ppt/presentation.xml", b"<p:presentation/>".to_vec());
    pkg.set_part("ppt/media/bin.dat", vec![0, 1, 2, 3, 254, 255]);

    let bytes = pkg.to_bytes().expect("serialize zip");
    assert_eq!(&bytes[0..4], b"PK\x03\x04");

    let reopened = OpcPackage::from_bytes(&bytes, ArchiveLimits::default()).expect("reopen");
    assert_eq!(
        reopened.get_part("[Content_Types].xml").as_deref(),
        Some(&b"<Types/>"[..])
    );
    assert_eq!(
        reopened.get_part("ppt/presentation.xml").as_deref(),
        Some(&b"<p:presentation/>"[..])
    );
    assert_eq!(
        reopened.get_part("ppt/media/bin.dat").as_deref(),
        Some(&[0, 1, 2, 3, 254, 255][..])
    );
}

#[test]
fn opc_package_remove_part_and_deterministic_reserialize() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("a.xml", b"<a/>".to_vec());
    pkg.set_part("b.xml", b"<b/>".to_vec());
    pkg.remove_part("a.xml");
    assert!(pkg.get_part("a.xml").is_none());

    let b1 = pkg.to_bytes().expect("bytes 1");
    let b2 = pkg.to_bytes().expect("bytes 2");
    assert_eq!(b1, b2, "OPC ZIP serialization must be byte-deterministic");
}

#[test]
fn opc_package_enforces_max_entries_limit() {
    let mut pkg = OpcPackage::new_empty();
    for i in 0..10 {
        pkg.set_part(&format!("part{}.xml", i), b"<p/>".to_vec());
    }
    let bytes = pkg.to_bytes().expect("zip");
    let tight = ArchiveLimits {
        max_entries: 5,
        max_single_entry_bytes: 1024 * 1024,
        max_total_uncompressed_bytes: 2 * 1024 * 1024,
    };
    let err = OpcPackage::from_bytes(&bytes, tight);
    assert!(err.is_err(), "exceeding max_entries must fail closed");
}

#[test]
fn opc_package_enforces_single_entry_byte_limit() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("big.bin", vec![b'A'; 8192]);
    let bytes = pkg.to_bytes().expect("zip");
    let tight = ArchiveLimits {
        max_entries: 64,
        max_single_entry_bytes: 1024,
        max_total_uncompressed_bytes: 65_536,
    };
    assert!(OpcPackage::from_bytes(&bytes, tight).is_err());
}

#[test]
fn opc_package_enforces_total_uncompressed_limit() {
    let mut pkg = OpcPackage::new_empty();
    for i in 0..8 {
        pkg.set_part(&format!("chunk{}.bin", i), vec![b'X'; 2048]);
    }
    let bytes = pkg.to_bytes().expect("zip");
    let tight = ArchiveLimits {
        max_entries: 64,
        max_single_entry_bytes: 4096,
        max_total_uncompressed_bytes: 4096,
    };
    assert!(OpcPackage::from_bytes(&bytes, tight).is_err());
}

#[test]
fn opc_package_detects_corrupted_crc32_and_truncated_archive() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part(
        "slide.xml",
        b"<p:sld>important payload data</p:sld>".to_vec(),
    );
    let mut bytes = pkg.to_bytes().expect("zip");
    // Truncate
    assert!(OpcPackage::from_bytes(&bytes[..bytes.len() / 2], ArchiveLimits::default()).is_err());
    // Corrupt payload byte inside local entry
    if let Some(pos) = bytes.windows(7).position(|w| w == b"payload") {
        bytes[pos] ^= 0x55;
        assert!(OpcPackage::from_bytes(&bytes, ArchiveLimits::default()).is_err());
    }
}

#[test]
fn opc_package_rejects_empty_and_non_zip_inputs() {
    assert!(OpcPackage::from_bytes(b"", ArchiveLimits::default()).is_err());
    assert!(OpcPackage::from_bytes(b"NOT_A_ZIP_AT_ALL", ArchiveLimits::default()).is_err());
    // OLE2 CFB header (legacy .ppt / encrypted .pptx) must fail closed cleanly
    let ole_magic = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    assert!(OpcPackage::from_bytes(&ole_magic, ArchiveLimits::default()).is_err());
}

#[test]
fn opc_audit_reports_clean_stats_for_valid_package() {
    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("[Content_Types].xml", b"<Types/>".to_vec());
    pkg.set_part("ppt/slides/slide1.xml", b"<p:sld/>".to_vec());
    let audit = audit_opc_package(&pkg, ArchiveLimits::default());
    assert_eq!(audit.part_count, 2);
}

#[test]
fn opc_error_implements_display_and_std_error() {
    let err = OpcError::MalformedZip("synthetic test");
    let msg = format!("{}", err);
    assert!(msg.contains("synthetic test"));
    let dyn_err: &dyn std::error::Error = &err;
    assert!(!dyn_err.to_string().is_empty());
}
