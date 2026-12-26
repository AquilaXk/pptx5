#![forbid(unsafe_code)]
//! Pure-Rust Open Packaging Conventions (ECMA-376 Part 2) ZIP container,
//! 100% pure-Rust cross-platform DEFLATE/ZLIB/CRC32 codec (zero FFI, Windows MSVC + WASM32 ready),
//! fail-closed `ZipSecurityPolicy` bomb/traversal/overlap/ZIP64/encryption hardening,
//! on-demand lazy entry decompression with bounded LRU caching, and OASIS ODF 1.2 Stored `mimetype`.
//!
//! ## Example
//!
//! ```
//! use pptx5_opc::{ArchiveLimits, OpcError, OpcPackage};
//!
//! let mut pkg = OpcPackage::new_empty();
//! pkg.set_part("[Content_Types].xml", b"<Types/>".to_vec());
//! let bytes = pkg.to_bytes()?;
//! let reopened = OpcPackage::from_bytes(&bytes, ArchiveLimits::default())?;
//! assert_eq!(reopened.get_part_str("[Content_Types].xml")?, "<Types/>");
//! # Ok::<(), OpcError>(())
//! ```

mod cfb;
pub(crate) mod deflate_pure;
mod external_rels;
#[doc(hidden)]
pub mod ole_package;
mod package_validator;
pub use cfb::{CfbContainer, CfbLimits};
pub use external_rels::{
    classify_external_target, ExternalRelationshipPolicy, ExternalTargetKind,
    QuarantinedRelationship, MAX_RELATIONSHIPS_PER_PART, QUARANTINED_TARGET,
};
pub use ole_package::{
    build_cfbf_ole10_container, extract_cfbf_ole10_payload, synthesize_ole_icon_rgba,
    unwrap_ole10_native_stream, wrap_ole10_native_stream, DecodedOle10Payload, OleObjectKind,
    OlePackageSpec,
};
pub use package_validator::{
    audit_opc_package, normalize_opc_part_name, resolve_rels_target, OpcAuditFinding,
    OpcAuditSeverity, OpcPackageAuditReport,
};

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::convert::TryFrom;
use std::fmt;
use std::sync::{Arc, Mutex};

/// Default maximum allowed ZIP uncompressed-to-compressed inflation ratio (100x).
pub const DEFAULT_MAX_COMPRESSION_RATIO: usize = 100;
const LAZY_DECODE_LRU_MAX_BYTES: usize = 16 * 1024 * 1024;
const LAZY_DECODE_LRU_MAX_ENTRIES: usize = 64;

/// Resource ceilings enforced while opening and decompressing OPC ZIP archives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArchiveLimits {
    pub max_entries: usize,
    pub max_single_entry_bytes: usize,
    pub max_total_uncompressed_bytes: usize,
}

impl Default for ArchiveLimits {
    fn default() -> Self {
        Self {
            max_entries: 10_000,
            max_single_entry_bytes: 64 * 1024 * 1024,
            max_total_uncompressed_bytes: 256 * 1024 * 1024,
        }
    }
}

/// Fail-Closed ZIP parser security policy defending against bombs, path traversal, and overlaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZipSecurityPolicy {
    pub max_entries: usize,
    pub max_single_entry_bytes: usize,
    pub max_total_uncompressed_bytes: usize,
    pub max_compression_ratio: usize,
    pub reject_encrypted: bool,
    pub reject_zip64: bool,
    pub reject_path_traversal: bool,
    pub reject_duplicates: bool,
    pub reject_overlapping_entries: bool,
    /// Open-time handling of relationships that point outside the package
    /// (default: [`ExternalRelationshipPolicy::Quarantine`]).
    pub external_relationships: ExternalRelationshipPolicy,
}

impl Default for ZipSecurityPolicy {
    fn default() -> Self {
        Self::from(ArchiveLimits::default())
    }
}

impl From<ArchiveLimits> for ZipSecurityPolicy {
    fn from(lim: ArchiveLimits) -> Self {
        Self {
            max_entries: lim.max_entries,
            max_single_entry_bytes: lim.max_single_entry_bytes,
            max_total_uncompressed_bytes: lim.max_total_uncompressed_bytes,
            max_compression_ratio: DEFAULT_MAX_COMPRESSION_RATIO,
            reject_encrypted: true,
            reject_zip64: true,
            reject_path_traversal: true,
            reject_duplicates: true,
            reject_overlapping_entries: true,
            external_relationships: ExternalRelationshipPolicy::Quarantine,
        }
    }
}

/// Errors returned by Fail-Closed ZIP / Open Packaging Conventions operations.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpcError {
    MalformedZip(&'static str),
    LimitExceeded(&'static str),
    UnsupportedCompression(u16),
    CodecFailure(&'static str),
    PartNotFound(String),
    /// An external relationship (`rels part#Id`) was refused by
    /// [`ExternalRelationshipPolicy::Reject`].
    UnsafeExternalRelationship(String),
}

impl fmt::Display for OpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedZip(msg) => write!(f, "malformed zip container: {}", msg),
            Self::LimitExceeded(msg) => write!(f, "security limit exceeded: {}", msg),
            Self::UnsupportedCompression(m) => {
                write!(f, "unsupported zip compression method {}", m)
            }
            Self::CodecFailure(msg) => write!(f, "deflate codec failure: {}", msg),
            Self::PartNotFound(name) => write!(f, "opc part not found: {}", name),
            Self::UnsafeExternalRelationship(rel) => {
                write!(f, "external relationship rejected by policy: {}", rel)
            }
        }
    }
}

impl std::error::Error for OpcError {}

/// Computes the IEEE 802.3 CRC-32 checksum of `bytes`.
#[inline]
pub fn crc32_checksum(bytes: &[u8]) -> u32 {
    deflate_pure::crc32_pure(bytes)
}

#[inline]
fn inflate_raw_entry(compressed: &[u8], expected_limit: usize) -> Result<Vec<u8>, OpcError> {
    deflate_pure::inflate_raw_pure(compressed, expected_limit)
}

#[inline]
fn deflate_raw_entry(uncompressed: &[u8]) -> Result<Vec<u8>, OpcError> {
    Ok(deflate_pure::deflate_raw_pure(uncompressed))
}

/// Decompresses an RFC 1950 ZLIB stream with a Fail-Closed `expected_limit` ceiling.
#[inline]
pub fn zlib_decompress(compressed: &[u8], expected_limit: usize) -> Result<Vec<u8>, OpcError> {
    deflate_pure::inflate_zlib_pure(compressed, expected_limit)
}

/// Compresses `uncompressed` into an RFC 1950 ZLIB stream.
#[inline]
pub fn zlib_compress(uncompressed: &[u8]) -> Result<Vec<u8>, OpcError> {
    Ok(deflate_pure::deflate_zlib_pure(uncompressed))
}

#[derive(Debug, Clone)]
enum PartBacking {
    /// Zero-copy slice into shared `archive_raw` (`method == 0` Stored or `method == 8` Deflate).
    ArchiveSlice {
        data_start: usize,
        data_end: usize,
        uncomp_len: usize,
    },
    /// Modified or newly authored uncompressed payload.
    Owned(Vec<u8>),
}

#[derive(Debug, Clone)]
struct StoredPart {
    name: String,
    backing: PartBacking,
    method: u16,
    crc32: u32,
    dirty: bool,
}

#[derive(Debug, Default)]
struct DecodedLruCache {
    order: VecDeque<String>,
    entries: BTreeMap<String, Arc<[u8]>>,
    total_bytes: usize,
}

impl DecodedLruCache {
    fn get(&mut self, key: &str) -> Option<Arc<[u8]>> {
        let hit = self.entries.get(key).cloned()?;
        if let Some(pos) = self.order.iter().position(|k| k == key) {
            self.order.remove(pos);
        }
        self.order.push_back(key.to_string());
        Some(hit)
    }

    fn insert(&mut self, key: String, bytes: Arc<[u8]>) {
        let len = bytes.len();
        if len > LAZY_DECODE_LRU_MAX_BYTES / 2 {
            return;
        }
        self.remove(&key);
        while (self.entries.len() >= LAZY_DECODE_LRU_MAX_ENTRIES
            || self.total_bytes.saturating_add(len) > LAZY_DECODE_LRU_MAX_BYTES)
            && !self.order.is_empty()
        {
            if let Some(oldest) = self.order.pop_front() {
                if let Some(removed) = self.entries.remove(&oldest) {
                    self.total_bytes = self.total_bytes.saturating_sub(removed.len());
                }
            }
        }
        self.total_bytes = self.total_bytes.saturating_add(len);
        self.order.push_back(key.clone());
        self.entries.insert(key, bytes);
    }

    fn remove(&mut self, key: &str) {
        if let Some(removed) = self.entries.remove(key) {
            self.total_bytes = self.total_bytes.saturating_sub(removed.len());
            if let Some(pos) = self.order.iter().position(|k| k == key) {
                self.order.remove(pos);
            }
        }
    }
}

/// Lossless Open Packaging Conventions (`.pptx`/`.odp`) ZIP archive with lazy LRU part decompression.
pub struct OpcPackage {
    archive_raw: Option<Arc<[u8]>>,
    order: Vec<String>,
    parts: BTreeMap<String, StoredPart>,
    decoded_cache: Mutex<DecodedLruCache>,
    quarantined: Vec<QuarantinedRelationship>,
}

impl fmt::Debug for OpcPackage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpcPackage")
            .field("order", &self.order)
            .field("part_count", &self.parts.len())
            .finish()
    }
}

impl Clone for OpcPackage {
    fn clone(&self) -> Self {
        Self {
            archive_raw: self.archive_raw.clone(),
            order: self.order.clone(),
            parts: self.parts.clone(),
            decoded_cache: Mutex::new(DecodedLruCache::default()),
            quarantined: self.quarantined.clone(),
        }
    }
}

fn read_u16_le(buf: &[u8], off: usize) -> Result<u16, OpcError> {
    let end = off
        .checked_add(2)
        .ok_or(OpcError::MalformedZip("u16 offset overflow"))?;
    if end > buf.len() {
        return Err(OpcError::MalformedZip("unexpected eof reading u16"));
    }
    Ok(u16::from_le_bytes([buf[off], buf[off + 1]]))
}

fn read_u32_le(buf: &[u8], off: usize) -> Result<u32, OpcError> {
    let end = off
        .checked_add(4)
        .ok_or(OpcError::MalformedZip("u32 offset overflow"))?;
    if end > buf.len() {
        return Err(OpcError::MalformedZip("unexpected eof reading u32"));
    }
    Ok(u32::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
    ]))
}

fn has_zip64_extra_field(extra: &[u8]) -> bool {
    let mut pos = 0usize;
    while let Some(hdr_end) = pos.checked_add(4) {
        if hdr_end > extra.len() {
            break;
        }
        let header_id = u16::from_le_bytes([extra[pos], extra[pos + 1]]);
        let data_sz = u16::from_le_bytes([extra[pos + 2], extra[pos + 3]]) as usize;
        if header_id == 0x0001 {
            return true;
        }
        match hdr_end.checked_add(data_sz) {
            Some(next) if next <= extra.len() => pos = next,
            _ => break,
        }
    }
    false
}

pub fn validate_opc_entry_path(raw_name: &str, reject_traversal: bool) -> Result<String, OpcError> {
    if raw_name.is_empty() {
        return Err(OpcError::MalformedZip("empty zip entry path"));
    }
    for b in raw_name.bytes() {
        if b < 0x20 || b == 0x7F {
            return Err(OpcError::MalformedZip(
                "control or NUL character in zip entry path",
            ));
        }
    }
    if reject_traversal {
        if raw_name.contains('\\') {
            return Err(OpcError::MalformedZip("backslash in zip entry path"));
        }
        if raw_name.starts_with('/') {
            return Err(OpcError::MalformedZip("absolute leading slash in zip path"));
        }
        if raw_name.contains(':') {
            return Err(OpcError::MalformedZip(
                "drive letter or colon in zip entry path",
            ));
        }
        for seg in raw_name.split('/') {
            if seg == ".." || seg == "." {
                return Err(OpcError::MalformedZip(
                    "relative traversal segment in zip entry path",
                ));
            }
        }
    }
    let clean = raw_name.trim_start_matches('/').to_string();
    Ok(clean)
}

pub fn normalize_opc_path(base_part: &str, target: &str) -> String {
    if let Some(stripped) = target.strip_prefix('/') {
        return stripped.to_string();
    }
    let base_dir = match base_part.rfind('/') {
        Some(idx) => &base_part[..idx],
        None => "",
    };
    let mut stack: Vec<&str> = if base_dir.is_empty() {
        Vec::new()
    } else {
        base_dir.split('/').collect()
    };
    for seg in target.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        } else if seg == ".." {
            stack.pop();
        } else {
            stack.push(seg);
        }
    }
    stack.join("/")
}

pub fn rels_path_for(part_path: &str) -> String {
    if part_path.is_empty() {
        return "_rels/.rels".to_string();
    }
    match part_path.rfind('/') {
        Some(idx) => format!("{}/_rels/{}.rels", &part_path[..idx], &part_path[idx + 1..]),
        None => format!("_rels/{}.rels", part_path),
    }
}

impl OpcPackage {
    pub fn new_empty() -> Self {
        Self {
            archive_raw: None,
            order: Vec::new(),
            parts: BTreeMap::new(),
            decoded_cache: Mutex::new(DecodedLruCache::default()),
            quarantined: Vec::new(),
        }
    }

    pub fn from_bytes(bytes: &[u8], limits: ArchiveLimits) -> Result<Self, OpcError> {
        Self::from_bytes_with_policy(bytes, ZipSecurityPolicy::from(limits))
    }

    pub fn from_bytes_with_policy(
        bytes: &[u8],
        policy: ZipSecurityPolicy,
    ) -> Result<Self, OpcError> {
        if bytes.len() < 22 {
            return Err(OpcError::MalformedZip("archive smaller than EOCD"));
        }
        let min_search = bytes.len().saturating_sub(22 + 65_535);
        let mut eocd_pos = None;
        let mut pos = bytes.len() - 22;
        loop {
            if bytes[pos..pos + 4] == [0x50, 0x4b, 0x05, 0x06] {
                let comment_len = read_u16_le(bytes, pos + 20)? as usize;
                if pos.checked_add(22).and_then(|p| p.checked_add(comment_len)) == Some(bytes.len())
                {
                    eocd_pos = Some(pos);
                    break;
                }
                if eocd_pos.is_none() {
                    eocd_pos = Some(pos);
                }
            }
            if pos <= min_search {
                break;
            }
            pos -= 1;
        }
        let eocd = eocd_pos.ok_or(OpcError::MalformedZip("missing EOCD signature"))?;
        if policy.reject_zip64
            && eocd >= 20
            && bytes[eocd - 20..eocd - 16] == [0x50, 0x4b, 0x06, 0x07]
        {
            return Err(OpcError::MalformedZip("ZIP64 container is not permitted"));
        }

        let disk_num = read_u16_le(bytes, eocd + 4)?;
        let cd_disk = read_u16_le(bytes, eocd + 6)?;
        let disk_entries = read_u16_le(bytes, eocd + 8)?;
        let total_entries_u16 = read_u16_le(bytes, eocd + 10)?;
        let cd_size_u32 = read_u32_le(bytes, eocd + 12)?;
        let cd_offset_u32 = read_u32_le(bytes, eocd + 16)?;

        if disk_num != 0 || cd_disk != 0 || disk_entries != total_entries_u16 {
            return Err(OpcError::MalformedZip(
                "multi-disk or inconsistent EOCD counts",
            ));
        }
        if policy.reject_zip64
            && (total_entries_u16 == 0xFFFF
                || cd_size_u32 == 0xFFFF_FFFF
                || cd_offset_u32 == 0xFFFF_FFFF)
        {
            return Err(OpcError::MalformedZip("ZIP64 EOCD sentinel rejected"));
        }

        let entry_count = total_entries_u16 as usize;
        if entry_count > policy.max_entries {
            return Err(OpcError::LimitExceeded("archive entry count exceeds limit"));
        }

        let cd_size = cd_size_u32 as usize;
        let cd_offset = cd_offset_u32 as usize;
        let cd_end = cd_offset
            .checked_add(cd_size)
            .ok_or(OpcError::MalformedZip("central directory offset overflow"))?;
        if cd_end > eocd {
            return Err(OpcError::MalformedZip("central directory overlaps EOCD"));
        }

        let mut cursor = cd_offset;
        let mut total_actual_uncompressed: usize = 0;
        let mut order = Vec::with_capacity(entry_count);
        let mut parts = BTreeMap::new();
        // OPC part names compare ASCII-case-insensitively (ECMA-376 Part 2 §6.2.2.3), so
        // `ppt/Slide1.xml` and `ppt/slide1.xml` are the same part and must not both exist.
        let mut folded_names: BTreeSet<String> = BTreeSet::new();
        let mut local_spans: Vec<(usize, usize)> = Vec::with_capacity(entry_count);

        for _ in 0..entry_count {
            let hdr_end = cursor
                .checked_add(46)
                .ok_or(OpcError::MalformedZip("CD cursor overflow"))?;
            if hdr_end > cd_end || bytes[cursor..cursor + 4] != [0x50, 0x4b, 0x01, 0x02] {
                return Err(OpcError::MalformedZip(
                    "invalid central directory signature",
                ));
            }
            let cd_flags = read_u16_le(bytes, cursor + 8)?;
            let method = read_u16_le(bytes, cursor + 10)?;
            let crc = read_u32_le(bytes, cursor + 16)?;
            let comp_size_u32 = read_u32_le(bytes, cursor + 20)?;
            let uncomp_size_u32 = read_u32_le(bytes, cursor + 24)?;
            let name_len = read_u16_le(bytes, cursor + 28)? as usize;
            let extra_len = read_u16_le(bytes, cursor + 30)? as usize;
            let comment_len = read_u16_le(bytes, cursor + 32)? as usize;
            let local_offset_u32 = read_u32_le(bytes, cursor + 42)?;

            if policy.reject_encrypted && (cd_flags & 0x0041) != 0 {
                return Err(OpcError::MalformedZip("encrypted zip entry rejected"));
            }
            if policy.reject_zip64
                && (comp_size_u32 == 0xFFFF_FFFF
                    || uncomp_size_u32 == 0xFFFF_FFFF
                    || local_offset_u32 == 0xFFFF_FFFF)
            {
                return Err(OpcError::MalformedZip("ZIP64 entry size sentinel rejected"));
            }

            let comp_size = comp_size_u32 as usize;
            let uncomp_size = uncomp_size_u32 as usize;
            let local_offset = local_offset_u32 as usize;

            let name_start = hdr_end;
            let name_end = name_start
                .checked_add(name_len)
                .ok_or(OpcError::MalformedZip("CD filename length overflow"))?;
            let extra_end = name_end
                .checked_add(extra_len)
                .ok_or(OpcError::MalformedZip("CD extra length overflow"))?;
            let rec_end = extra_end
                .checked_add(comment_len)
                .ok_or(OpcError::MalformedZip("CD comment length overflow"))?;
            if rec_end > cd_end {
                return Err(OpcError::MalformedZip("central directory record truncated"));
            }

            if policy.reject_zip64 && has_zip64_extra_field(&bytes[name_end..extra_end]) {
                return Err(OpcError::MalformedZip("ZIP64 extra field rejected"));
            }

            let raw_name = std::str::from_utf8(&bytes[name_start..name_end])
                .map_err(|_| OpcError::MalformedZip("non-utf8 entry path"))?;
            let clean_name = validate_opc_entry_path(raw_name, policy.reject_path_traversal)?;
            cursor = rec_end;

            // Validate LFH for both directory and file entries to prevent overlapping tricks
            let lfh_hdr_end = local_offset
                .checked_add(30)
                .ok_or(OpcError::MalformedZip("LFH offset overflow"))?;
            if lfh_hdr_end > cd_offset
                || bytes[local_offset..local_offset + 4] != [0x50, 0x4b, 0x03, 0x04]
            {
                return Err(OpcError::MalformedZip("invalid local file header"));
            }
            let l_flags = read_u16_le(bytes, local_offset + 6)?;
            let l_method = read_u16_le(bytes, local_offset + 8)?;
            let l_crc = read_u32_le(bytes, local_offset + 14)?;
            let l_comp = read_u32_le(bytes, local_offset + 18)? as usize;
            let l_uncomp = read_u32_le(bytes, local_offset + 22)? as usize;
            let l_name_len = read_u16_le(bytes, local_offset + 26)? as usize;
            let l_extra_len = read_u16_le(bytes, local_offset + 28)? as usize;

            if policy.reject_encrypted && (l_flags & 0x0041) != 0 {
                return Err(OpcError::MalformedZip("encrypted LFH entry rejected"));
            }
            if l_method != method {
                return Err(OpcError::MalformedZip("LFH/CD compression method mismatch"));
            }
            if (l_flags & 0x0008) == 0
                && (l_crc != crc || l_comp != comp_size || l_uncomp != uncomp_size)
            {
                return Err(OpcError::MalformedZip("LFH/CD crc or size header mismatch"));
            }

            let l_name_end = lfh_hdr_end
                .checked_add(l_name_len)
                .ok_or(OpcError::MalformedZip("LFH filename length overflow"))?;
            let data_start = l_name_end
                .checked_add(l_extra_len)
                .ok_or(OpcError::MalformedZip("LFH extra length overflow"))?;
            let data_end = data_start
                .checked_add(comp_size)
                .ok_or(OpcError::MalformedZip("compressed payload overflow"))?;
            if data_end > cd_offset {
                return Err(OpcError::MalformedZip(
                    "compressed payload overlaps central directory",
                ));
            }

            if &bytes[lfh_hdr_end..l_name_end] != raw_name.as_bytes() {
                return Err(OpcError::MalformedZip("LFH/CD filename mismatch"));
            }
            if policy.reject_zip64 && has_zip64_extra_field(&bytes[l_name_end..data_start]) {
                return Err(OpcError::MalformedZip("ZIP64 LFH extra field rejected"));
            }

            local_spans.push((local_offset, data_end));

            if clean_name.ends_with('/') {
                if comp_size != 0 || uncomp_size != 0 {
                    return Err(OpcError::MalformedZip("directory entry has payload"));
                }
                continue;
            }
            if clean_name.is_empty() {
                return Err(OpcError::MalformedZip("empty normalized entry path"));
            }
            if policy.reject_duplicates && !folded_names.insert(clean_name.to_ascii_lowercase()) {
                return Err(OpcError::MalformedZip(
                    "duplicate zip entry path (ASCII case-insensitive)",
                ));
            }

            let comp_slice = &bytes[data_start..data_end];
            let remaining_total_budget = policy
                .max_total_uncompressed_bytes
                .checked_sub(total_actual_uncompressed)
                .ok_or(OpcError::LimitExceeded(
                    "total uncompressed size exceeds limit",
                ))?;
            let effective_entry_cap = policy.max_single_entry_bytes.min(remaining_total_budget);

            let actual_uncomp = match method {
                0 => {
                    if comp_size != uncomp_size {
                        return Err(OpcError::MalformedZip(
                            "stored entry comp_size != uncomp_size",
                        ));
                    }
                    if comp_size > policy.max_single_entry_bytes {
                        return Err(OpcError::LimitExceeded(
                            "stored single entry exceeds size limit",
                        ));
                    }
                    if comp_size > remaining_total_budget {
                        return Err(OpcError::LimitExceeded(
                            "stored entry exceeds total uncompressed budget",
                        ));
                    }
                    if crc32_checksum(comp_slice) != crc {
                        return Err(OpcError::MalformedZip("crc32 mismatch on stored entry"));
                    }
                    comp_size
                }
                8 => {
                    if uncomp_size > policy.max_single_entry_bytes {
                        return Err(OpcError::LimitExceeded("single entry exceeds size limit"));
                    }
                    let (verified_len, verified_crc) = deflate_pure::inflate_raw_verify_pure(
                        comp_slice,
                        effective_entry_cap,
                        policy.max_compression_ratio,
                    )?;
                    if verified_len != uncomp_size {
                        return Err(OpcError::MalformedZip(
                            "actual inflated length mismatches central directory uncomp_size",
                        ));
                    }
                    if verified_crc != crc {
                        return Err(OpcError::MalformedZip("crc32 mismatch on entry"));
                    }
                    verified_len
                }
                other => return Err(OpcError::UnsupportedCompression(other)),
            };

            total_actual_uncompressed = total_actual_uncompressed
                .checked_add(actual_uncomp)
                .ok_or(OpcError::LimitExceeded("uncompressed size overflow"))?;
            if total_actual_uncompressed > policy.max_total_uncompressed_bytes {
                return Err(OpcError::LimitExceeded(
                    "total uncompressed size exceeds limit",
                ));
            }

            if !parts.contains_key(&clean_name) {
                order.push(clean_name.clone());
            }
            parts.insert(
                clean_name.clone(),
                StoredPart {
                    name: clean_name,
                    backing: PartBacking::ArchiveSlice {
                        data_start,
                        data_end,
                        uncomp_len: actual_uncomp,
                    },
                    method,
                    crc32: crc,
                    dirty: false,
                },
            );
        }

        if cursor != cd_end {
            return Err(OpcError::MalformedZip(
                "central directory trailing bytes mismatch",
            ));
        }

        if policy.reject_overlapping_entries && local_spans.len() > 1 {
            local_spans.sort_unstable_by_key(|s| s.0);
            for pair in local_spans.windows(2) {
                if pair[0].1 > pair[1].0 {
                    return Err(OpcError::MalformedZip("overlapping local file entries"));
                }
            }
        }

        let archive_arc: Arc<[u8]> = Arc::from(bytes.to_vec().into_boxed_slice());
        let mut pkg = Self {
            archive_raw: Some(archive_arc),
            order,
            parts,
            decoded_cache: Mutex::new(DecodedLruCache::default()),
            quarantined: Vec::new(),
        };
        pkg.apply_external_relationship_policy(policy.external_relationships)?;
        Ok(pkg)
    }

    /// Applies `policy` to every `.rels` part. [`OpcPackage::from_bytes_with_policy`] calls this
    /// at open; hosts may call it again on packages assembled in memory. Quarantined targets are
    /// rewritten to [`QUARANTINED_TARGET`] and appended to
    /// [`OpcPackage::quarantined_external_relationships`].
    pub fn apply_external_relationship_policy(
        &mut self,
        policy: ExternalRelationshipPolicy,
    ) -> Result<(), OpcError> {
        if policy == ExternalRelationshipPolicy::Allow {
            return Ok(());
        }
        let rels_names: Vec<String> = self
            .order
            .iter()
            .filter(|n| {
                let b = n.as_bytes();
                b.len() >= 5 && b[b.len() - 5..].eq_ignore_ascii_case(b".rels")
            })
            .cloned()
            .collect();
        for name in rels_names {
            let outcome = {
                let xml = self.get_part_str(&name)?;
                external_rels::apply_policy_to_rels(&name, &xml, policy)?
            };
            if let Some(rewritten) = outcome.rewritten {
                self.set_part(&name, rewritten.into_bytes());
            }
            self.quarantined.extend(outcome.quarantined);
        }
        Ok(())
    }

    /// External relationships neutralized by [`ExternalRelationshipPolicy::Quarantine`].
    #[must_use]
    pub fn quarantined_external_relationships(&self) -> &[QuarantinedRelationship] {
        &self.quarantined
    }

    pub fn part_names(&self) -> &[String] {
        &self.order
    }

    pub fn get_part(&self, path: &str) -> Option<Cow<'_, [u8]>> {
        let key = path.trim_start_matches('/');
        let part = self.parts.get(key)?;
        match part.backing {
            PartBacking::Owned(ref vec) => Some(Cow::Borrowed(vec.as_slice())),
            PartBacking::ArchiveSlice {
                data_start,
                data_end,
                uncomp_len,
            } => {
                let archive = self.archive_raw.as_deref()?;
                let raw_slice = archive.get(data_start..data_end)?;
                if part.method == 0 {
                    return Some(Cow::Borrowed(raw_slice));
                }
                if let Ok(mut cache) = self.decoded_cache.lock() {
                    if let Some(hit) = cache.get(key) {
                        return Some(Cow::Owned(hit.to_vec()));
                    }
                }
                let inflated = inflate_raw_entry(raw_slice, uncomp_len).ok()?;
                if let Ok(mut cache) = self.decoded_cache.lock() {
                    let arc: Arc<[u8]> = Arc::from(inflated.clone().into_boxed_slice());
                    cache.insert(key.to_string(), arc);
                }
                Some(Cow::Owned(inflated))
            }
        }
    }

    pub fn get_part_str(&self, path: &str) -> Result<Cow<'_, str>, OpcError> {
        let bytes = self
            .get_part(path)
            .ok_or_else(|| OpcError::PartNotFound(path.to_string()))?;
        match bytes {
            Cow::Borrowed(slice) => std::str::from_utf8(slice)
                .map(Cow::Borrowed)
                .map_err(|_| OpcError::MalformedZip("part is not valid utf-8")),
            Cow::Owned(vec) => String::from_utf8(vec)
                .map(Cow::Owned)
                .map_err(|_| OpcError::MalformedZip("part is not valid utf-8")),
        }
    }

    pub fn is_dirty(&self, path: &str) -> bool {
        let key = path.trim_start_matches('/');
        self.parts.get(key).is_some_and(|p| p.dirty)
    }

    pub fn remove_part(&mut self, path: &str) {
        let key = path.trim_start_matches('/');
        self.parts.remove(key);
        self.order.retain(|n| n != key);
        if let Ok(mut cache) = self.decoded_cache.lock() {
            cache.remove(key);
        }
    }

    /// Inserts or replaces an uncompressed Stored (`method = 0`) entry.
    /// When `path == "mimetype"`, places it at index 0 per OASIS ODF 1.2 §3.3.
    pub fn set_part_stored(&mut self, path: &str, data: Vec<u8>) {
        self.set_part_with_method(path, data, 0);
    }

    pub fn set_part(&mut self, path: &str, data: Vec<u8>) {
        let key = path.trim_start_matches('/');
        let method = if key == "mimetype" { 0 } else { 8 };
        self.set_part_with_method(path, data, method);
    }

    fn set_part_with_method(&mut self, path: &str, data: Vec<u8>, method: u16) {
        let key = path.trim_start_matches('/').to_string();
        let crc = crc32_checksum(&data);
        if let Ok(mut cache) = self.decoded_cache.lock() {
            cache.remove(&key);
        }
        if let Some(existing) = self.parts.get_mut(&key) {
            if existing.method == method && existing.crc32 == crc {
                if let PartBacking::Owned(ref cur) = existing.backing {
                    if *cur == data {
                        return;
                    }
                }
            }
            existing.backing = PartBacking::Owned(data);
            existing.method = method;
            existing.crc32 = crc;
            existing.dirty = true;
        } else {
            if key == "mimetype" {
                self.order.insert(0, key.clone());
            } else {
                self.order.push(key.clone());
            }
            self.parts.insert(
                key.clone(),
                StoredPart {
                    name: key,
                    backing: PartBacking::Owned(data),
                    method,
                    crc32: crc,
                    dirty: true,
                },
            );
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, OpcError> {
        self.to_bytes_with_overrides(&BTreeMap::new())
    }

    pub fn to_bytes_with_overrides(
        &self,
        overrides: &BTreeMap<String, Vec<u8>>,
    ) -> Result<Vec<u8>, OpcError> {
        let mut out = Vec::new();
        let mut cd = Vec::new();
        let mut written_count: usize = 0;

        for name in &self.order {
            let part = match self.parts.get(name) {
                Some(p) => p,
                None => continue,
            };
            if written_count >= (u16::MAX as usize) {
                return Err(OpcError::LimitExceeded(
                    "ZIP32 entry count exceeds 65534 limit",
                ));
            }
            let local_offset = u32::try_from(out.len())
                .map_err(|_| OpcError::LimitExceeded("ZIP32 local header offset exceeds 4 GiB"))?;

            let name_bytes = part.name.as_bytes();
            let name_len_u16 = u16::try_from(name_bytes.len())
                .map_err(|_| OpcError::LimitExceeded("entry path length exceeds u16::MAX"))?;

            let (method, payload_cow, crc, uncomp_len): (u16, Cow<'_, [u8]>, u32, usize) =
                if let Some(ov_bytes) = overrides.get(name) {
                    let m = if name == "mimetype" { 0 } else { 8 };
                    let pay = if m == 0 {
                        Cow::Borrowed(ov_bytes.as_slice())
                    } else {
                        Cow::Owned(deflate_raw_entry(ov_bytes)?)
                    };
                    (m, pay, crc32_checksum(ov_bytes), ov_bytes.len())
                } else {
                    match part.backing {
                        PartBacking::ArchiveSlice {
                            data_start,
                            data_end,
                            uncomp_len,
                        } if !part.dirty => {
                            let archive = self
                                .archive_raw
                                .as_deref()
                                .ok_or(OpcError::MalformedZip("missing backing archive slice"))?;
                            let slice = archive
                                .get(data_start..data_end)
                                .ok_or(OpcError::MalformedZip("archive slice out of bounds"))?;
                            (part.method, Cow::Borrowed(slice), part.crc32, uncomp_len)
                        }
                        PartBacking::ArchiveSlice {
                            data_start,
                            data_end,
                            uncomp_len,
                        } => {
                            let archive = self
                                .archive_raw
                                .as_deref()
                                .ok_or(OpcError::MalformedZip("missing backing archive slice"))?;
                            let slice = archive
                                .get(data_start..data_end)
                                .ok_or(OpcError::MalformedZip("archive slice out of bounds"))?;
                            if part.method == 0 {
                                (0, Cow::Borrowed(slice), part.crc32, uncomp_len)
                            } else {
                                let raw_dec = inflate_raw_entry(slice, uncomp_len)?;
                                let re_comp = deflate_raw_entry(&raw_dec)?;
                                (8, Cow::Owned(re_comp), part.crc32, raw_dec.len())
                            }
                        }
                        PartBacking::Owned(ref uncomp) => {
                            if part.method == 0 {
                                (
                                    0,
                                    Cow::Borrowed(uncomp.as_slice()),
                                    part.crc32,
                                    uncomp.len(),
                                )
                            } else {
                                let comp = deflate_raw_entry(uncomp)?;
                                (8, Cow::Owned(comp), part.crc32, uncomp.len())
                            }
                        }
                    }
                };

            let comp_len_u32 = u32::try_from(payload_cow.len())
                .map_err(|_| OpcError::LimitExceeded("compressed entry exceeds 4 GiB"))?;
            let uncomp_len_u32 = u32::try_from(uncomp_len)
                .map_err(|_| OpcError::LimitExceeded("uncompressed entry exceeds 4 GiB"))?;

            out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&method.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&crc.to_le_bytes());
            out.extend_from_slice(&comp_len_u32.to_le_bytes());
            out.extend_from_slice(&uncomp_len_u32.to_le_bytes());
            out.extend_from_slice(&name_len_u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name_bytes);
            out.extend_from_slice(&payload_cow);

            cd.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&method.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&crc.to_le_bytes());
            cd.extend_from_slice(&comp_len_u32.to_le_bytes());
            cd.extend_from_slice(&uncomp_len_u32.to_le_bytes());
            cd.extend_from_slice(&name_len_u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&local_offset.to_le_bytes());
            cd.extend_from_slice(name_bytes);

            written_count += 1;
        }

        let written_u16 = u16::try_from(written_count)
            .map_err(|_| OpcError::LimitExceeded("ZIP32 entry count exceeds u16::MAX"))?;
        let cd_offset = u32::try_from(out.len())
            .map_err(|_| OpcError::LimitExceeded("ZIP32 central directory offset exceeds 4 GiB"))?;
        let cd_size = u32::try_from(cd.len())
            .map_err(|_| OpcError::LimitExceeded("ZIP32 central directory size exceeds 4 GiB"))?;
        out.extend_from_slice(&cd);

        out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&written_u16.to_le_bytes());
        out.extend_from_slice(&written_u16.to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&cd_offset.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());

        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const _: fn() = || {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<OpcPackage>();
    };

    #[test]
    fn pure_rust_deflate_and_crc32_roundtrip() {
        let mut payload = Vec::new();
        for i in 0..512 {
            payload.extend_from_slice(
                format!(
                    "<p:sp id=\"{}\"><a:t>Pure-Rust DEFLATE {}</a:t></p:sp>",
                    i,
                    i % 7
                )
                .as_bytes(),
            );
        }
        assert_eq!(deflate_pure::crc32_pure(&payload), crc32_checksum(&payload));

        let z_bytes = zlib_compress(&payload).expect("zlib compress");
        let dec = zlib_decompress(&z_bytes, payload.len() + 64).expect("zlib decompress");
        assert_eq!(dec, payload);
    }

    #[test]
    fn zip_security_policy_blocks_forged_zero_uncomp_stored_bypass_and_traversal() {
        // 1. Forged CD uncomp_size = 0 bomb
        let big = vec![b'A'; 128 * 1024];
        let mut pkg = OpcPackage::new_empty();
        pkg.set_part("ppt/slides/slide1.xml", big);
        let mut zip_bytes = pkg.to_bytes().expect("serialize");
        // Tamper LFH uncomp_size (offset 22) and CD uncomp_size to 0
        let lfh_uncomp = 22usize;
        zip_bytes[lfh_uncomp..lfh_uncomp + 4].copy_from_slice(&0u32.to_le_bytes());
        // Find CD signature
        if let Some(cd_pos) = zip_bytes
            .windows(4)
            .position(|w| w == [0x50, 0x4b, 0x01, 0x02])
        {
            zip_bytes[cd_pos + 24..cd_pos + 28].copy_from_slice(&0u32.to_le_bytes());
        }
        let tight_limits = ArchiveLimits {
            max_entries: 100,
            max_single_entry_bytes: 32 * 1024,
            max_total_uncompressed_bytes: 64 * 1024,
        };
        assert!(matches!(
            OpcPackage::from_bytes(&zip_bytes, tight_limits),
            Err(OpcError::LimitExceeded(_))
        ));

        // 2. Stored (method == 0) exceeding single/total budget
        let mut stored_pkg = OpcPackage::new_empty();
        stored_pkg.set_part_stored("mimetype", vec![b'X'; 40_000]);
        let stored_zip = stored_pkg.to_bytes().expect("stored zip");
        assert!(matches!(
            OpcPackage::from_bytes(&stored_zip, tight_limits),
            Err(OpcError::LimitExceeded(_))
        ));

        // 3. Path traversal rejection
        assert!(validate_opc_entry_path("../evil.xml", true).is_err());
        assert!(validate_opc_entry_path("ppt\\slides\\slide1.xml", true).is_err());
        assert!(validate_opc_entry_path("C:/Windows/win.ini", true).is_err());
        assert!(validate_opc_entry_path("/etc/passwd", true).is_err());
        assert!(validate_opc_entry_path("ppt/slides/\0slide1.xml", true).is_err());
    }
}
