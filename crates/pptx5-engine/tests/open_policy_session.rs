//! Session-level open policy: decrypted-bytes entry point, external relationship policy,
//! and byte-clean round trip.

use pptx5_engine::{
    ArchiveLimits, EngineError, ExternalRelationshipPolicy, OpcError, OpcPackage,
    PresentationSession, ZipSecurityPolicy,
};

fn deck_with_unc_hyperlink() -> Vec<u8> {
    let sess = PresentationSession::new_widescreen_16x9().expect("deck");
    let bytes = sess.export_pptx().expect("export");
    let allow = ZipSecurityPolicy {
        external_relationships: ExternalRelationshipPolicy::Allow,
        ..ZipSecurityPolicy::default()
    };
    let mut pkg = OpcPackage::from_bytes_with_policy(&bytes, allow).expect("pkg");
    let rels_path = "ppt/slides/_rels/slide1.xml.rels";
    let rels = pkg.get_part_str(rels_path).expect("slide rels").replace(
        "</Relationships>",
        "<Relationship Id=\"rIdX\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"\\\\host\\share\\a.lnk\" TargetMode=\"External\"/></Relationships>",
    );
    pkg.set_part(rels_path, rels.into_bytes());
    pkg.to_bytes().expect("bytes")
}

#[test]
fn session_open_quarantines_by_default_and_honors_reject_and_allow() {
    let bytes = deck_with_unc_hyperlink();

    let sess = PresentationSession::open(&bytes, ArchiveLimits::default()).expect("open");
    assert_eq!(sess.package().quarantined_external_relationships().len(), 1);
    let saved = sess.export_pptx().expect("save");
    assert!(!String::from_utf8_lossy(
        &OpcPackage::from_bytes(&saved, ArchiveLimits::default())
            .expect("reopen")
            .get_part("ppt/slides/_rels/slide1.xml.rels")
            .expect("rels")
    )
    .contains("host"));

    let reject = ZipSecurityPolicy {
        external_relationships: ExternalRelationshipPolicy::Reject,
        ..ZipSecurityPolicy::default()
    };
    assert!(matches!(
        PresentationSession::open_with_policy(&bytes, reject),
        Err(EngineError::Opc(OpcError::UnsafeExternalRelationship(_)))
    ));

    let allow = ZipSecurityPolicy {
        external_relationships: ExternalRelationshipPolicy::Allow,
        ..ZipSecurityPolicy::default()
    };
    let kept = PresentationSession::open_with_policy(&bytes, allow).expect("allow");
    assert!(kept
        .package()
        .quarantined_external_relationships()
        .is_empty());
}

#[test]
fn from_package_and_export_round_trip_plain_bytes() {
    let sess = PresentationSession::new_widescreen_16x9().expect("deck");
    let bytes = sess.export_pptx().expect("export");
    assert!(bytes.starts_with(b"PK\x03\x04"));
    let pkg = OpcPackage::from_bytes(&bytes, ArchiveLimits::default()).expect("pkg");
    let reopened = PresentationSession::from_package(pkg).expect("from_package");
    assert_eq!(reopened.slide_count(), 1);
    let again = reopened.export_pptx().expect("export again");
    assert_eq!(again, reopened.export_pptx().expect("deterministic"));
}
