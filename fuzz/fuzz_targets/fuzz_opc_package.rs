#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use pptx5_opc::{audit_opc_package, ArchiveLimits, OpcPackage};

fuzz_target!(|data: &[u8]| {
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
});
