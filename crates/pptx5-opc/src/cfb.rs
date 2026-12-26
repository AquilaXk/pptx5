#![forbid(unsafe_code)]
//! Fail-Closed MS-CFB v3 (OLE2 Compound File Binary Format) reader and writer (`pptx5-opc`).
//!
//! Enforces strict size, directory entry, and stream budgets, and uses container-wide visited
//! sector sets for both regular FAT chains and MiniFAT chains to reject cyclic chains and
//! cross-stream sector sharing.

use crate::OpcError;
use std::cmp::Ordering;
use std::collections::BTreeMap;

const CFB_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const SECTOR_SIZE_V3: usize = 512;
const MINI_SECTOR_SIZE: usize = 64;
const MINI_STREAM_CUTOFF: usize = 4096;
const DIR_ENTRY_SIZE: usize = 128;

const MAXREGSECT: u32 = 0xFFFF_FFFA;
const DIFSECT: u32 = 0xFFFF_FFFC;
const FATSECT: u32 = 0xFFFF_FFFD;
const ENDOFCHAIN: u32 = 0xFFFF_FFFE;
const FREESECT: u32 = 0xFFFF_FFFF;

/// Resource limits enforced while opening an OLE2 / MS-CFB container.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CfbLimits {
    pub max_file_bytes: usize,
    pub max_directory_entries: usize,
    pub max_streams: usize,
    pub max_stream_bytes: usize,
    pub max_total_stream_bytes: usize,
}

impl Default for CfbLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: 64 * 1024 * 1024,
            max_directory_entries: 4_096,
            max_streams: 1_024,
            max_stream_bytes: 32 * 1024 * 1024,
            max_total_stream_bytes: 64 * 1024 * 1024,
        }
    }
}

/// Parsed OLE2 / MS-CFB container holding extracted named streams.
#[derive(Debug, Clone)]
pub struct CfbContainer {
    streams: BTreeMap<String, Vec<u8>>,
    folded_index: BTreeMap<String, String>,
}

#[inline]
fn rd_u16(buf: &[u8], off: usize) -> Result<u16, OpcError> {
    let end = off
        .checked_add(2)
        .ok_or(OpcError::MalformedZip("cfb u16 offset overflow"))?;
    let s = buf
        .get(off..end)
        .ok_or(OpcError::MalformedZip("cfb unexpected eof reading u16"))?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

#[inline]
fn rd_u32(buf: &[u8], off: usize) -> Result<u32, OpcError> {
    let end = off
        .checked_add(4)
        .ok_or(OpcError::MalformedZip("cfb u32 offset overflow"))?;
    let s = buf
        .get(off..end)
        .ok_or(OpcError::MalformedZip("cfb unexpected eof reading u32"))?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

#[inline]
fn rd_u64(buf: &[u8], off: usize) -> Result<u64, OpcError> {
    let end = off
        .checked_add(8)
        .ok_or(OpcError::MalformedZip("cfb u64 offset overflow"))?;
    let s = buf
        .get(off..end)
        .ok_or(OpcError::MalformedZip("cfb unexpected eof reading u64"))?;
    Ok(u64::from_le_bytes([
        s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
    ]))
}

fn sector_slice(buf: &[u8], sec_id: u32, sec_sz: usize) -> Result<&[u8], OpcError> {
    let idx = (sec_id as usize)
        .checked_add(1)
        .ok_or(OpcError::MalformedZip("cfb sector index overflow"))?;
    let start = idx
        .checked_mul(sec_sz)
        .ok_or(OpcError::MalformedZip("cfb sector byte offset overflow"))?;
    let end = start
        .checked_add(sec_sz)
        .ok_or(OpcError::MalformedZip("cfb sector end overflow"))?;
    buf.get(start..end)
        .ok_or(OpcError::MalformedZip("cfb sector out of bounds"))
}

fn read_regular_chain(
    buf: &[u8],
    sec_sz: usize,
    fat: &[u32],
    visited: &mut [bool],
    start: u32,
    expected_len: Option<usize>,
    max_bytes: usize,
) -> Result<Vec<u8>, OpcError> {
    if start == ENDOFCHAIN || start == FREESECT {
        if let Some(exp) = expected_len {
            if exp > 0 {
                return Err(OpcError::MalformedZip(
                    "cfb empty chain for non-empty stream",
                ));
            }
        }
        return Ok(Vec::new());
    }
    if let Some(exp) = expected_len {
        if exp > max_bytes {
            return Err(OpcError::LimitExceeded("cfb stream size exceeds limit"));
        }
    }
    let cap = expected_len.unwrap_or(sec_sz).min(max_bytes);
    let mut out = Vec::with_capacity(cap);
    let mut cur = start;
    while cur != ENDOFCHAIN {
        if cur > MAXREGSECT {
            return Err(OpcError::MalformedZip(
                "cfb invalid special sector id inside chain",
            ));
        }
        let idx = cur as usize;
        if idx >= visited.len() || idx >= fat.len() {
            return Err(OpcError::MalformedZip("cfb sector id out of FAT bounds"));
        }
        if visited[idx] {
            return Err(OpcError::MalformedZip(
                "cfb cyclic or cross-stream shared FAT sector rejected",
            ));
        }
        visited[idx] = true;
        let slice = sector_slice(buf, cur, sec_sz)?;
        let to_copy = match expected_len {
            Some(exp) => exp.saturating_sub(out.len()).min(sec_sz),
            None => sec_sz,
        };
        if out.len().saturating_add(to_copy) > max_bytes {
            return Err(OpcError::LimitExceeded("cfb chain exceeds byte limit"));
        }
        out.extend_from_slice(&slice[..to_copy]);
        cur = fat[idx];
        if let Some(exp) = expected_len {
            if out.len() >= exp {
                // Still walk remaining chain entries if any? Spec expects ENDOFCHAIN right after.
                if cur != ENDOFCHAIN {
                    return Err(OpcError::MalformedZip(
                        "cfb chain longer than declared stream size",
                    ));
                }
                break;
            }
        }
    }
    if let Some(exp) = expected_len {
        if out.len() < exp {
            return Err(OpcError::MalformedZip(
                "cfb chain truncated before declared stream size",
            ));
        }
    }
    Ok(out)
}

fn read_mini_chain(
    mini_container: &[u8],
    mini_sec_sz: usize,
    mini_fat: &[u32],
    visited_mini: &mut [bool],
    start: u32,
    expected_len: usize,
    max_bytes: usize,
) -> Result<Vec<u8>, OpcError> {
    if expected_len == 0 {
        return Ok(Vec::new());
    }
    if expected_len > max_bytes {
        return Err(OpcError::LimitExceeded(
            "cfb mini stream exceeds byte limit",
        ));
    }
    let mut out = Vec::with_capacity(expected_len);
    let mut cur = start;
    while cur != ENDOFCHAIN {
        if cur > MAXREGSECT {
            return Err(OpcError::MalformedZip(
                "cfb invalid mini sector id inside chain",
            ));
        }
        let idx = cur as usize;
        if idx >= visited_mini.len() || idx >= mini_fat.len() {
            return Err(OpcError::MalformedZip("cfb mini sector out of bounds"));
        }
        if visited_mini[idx] {
            return Err(OpcError::MalformedZip(
                "cfb cyclic or cross-stream shared MiniFAT sector rejected",
            ));
        }
        visited_mini[idx] = true;
        let off = idx
            .checked_mul(mini_sec_sz)
            .ok_or(OpcError::MalformedZip("cfb mini sector offset overflow"))?;
        let end = off
            .checked_add(mini_sec_sz)
            .ok_or(OpcError::MalformedZip("cfb mini sector end overflow"))?;
        let slice = mini_container
            .get(off..end)
            .ok_or(OpcError::MalformedZip("cfb mini sector out of container"))?;
        let to_copy = expected_len.saturating_sub(out.len()).min(mini_sec_sz);
        out.extend_from_slice(&slice[..to_copy]);
        cur = mini_fat[idx];
        if out.len() >= expected_len {
            if cur != ENDOFCHAIN {
                return Err(OpcError::MalformedZip(
                    "cfb mini chain longer than declared stream size",
                ));
            }
            break;
        }
    }
    if out.len() < expected_len {
        return Err(OpcError::MalformedZip(
            "cfb mini chain truncated before declared stream size",
        ));
    }
    Ok(out)
}

fn decode_dir_entry_name(entry: &[u8]) -> Result<String, OpcError> {
    let name_bytes_len = rd_u16(entry, 64)? as usize;
    if !(2..=64).contains(&name_bytes_len) || (name_bytes_len & 1) != 0 {
        return Err(OpcError::MalformedZip("cfb invalid directory name length"));
    }
    let units_count = (name_bytes_len / 2).saturating_sub(1);
    let mut units = Vec::with_capacity(units_count);
    for i in 0..units_count {
        units.push(rd_u16(entry, i * 2)?);
    }
    Ok(String::from_utf16_lossy(&units))
}

impl CfbContainer {
    /// Parses a binary OLE2 / MS-CFB container enforcing `limits` and rejecting cyclic or
    /// cross-stream shared sectors.
    pub fn from_bytes(bytes: &[u8], limits: CfbLimits) -> Result<Self, OpcError> {
        if bytes.len() > limits.max_file_bytes {
            return Err(OpcError::LimitExceeded("cfb container exceeds size limit"));
        }
        if bytes.len() < SECTOR_SIZE_V3 || bytes[0..8] != CFB_MAGIC {
            return Err(OpcError::MalformedZip("missing OLE2/CFB header signature"));
        }
        let major_ver = rd_u16(bytes, 26)?;
        if major_ver != 3 && major_ver != 4 {
            return Err(OpcError::MalformedZip("unsupported CFB major version"));
        }
        let byte_order = rd_u16(bytes, 28)?;
        if byte_order != 0xFFFE {
            return Err(OpcError::MalformedZip("invalid CFB byte order mark"));
        }
        let sector_shift = rd_u16(bytes, 30)? as usize;
        let mini_shift = rd_u16(bytes, 32)? as usize;
        if (major_ver == 3 && sector_shift != 9)
            || (major_ver == 4 && sector_shift != 12)
            || mini_shift != 6
        {
            return Err(OpcError::MalformedZip("invalid CFB sector shift"));
        }
        let sec_sz = 1usize << sector_shift;
        let mini_sec_sz = 1usize << mini_shift;
        if bytes.len() < sec_sz * 2 {
            return Err(OpcError::MalformedZip("cfb truncated header or sectors"));
        }

        let num_fat_sectors = rd_u32(bytes, 44)? as usize;
        let first_dir_sector = rd_u32(bytes, 48)?;
        let mini_cutoff = rd_u32(bytes, 56)? as usize;
        let first_mini_fat_sector = rd_u32(bytes, 60)?;
        let num_mini_fat_sectors = rd_u32(bytes, 64)? as usize;
        let first_difat_sector = rd_u32(bytes, 68)?;
        let num_difat_sectors = rd_u32(bytes, 72)? as usize;

        let max_sectors = (bytes.len() / sec_sz).saturating_sub(1);
        if num_fat_sectors == 0 || num_fat_sectors > max_sectors {
            return Err(OpcError::MalformedZip("cfb invalid FAT sector count"));
        }

        // Container-wide visited set across DIFAT, FAT, Directory, MiniFAT, and every stream.
        let mut visited = vec![false; max_sectors];

        // Collect FAT sector IDs from header DIFAT (109 entries) + optional DIFAT chain.
        let mut fat_sector_ids = Vec::with_capacity(num_fat_sectors);
        for i in 0..109 {
            let sid = rd_u32(bytes, 76 + i * 4)?;
            if sid == FREESECT {
                continue;
            }
            if sid > MAXREGSECT {
                return Err(OpcError::MalformedZip("cfb invalid header DIFAT entry"));
            }
            fat_sector_ids.push(sid);
        }

        let mut difat_cur = first_difat_sector;
        let mut difat_seen = 0usize;
        while difat_cur != ENDOFCHAIN && difat_cur != FREESECT && difat_seen < num_difat_sectors {
            let idx = difat_cur as usize;
            if idx >= visited.len() || visited[idx] {
                return Err(OpcError::MalformedZip("cfb invalid or cyclic DIFAT sector"));
            }
            visited[idx] = true;
            difat_seen += 1;
            let sec = sector_slice(bytes, difat_cur, sec_sz)?;
            let entries_in_sec = (sec_sz / 4).saturating_sub(1);
            for i in 0..entries_in_sec {
                let sid = rd_u32(sec, i * 4)?;
                if sid != FREESECT {
                    if sid > MAXREGSECT {
                        return Err(OpcError::MalformedZip("cfb invalid chained DIFAT entry"));
                    }
                    fat_sector_ids.push(sid);
                }
            }
            difat_cur = rd_u32(sec, entries_in_sec * 4)?;
        }

        if fat_sector_ids.len() < num_fat_sectors {
            return Err(OpcError::MalformedZip("cfb missing FAT sector entries"));
        }
        fat_sector_ids.truncate(num_fat_sectors);

        let entries_per_fat = sec_sz / 4;
        let mut fat = Vec::with_capacity(num_fat_sectors * entries_per_fat);
        for &fsid in &fat_sector_ids {
            let idx = fsid as usize;
            if idx >= visited.len() || visited[idx] {
                return Err(OpcError::MalformedZip(
                    "cfb duplicate or out-of-range FAT sector",
                ));
            }
            visited[idx] = true;
            let sec = sector_slice(bytes, fsid, sec_sz)?;
            for i in 0..entries_per_fat {
                fat.push(rd_u32(sec, i * 4)?);
            }
        }

        // Read directory chain.
        let max_dir_bytes = limits
            .max_directory_entries
            .saturating_mul(DIR_ENTRY_SIZE)
            .max(sec_sz);
        let dir_bytes = read_regular_chain(
            bytes,
            sec_sz,
            &fat,
            &mut visited,
            first_dir_sector,
            None,
            max_dir_bytes,
        )?;
        let dir_count = dir_bytes.len() / DIR_ENTRY_SIZE;
        if dir_count == 0 {
            return Err(OpcError::MalformedZip("cfb missing root directory entry"));
        }
        if dir_count > limits.max_directory_entries {
            return Err(OpcError::LimitExceeded(
                "cfb directory entry count exceeds limit",
            ));
        }

        // Root entry (slot 0) owns the mini-stream container if present.
        let root_entry = &dir_bytes[0..DIR_ENTRY_SIZE];
        if root_entry[66] != 5 {
            return Err(OpcError::MalformedZip("cfb slot 0 is not Root Entry"));
        }
        let root_start = rd_u32(root_entry, 116)?;
        let root_size = if major_ver == 3 {
            rd_u32(root_entry, 120)? as usize
        } else {
            usize::try_from(rd_u64(root_entry, 120)?)
                .map_err(|_| OpcError::LimitExceeded("cfb root stream size overflow"))?
        };

        let mini_fat: Vec<u32> = if first_mini_fat_sector != ENDOFCHAIN
            && first_mini_fat_sector != FREESECT
            && num_mini_fat_sectors > 0
        {
            let max_mf = num_mini_fat_sectors
                .checked_mul(sec_sz)
                .ok_or(OpcError::LimitExceeded("cfb MiniFAT size overflow"))?;
            let mf_bytes = read_regular_chain(
                bytes,
                sec_sz,
                &fat,
                &mut visited,
                first_mini_fat_sector,
                None,
                max_mf,
            )?;
            mf_bytes
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        } else {
            Vec::new()
        };

        let mini_container = if root_size > 0 && root_start != ENDOFCHAIN && root_start != FREESECT
        {
            read_regular_chain(
                bytes,
                sec_sz,
                &fat,
                &mut visited,
                root_start,
                Some(root_size),
                limits.max_total_stream_bytes,
            )?
        } else {
            Vec::new()
        };
        let mut visited_mini = vec![false; mini_fat.len()];

        let mut streams = BTreeMap::new();
        let mut folded_index = BTreeMap::new();
        let mut total_stream_bytes = 0usize;

        for idx in 1..dir_count {
            let entry = &dir_bytes[idx * DIR_ENTRY_SIZE..(idx + 1) * DIR_ENTRY_SIZE];
            let obj_type = entry[66];
            if obj_type == 0 {
                continue;
            }
            if obj_type != 2 {
                // Storage or unallocated entry — skip non-stream objects.
                continue;
            }
            if streams.len() >= limits.max_streams {
                return Err(OpcError::LimitExceeded("cfb stream count exceeds limit"));
            }
            let name = decode_dir_entry_name(entry)?;
            let start = rd_u32(entry, 116)?;
            let size = if major_ver == 3 {
                rd_u32(entry, 120)? as usize
            } else {
                usize::try_from(rd_u64(entry, 120)?)
                    .map_err(|_| OpcError::LimitExceeded("cfb stream size overflow"))?
            };
            if size > limits.max_stream_bytes {
                return Err(OpcError::LimitExceeded("cfb stream size exceeds limit"));
            }
            total_stream_bytes = total_stream_bytes
                .checked_add(size)
                .ok_or(OpcError::LimitExceeded("cfb total stream size overflow"))?;
            if total_stream_bytes > limits.max_total_stream_bytes {
                return Err(OpcError::LimitExceeded(
                    "cfb total stream bytes exceeds limit",
                ));
            }
            let data = if size == 0 {
                Vec::new()
            } else if size < mini_cutoff {
                read_mini_chain(
                    &mini_container,
                    mini_sec_sz,
                    &mini_fat,
                    &mut visited_mini,
                    start,
                    size,
                    limits.max_stream_bytes,
                )?
            } else {
                read_regular_chain(
                    bytes,
                    sec_sz,
                    &fat,
                    &mut visited,
                    start,
                    Some(size),
                    limits.max_stream_bytes,
                )?
            };
            let folded = name.to_ascii_lowercase();
            folded_index.entry(folded).or_insert_with(|| name.clone());
            streams.insert(name, data);
        }

        Ok(Self {
            streams,
            folded_index,
        })
    }

    /// Looks up a stream by name (ASCII case-insensitive per MS-CFB §2.6.1).
    pub fn get_stream(&self, name: &str) -> Option<&[u8]> {
        if let Some(v) = self.streams.get(name) {
            return Some(v.as_slice());
        }
        let key = self.folded_index.get(&name.to_ascii_lowercase())?;
        self.streams.get(key).map(Vec::as_slice)
    }

    /// Returns the names of all streams stored in the container.
    pub fn stream_names(&self) -> Vec<&str> {
        self.streams.keys().map(String::as_str).collect()
    }

    /// Writes a standards-compliant MS-CFB v3 container containing the provided root-level streams.
    pub fn write_streams(streams: &[(&str, &[u8])]) -> Result<Vec<u8>, OpcError> {
        if streams.len() > 4_000 {
            return Err(OpcError::LimitExceeded("too many CFB streams to write"));
        }

        // Sort streams per MS-CFB §2.6.4 (UTF-16 code unit length first, then uppercase lexical).
        let mut sorted: Vec<(&str, &[u8])> = streams.to_vec();
        sorted.sort_by(|a, b| cmp_cfb_names(a.0, b.0));

        // Separate mini-streams (< 4096 bytes) and regular streams (>= 4096 bytes).
        let mut mini_data: Vec<u8> = Vec::new();
        let mut mini_fat: Vec<u32> = Vec::new();
        let mut allocs: Vec<StreamAlloc> = Vec::with_capacity(sorted.len());

        // First allocate mini-stream sectors for small non-empty streams.
        let mut regular_streams: Vec<(usize, &[u8])> = Vec::new();
        for (i, &(name, data)) in sorted.iter().enumerate() {
            if data.is_empty() {
                allocs.push(StreamAlloc {
                    name: name.to_string(),
                    size: 0,
                    start_sector: ENDOFCHAIN,
                });
            } else if data.len() < MINI_STREAM_CUTOFF {
                let first_mini = mini_fat.len() as u32;
                let n_mini = data.len().div_ceil(MINI_SECTOR_SIZE);
                for k in 0..n_mini {
                    let cur = first_mini + k as u32;
                    let next = if k + 1 < n_mini { cur + 1 } else { ENDOFCHAIN };
                    mini_fat.push(next);
                }
                mini_data.extend_from_slice(data);
                let rem = data.len() % MINI_SECTOR_SIZE;
                if rem != 0 {
                    mini_data.resize(mini_data.len() + (MINI_SECTOR_SIZE - rem), 0);
                }
                allocs.push(StreamAlloc {
                    name: name.to_string(),
                    size: data.len(),
                    start_sector: first_mini,
                });
            } else {
                allocs.push(StreamAlloc {
                    name: name.to_string(),
                    size: data.len(),
                    start_sector: ENDOFCHAIN,
                });
                regular_streams.push((i, data));
            }
        }

        // Build sector-by-sector layout:
        // [0..dir_sectors): Directory
        // [..): MiniFAT (if non-empty)
        // [..): Mini-stream container (if non-empty)
        // [..): Regular streams
        // [..): FAT sectors (+ optional DIFAT sectors)
        let mut sectors: Vec<[u8; SECTOR_SIZE_V3]> = Vec::new();
        let mut fat: Vec<u32> = Vec::new();

        let alloc_chain =
            |sectors: &mut Vec<[u8; SECTOR_SIZE_V3]>, fat: &mut Vec<u32>, raw: &[u8]| -> u32 {
                if raw.is_empty() {
                    return ENDOFCHAIN;
                }
                let first = sectors.len() as u32;
                let count = raw.len().div_ceil(SECTOR_SIZE_V3);
                for k in 0..count {
                    let mut sec = [0u8; SECTOR_SIZE_V3];
                    let start = k * SECTOR_SIZE_V3;
                    let end = (start + SECTOR_SIZE_V3).min(raw.len());
                    sec[..end - start].copy_from_slice(&raw[start..end]);
                    sectors.push(sec);
                    let next = if k + 1 < count {
                        first + (k as u32) + 1
                    } else {
                        ENDOFCHAIN
                    };
                    fat.push(next);
                }
                first
            };

        // Reserve directory sectors up front (populated after regular streams get their start IDs).
        let total_dir_entries = 1 + allocs.len();
        let dir_sectors = (total_dir_entries * DIR_ENTRY_SIZE).div_ceil(SECTOR_SIZE_V3);
        let first_dir_sector = 0u32;
        for k in 0..dir_sectors {
            sectors.push([0u8; SECTOR_SIZE_V3]);
            let next = if k + 1 < dir_sectors {
                (k + 1) as u32
            } else {
                ENDOFCHAIN
            };
            fat.push(next);
        }

        // MiniFAT sectors
        let (first_mini_fat_sector, num_mini_fat_sectors) = if !mini_fat.is_empty() {
            let mut mf_bytes = Vec::with_capacity(mini_fat.len() * 4);
            for &entry in &mini_fat {
                mf_bytes.extend_from_slice(&entry.to_le_bytes());
            }
            let rem = mf_bytes.len() % SECTOR_SIZE_V3;
            if rem != 0 {
                let pad_entries = (SECTOR_SIZE_V3 - rem) / 4;
                for _ in 0..pad_entries {
                    mf_bytes.extend_from_slice(&FREESECT.to_le_bytes());
                }
            }
            let cnt = mf_bytes.len() / SECTOR_SIZE_V3;
            let start = alloc_chain(&mut sectors, &mut fat, &mf_bytes);
            (start, cnt as u32)
        } else {
            (ENDOFCHAIN, 0u32)
        };

        // Mini-stream container sectors
        let root_mini_start = alloc_chain(&mut sectors, &mut fat, &mini_data);
        let root_mini_size = mini_data.len() as u64;

        // Regular streams
        for (idx, data) in regular_streams {
            allocs[idx].start_sector = alloc_chain(&mut sectors, &mut fat, data);
        }

        // Populate directory entries with balanced red-black BST over 1..=allocs.len().
        let mut dir_buf = vec![0u8; dir_sectors * SECTOR_SIZE_V3];
        let root_child = if allocs.is_empty() {
            FREESECT
        } else {
            build_dir_tree(&allocs, 0, allocs.len(), &mut dir_buf)
        };
        write_dir_slot(
            &mut dir_buf[0..DIR_ENTRY_SIZE],
            "Root Entry",
            5,
            1,
            FREESECT,
            FREESECT,
            root_child,
            root_mini_start,
            root_mini_size,
        );
        for k in 0..dir_sectors {
            sectors[k].copy_from_slice(&dir_buf[k * SECTOR_SIZE_V3..(k + 1) * SECTOR_SIZE_V3]);
        }

        // Compute FAT & DIFAT sector counts until fixed point.
        let entries_per_fat = SECTOR_SIZE_V3 / 4;
        let difat_ptrs_per_sec = entries_per_fat - 1;
        let base_sectors = sectors.len();
        let mut num_fat = base_sectors.div_ceil(entries_per_fat).max(1);
        let mut num_difat = 0usize;
        loop {
            let need_difat = if num_fat > 109 {
                (num_fat - 109).div_ceil(difat_ptrs_per_sec)
            } else {
                0
            };
            let need_fat = (base_sectors + num_fat + need_difat).div_ceil(entries_per_fat);
            if need_fat == num_fat && need_difat == num_difat {
                break;
            }
            num_fat = need_fat;
            num_difat = need_difat;
        }

        let mut fat_sector_ids = Vec::with_capacity(num_fat);
        for _ in 0..num_fat {
            let sid = sectors.len() as u32;
            fat_sector_ids.push(sid);
            sectors.push([0u8; SECTOR_SIZE_V3]);
            fat.push(FATSECT);
        }
        let mut difat_sector_ids = Vec::with_capacity(num_difat);
        for _ in 0..num_difat {
            let sid = sectors.len() as u32;
            difat_sector_ids.push(sid);
            sectors.push([0u8; SECTOR_SIZE_V3]);
            fat.push(DIFSECT);
        }

        // Pad FAT to full sector boundary with FREESECT and write into its sectors.
        fat.resize(num_fat * entries_per_fat, FREESECT);
        for (i, &fsid) in fat_sector_ids.iter().enumerate() {
            let sec = &mut sectors[fsid as usize];
            for k in 0..entries_per_fat {
                let val = fat[i * entries_per_fat + k];
                sec[k * 4..k * 4 + 4].copy_from_slice(&val.to_le_bytes());
            }
        }

        // Write chained DIFAT sectors if num_fat > 109.
        let mut fat_cursor = 109usize;
        for (d_idx, &dsid) in difat_sector_ids.iter().enumerate() {
            let sec = &mut sectors[dsid as usize];
            for k in 0..difat_ptrs_per_sec {
                let val = if fat_cursor < fat_sector_ids.len() {
                    let v = fat_sector_ids[fat_cursor];
                    fat_cursor += 1;
                    v
                } else {
                    FREESECT
                };
                sec[k * 4..k * 4 + 4].copy_from_slice(&val.to_le_bytes());
            }
            let next_difat = difat_sector_ids
                .get(d_idx + 1)
                .copied()
                .unwrap_or(ENDOFCHAIN);
            sec[difat_ptrs_per_sec * 4..difat_ptrs_per_sec * 4 + 4]
                .copy_from_slice(&next_difat.to_le_bytes());
        }

        // Assemble 512-byte CFB v3 header.
        let mut header = [0u8; SECTOR_SIZE_V3];
        header[0..8].copy_from_slice(&CFB_MAGIC);
        header[24..26].copy_from_slice(&0x003Eu16.to_le_bytes()); // minor version
        header[26..28].copy_from_slice(&0x0003u16.to_le_bytes()); // major version 3
        header[28..30].copy_from_slice(&0xFFFEu16.to_le_bytes()); // little-endian
        header[30..32].copy_from_slice(&9u16.to_le_bytes()); // 512 B sectors
        header[32..34].copy_from_slice(&6u16.to_le_bytes()); // 64 B mini sectors
        header[44..48].copy_from_slice(&(num_fat as u32).to_le_bytes());
        header[48..52].copy_from_slice(&first_dir_sector.to_le_bytes());
        header[56..60].copy_from_slice(&(MINI_STREAM_CUTOFF as u32).to_le_bytes());
        header[60..64].copy_from_slice(&first_mini_fat_sector.to_le_bytes());
        header[64..68].copy_from_slice(&num_mini_fat_sectors.to_le_bytes());
        let first_difat = difat_sector_ids.first().copied().unwrap_or(ENDOFCHAIN);
        header[68..72].copy_from_slice(&first_difat.to_le_bytes());
        header[72..76].copy_from_slice(&(num_difat as u32).to_le_bytes());
        for i in 0..109 {
            let val = fat_sector_ids.get(i).copied().unwrap_or(FREESECT);
            header[76 + i * 4..80 + i * 4].copy_from_slice(&val.to_le_bytes());
        }

        let mut out = Vec::with_capacity((1 + sectors.len()) * SECTOR_SIZE_V3);
        out.extend_from_slice(&header);
        for sec in &sectors {
            out.extend_from_slice(sec);
        }
        Ok(out)
    }
}

fn cmp_cfb_names(a: &str, b: &str) -> Ordering {
    let au: Vec<u16> = a.encode_utf16().collect();
    let bu: Vec<u16> = b.encode_utf16().collect();
    match au.len().cmp(&bu.len()) {
        Ordering::Equal => {
            for (&ca, &cb) in au.iter().zip(bu.iter()) {
                let ua = if (b'a' as u16..=b'z' as u16).contains(&ca) {
                    ca - 32
                } else {
                    ca
                };
                let ub = if (b'a' as u16..=b'z' as u16).contains(&cb) {
                    cb - 32
                } else {
                    cb
                };
                match ua.cmp(&ub) {
                    Ordering::Equal => continue,
                    other => return other,
                }
            }
            Ordering::Equal
        }
        other => other,
    }
}

struct StreamAlloc {
    name: String,
    size: usize,
    start_sector: u32,
}

fn build_dir_tree(allocs: &[StreamAlloc], lo: usize, hi: usize, dir_buf: &mut [u8]) -> u32 {
    if lo >= hi {
        return FREESECT;
    }
    let mid = lo + (hi - lo) / 2;
    let left = build_dir_tree(allocs, lo, mid, dir_buf);
    let right = build_dir_tree(allocs, mid + 1, hi, dir_buf);
    let info = &allocs[mid];
    let dir_id = (mid + 1) as u32;
    let off = (dir_id as usize) * DIR_ENTRY_SIZE;
    write_dir_slot(
        &mut dir_buf[off..off + DIR_ENTRY_SIZE],
        &info.name,
        2, // stream
        1, // black
        left,
        right,
        FREESECT,
        info.start_sector,
        info.size as u64,
    );
    dir_id
}

#[allow(clippy::too_many_arguments)]
fn write_dir_slot(
    slot: &mut [u8],
    name: &str,
    obj_type: u8,
    color_flag: u8,
    left_id: u32,
    right_id: u32,
    child_id: u32,
    start_sect: u32,
    stream_size: u64,
) {
    let mut utf16: Vec<u16> = name.encode_utf16().collect();
    if utf16.len() > 31 {
        utf16.truncate(31);
    }
    utf16.push(0);
    for (i, &cu) in utf16.iter().enumerate() {
        slot[i * 2..i * 2 + 2].copy_from_slice(&cu.to_le_bytes());
    }
    let name_bytes_len = (utf16.len() * 2) as u16;
    slot[64..66].copy_from_slice(&name_bytes_len.to_le_bytes());
    slot[66] = obj_type;
    slot[67] = color_flag;
    slot[68..72].copy_from_slice(&left_id.to_le_bytes());
    slot[72..76].copy_from_slice(&right_id.to_le_bytes());
    slot[76..80].copy_from_slice(&child_id.to_le_bytes());
    slot[116..120].copy_from_slice(&start_sect.to_le_bytes());
    slot[120..128].copy_from_slice(&stream_size.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cfb_roundtrips_mini_and_regular_streams_case_insensitively() {
        let small = b"small-mini-stream-payload";
        let large = vec![0xABu8; 10_000];
        let bytes = CfbContainer::write_streams(&[("Current User", small), ("MainStream", &large)])
            .expect("write cfb");
        let parsed = CfbContainer::from_bytes(&bytes, CfbLimits::default()).expect("read cfb");
        assert_eq!(parsed.get_stream("current user"), Some(small.as_slice()));
        assert_eq!(parsed.get_stream("MAINSTREAM"), Some(large.as_slice()));
    }

    #[test]
    fn cfb_rejects_cross_stream_shared_sector_and_cycles() {
        let a = vec![0x11u8; 5_000];
        let b = vec![0x22u8; 5_000];
        let mut bytes =
            CfbContainer::write_streams(&[("StreamA", &a), ("StreamB", &b)]).expect("write cfb");
        // Corrupt StreamB's directory start sector (entry 2) to match StreamA's start sector (entry 1).
        let dir_base = SECTOR_SIZE_V3; // sector 0
        let a_start = u32::from_le_bytes([
            bytes[dir_base + DIR_ENTRY_SIZE + 116],
            bytes[dir_base + DIR_ENTRY_SIZE + 117],
            bytes[dir_base + DIR_ENTRY_SIZE + 118],
            bytes[dir_base + DIR_ENTRY_SIZE + 119],
        ]);
        let b_off = dir_base + 2 * DIR_ENTRY_SIZE + 116;
        bytes[b_off..b_off + 4].copy_from_slice(&a_start.to_le_bytes());
        assert!(matches!(
            CfbContainer::from_bytes(&bytes, CfbLimits::default()),
            Err(OpcError::MalformedZip(_))
        ));
    }
}
