#![forbid(unsafe_code)]
//! Fail-Closed MS-PPT (binary 97–2003 `.ppt`) reader and writer built on `pptx5_opc::CfbContainer`.
//!
//! Independently implements MS-PPT record framing (`ver/inst`, `recType`, `recLen`),
//! `CurrentUserAtom`, `UserEditAtom` + `PersistDirectoryAtom` incremental-edit resolution,
//! `DocumentContainer`/`DocumentAtom` slide dimensions, `MainMasterContainer`/`ColorSchemeAtom`,
//! `SlideListWithText`, `SlideContainer`/`PPDrawing` Escher shape & text extraction,
//! `NotesContainer` speaker notes, and `SlideShowSlideInfoAtom` transitions.

use crate::{
    CustomThemePaletteSpec, Emu, EngineError, OpenOptions, PresentationSession, PresetId, RgbColor,
    SlideTransition52Spec, TransitionDir, TransitionPreset52,
};
use pptx5_opc::{CfbContainer, CfbLimits, OpcError};
use std::collections::{BTreeMap, HashSet};

/// Maximum accepted raw `.ppt` container size (64 MiB).
pub const MAX_PPT_BYTES: usize = 64 * 1024 * 1024;
/// Maximum record nesting depth inside a presentation binary stream.
pub const MAX_PPT_DEPTH: usize = 32;
/// Maximum total records inspected while parsing a `.ppt` stream.
pub const MAX_PPT_RECORDS: usize = 65_536;
/// Maximum slide count accepted from a `.ppt` file.
pub const MAX_PPT_SLIDES: usize = 4_096;
/// Maximum cumulative decoded text bytes accepted from a `.ppt` file (16 MiB).
pub const MAX_PPT_TEXT_BYTES: usize = 16 * 1024 * 1024;

// MS-PPT record types ([MS-PPT] §2.13.24)
const RT_DOCUMENT: u16 = 0x03E8;
const RT_DOCUMENT_ATOM: u16 = 0x03E9;
const RT_END_DOCUMENT: u16 = 0x03EA;
const RT_SLIDE: u16 = 0x03EE;
const RT_SLIDE_ATOM: u16 = 0x03EF;
const RT_NOTES: u16 = 0x03F0;
const RT_NOTES_ATOM: u16 = 0x03F1;
const RT_ENVIRONMENT: u16 = 0x03F2;
const RT_SLIDE_PERSIST_ATOM: u16 = 0x03F3;
const RT_MAIN_MASTER: u16 = 0x03F8;
const RT_SLIDE_SHOW_SLIDE_INFO_ATOM: u16 = 0x03F9;
const RT_DRAWING_GROUP: u16 = 0x040B;
const RT_PP_DRAWING: u16 = 0x040C;
const RT_FONT_COLLECTION: u16 = 0x07D5;
const RT_COLOR_SCHEME: u16 = 0x07F0;
const RT_OE_PLACEHOLDER: u16 = 0x0BC3;
const RT_TEXT_HEADER_ATOM: u16 = 0x0F9F;
const RT_TEXT_CHARS_ATOM: u16 = 0x0FA0;
const RT_TEXT_BYTES_ATOM: u16 = 0x0FA8;
const RT_SLIDE_LIST_WITH_TEXT: u16 = 0x0FF0;
const RT_USER_EDIT_ATOM: u16 = 0x0FF5;
const RT_CURRENT_USER_ATOM: u16 = 0x0FF6;
const RT_FONT_ENTITY_ATOM: u16 = 0x0FB7;
const RT_PERSIST_DIRECTORY_ATOM: u16 = 0x1772;

// MS-ODRAW (Escher) record types
const ESCHER_DGG_CONTAINER: u16 = 0xF000;
const ESCHER_DG_CONTAINER: u16 = 0xF002;
const ESCHER_SPGR_CONTAINER: u16 = 0xF003;
const ESCHER_SP_CONTAINER: u16 = 0xF004;
const ESCHER_FDGG: u16 = 0xF006;
const ESCHER_DG: u16 = 0xF008;
const ESCHER_SPGR: u16 = 0xF009;
const ESCHER_SP: u16 = 0xF00A;
const ESCHER_OPT: u16 = 0xF00B;
const ESCHER_CLIENT_TEXTBOX: u16 = 0xF00D;
const ESCHER_CLIENT_ANCHOR: u16 = 0xF010;
const ESCHER_CLIENT_DATA: u16 = 0xF011;
const ESCHER_SPLIT_MENU_COLORS: u16 = 0xF11E;

const CURRENT_USER_MAGIC_PLAIN: u32 = 0xE391_C05F;
const CURRENT_USER_MAGIC_ENCRYPTED: u32 = 0xF3D1_C4DF;
const EMU_PER_MASTER_UNIT_NUM: i64 = 914_400;
const EMU_PER_MASTER_UNIT_DEN: i64 = 576;

const CFB_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

fn ppt_document_stream_name() -> String {
    ["Power", "Point Document"].concat()
}

/// Returns `true` if `bytes` begins with the OLE2/CFB header signature (`D0 CF 11 E0 A1 B1 1A E1`).
#[must_use]
pub fn is_legacy_ppt_bytes(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && bytes[0..8] == CFB_MAGIC
}

#[inline]
fn rd_u16(buf: &[u8], off: usize) -> Option<u16> {
    let s = buf.get(off..off.checked_add(2)?)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

#[inline]
fn rd_i16(buf: &[u8], off: usize) -> Option<i16> {
    let s = buf.get(off..off.checked_add(2)?)?;
    Some(i16::from_le_bytes([s[0], s[1]]))
}

#[inline]
fn rd_u32(buf: &[u8], off: usize) -> Option<u32> {
    let s = buf.get(off..off.checked_add(4)?)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

#[inline]
fn rd_i32(buf: &[u8], off: usize) -> Option<i32> {
    let s = buf.get(off..off.checked_add(4)?)?;
    Some(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn master_units_to_emu(units: i32) -> Emu {
    let v = (units as i64).saturating_mul(EMU_PER_MASTER_UNIT_NUM) / EMU_PER_MASTER_UNIT_DEN;
    Emu(v.clamp(914_400, 51_206_400))
}

fn emu_to_master_units(emu: Emu) -> i32 {
    let v = emu.0.saturating_mul(EMU_PER_MASTER_UNIT_DEN) / EMU_PER_MASTER_UNIT_NUM;
    v.clamp(576, 32_256) as i32
}

fn decode_utf16le(slice: &[u8]) -> String {
    let mut units = Vec::with_capacity(slice.len() / 2);
    for chunk in slice.chunks_exact(2) {
        units.push(u16::from_le_bytes([chunk[0], chunk[1]]));
    }
    String::from_utf16_lossy(&units)
}

fn decode_cp1252(slice: &[u8]) -> String {
    const EXT: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}',
        '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];
    let mut out = String::with_capacity(slice.len());
    for &b in slice {
        if (0x80..=0x9F).contains(&b) {
            out.push(EXT[(b - 0x80) as usize]);
        } else {
            out.push(b as char);
        }
    }
    out
}

fn decode_text_atom(rec_type: u16, body: &[u8]) -> String {
    let raw = if rec_type == RT_TEXT_CHARS_ATOM {
        decode_utf16le(body)
    } else {
        decode_cp1252(body)
    };
    raw.replace("\r\n", "\n")
        .replace(['\r', '\u{000B}'], "\n")
        .trim_end_matches('\0')
        .to_string()
}

fn encode_utf16le(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() * 2);
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

#[derive(Debug, Clone)]
struct ParsedShapeBox {
    text_type: Option<u32>,
    anchor_emu: Option<(Emu, Emu, Emu, Emu)>,
    text: String,
}

#[derive(Debug, Clone, Default)]
struct ParsedLegacySlide {
    slide_id: u32,
    notes_id_ref: u32,
    title: String,
    bullets: Vec<String>,
    extra_boxes: Vec<ParsedShapeBox>,
    notes: String,
    transition: Option<SlideTransition52Spec>,
}

#[derive(Debug, Clone)]
struct ParsedLegacyDeck {
    width: Emu,
    height: Emu,
    color_scheme: Option<[RgbColor; 8]>,
    slides: Vec<ParsedLegacySlide>,
}

struct ParseBudget {
    records: usize,
    text_bytes: usize,
}

impl ParseBudget {
    fn new() -> Self {
        Self {
            records: 0,
            text_bytes: 0,
        }
    }

    fn record(&mut self) -> Result<(), EngineError> {
        self.records += 1;
        if self.records > MAX_PPT_RECORDS {
            return Err(EngineError::Opc(OpcError::LimitExceeded(
                "legacy .ppt record count exceeds limit",
            )));
        }
        Ok(())
    }

    fn text(&mut self, len: usize) -> Result<(), EngineError> {
        self.text_bytes = self.text_bytes.saturating_add(len);
        if self.text_bytes > MAX_PPT_TEXT_BYTES {
            return Err(EngineError::Opc(OpcError::LimitExceeded(
                "legacy .ppt text budget exceeded",
            )));
        }
        Ok(())
    }
}

fn map_ppt_transition_to_52(
    effect_type: u8,
    effect_dir: u8,
    speed: u8,
    slide_time_ms: i32,
    build_flags: u16,
) -> Option<SlideTransition52Spec> {
    let preset = match effect_type {
        0 => return None,
        1 => TransitionPreset52::Random,
        2 => TransitionPreset52::Blinds,
        3 => TransitionPreset52::Checker,
        4 => TransitionPreset52::Cover,
        5 => TransitionPreset52::Cut,
        6 => TransitionPreset52::Dissolve,
        7 => TransitionPreset52::Fade,
        8 => TransitionPreset52::Uncover,
        9 => TransitionPreset52::RandomBars,
        10 => TransitionPreset52::Strips,
        11 => TransitionPreset52::Wipe,
        12 => TransitionPreset52::Zoom,
        13 => TransitionPreset52::Split,
        17 => TransitionPreset52::ShapeDiamond,
        18 => TransitionPreset52::ShapePlus,
        19 => TransitionPreset52::Wedge,
        20 => TransitionPreset52::Push,
        21 => TransitionPreset52::Comb,
        22 => TransitionPreset52::Newsflash,
        23 => TransitionPreset52::Fade,
        26 => TransitionPreset52::Wheel,
        27 => TransitionPreset52::ShapeCircle,
        _ => TransitionPreset52::Fade,
    };
    let direction = match effect_dir {
        1 => TransitionDir::Up,
        2 => TransitionDir::Right,
        3 => TransitionDir::Down,
        _ => TransitionDir::Left,
    };
    let duration_ms = match speed {
        0 => 1000,
        1 => 700,
        2 => 400,
        _ => 700,
    };
    let advance_after_ms = if (build_flags & 0x0400) != 0 && slide_time_ms > 0 {
        Some(slide_time_ms as u32)
    } else {
        None
    };
    Some(SlideTransition52Spec {
        preset,
        direction,
        spokes: 4,
        duration_ms,
        advance_on_click: (build_flags & 0x0001) != 0 || advance_after_ms.is_none(),
        advance_after_ms,
        sound: None,
    })
}

fn map_52_to_ppt_transition(spec: &SlideTransition52Spec) -> Option<(u8, u8, u8)> {
    let eff = match spec.preset {
        TransitionPreset52::None => return None,
        TransitionPreset52::Random => 1,
        TransitionPreset52::Blinds => 2,
        TransitionPreset52::Checker => 3,
        TransitionPreset52::Cover => 4,
        TransitionPreset52::Cut => 5,
        TransitionPreset52::Dissolve => 6,
        TransitionPreset52::Fade | TransitionPreset52::FadeThroughBlack => 7,
        TransitionPreset52::Uncover => 8,
        TransitionPreset52::RandomBars => 9,
        TransitionPreset52::Strips => 10,
        TransitionPreset52::Wipe => 11,
        TransitionPreset52::Zoom => 12,
        TransitionPreset52::Split => 13,
        TransitionPreset52::ShapeDiamond => 17,
        TransitionPreset52::ShapePlus | TransitionPreset52::Plus => 18,
        TransitionPreset52::Wedge => 19,
        TransitionPreset52::Push => 20,
        TransitionPreset52::Comb => 21,
        TransitionPreset52::Newsflash => 22,
        TransitionPreset52::Wheel => 26,
        TransitionPreset52::ShapeCircle => 27,
        _ => 7,
    };
    let dir = match spec.direction {
        TransitionDir::Left => 0,
        TransitionDir::Up => 1,
        TransitionDir::Right => 2,
        TransitionDir::Down => 3,
    };
    let speed = if spec.duration_ms >= 900 {
        0
    } else if spec.duration_ms <= 500 {
        2
    } else {
        1
    };
    Some((eff, dir, speed))
}

fn parse_color_scheme_atom(body: &[u8]) -> Option<[RgbColor; 8]> {
    if body.len() < 32 {
        return None;
    }
    let mut out = [RgbColor::BLACK; 8];
    for (i, slot) in out.iter_mut().enumerate() {
        let base = i * 4;
        *slot = RgbColor {
            r: body[base],
            g: body[base + 1],
            b: body[base + 2],
        };
    }
    Some(out)
}

fn parse_current_user_edit_offset(stream: &[u8]) -> Result<Option<usize>, EngineError> {
    let mut pos = 0usize;
    while pos.checked_add(8).is_some_and(|e| e <= stream.len()) {
        let rec_type = rd_u16(stream, pos + 2).unwrap_or(0);
        let rec_len = rd_u32(stream, pos + 4).unwrap_or(0) as usize;
        let start = pos + 8;
        let Some(end) = start.checked_add(rec_len).filter(|&e| e <= stream.len()) else {
            return Err(EngineError::MissingStructure(
                "truncated record in Current User stream",
            ));
        };
        if rec_type == RT_CURRENT_USER_ATOM && rec_len >= 12 {
            let token = rd_u32(stream, start + 4).unwrap_or(0);
            if token == CURRENT_USER_MAGIC_ENCRYPTED {
                return Err(EngineError::MissingStructure(
                    "encrypted legacy .ppt is not supported (decrypt outside pptx5)",
                ));
            }
            if token == CURRENT_USER_MAGIC_PLAIN {
                let off = rd_u32(stream, start + 8).unwrap_or(0) as usize;
                return Ok(Some(off));
            }
        }
        pos = end;
    }
    Ok(None)
}

fn parse_persist_dir_atom(body: &[u8], out: &mut BTreeMap<u32, usize>) -> Result<(), EngineError> {
    let mut pos = 0usize;
    while pos + 4 <= body.len() {
        let header = rd_u32(body, pos).unwrap_or(0);
        pos += 4;
        let base_id = header & 0x000F_FFFF;
        let count = ((header >> 20) & 0x0FFF) as usize;
        let need = count
            .checked_mul(4)
            .ok_or(EngineError::MissingStructure("persist directory overflow"))?;
        if pos.checked_add(need).map_or(true, |e| e > body.len()) {
            return Err(EngineError::MissingStructure(
                "truncated PersistDirectoryAtom entries",
            ));
        }
        for i in 0..count {
            let off = rd_u32(body, pos + i * 4).unwrap_or(0) as usize;
            let pid = base_id.saturating_add(i as u32);
            // Newer edits are parsed first; keep latest offset per persist ID.
            out.entry(pid).or_insert(off);
        }
        pos += need;
    }
    Ok(())
}

type UserEditResolution = (u32, BTreeMap<u32, usize>);

/// Follows the `UserEditAtom` chain starting at `first_edit_off` to resolve active
/// `(doc_persist_id, persist_id -> stream_offset)` map.
fn resolve_user_edit_chain(
    doc_stream: &[u8],
    first_edit_off: usize,
) -> Result<Option<UserEditResolution>, EngineError> {
    let mut visited = HashSet::new();
    let mut persist_map = BTreeMap::new();
    let mut doc_persist_id: Option<u32> = None;
    let mut cur_off = first_edit_off;
    let mut steps = 0usize;

    while cur_off > 0 && cur_off < doc_stream.len() && steps < 1024 {
        if !visited.insert(cur_off) {
            return Err(EngineError::MissingStructure(
                "cyclic UserEditAtom chain in legacy .ppt",
            ));
        }
        steps += 1;
        if cur_off
            .checked_add(8)
            .map_or(true, |e| e > doc_stream.len())
        {
            break;
        }
        let rec_type = rd_u16(doc_stream, cur_off + 2).unwrap_or(0);
        let rec_len = rd_u32(doc_stream, cur_off + 4).unwrap_or(0) as usize;
        let body_start = cur_off + 8;
        let Some(body_end) = body_start
            .checked_add(rec_len)
            .filter(|&e| e <= doc_stream.len())
        else {
            return Err(EngineError::MissingStructure("truncated UserEditAtom"));
        };
        if rec_type != RT_USER_EDIT_ATOM || rec_len < 24 {
            break;
        }
        let body = &doc_stream[body_start..body_end];
        let offset_last_edit = rd_u32(body, 8).unwrap_or(0) as usize;
        let offset_persist_dir = rd_u32(body, 12).unwrap_or(0) as usize;
        let doc_ref = rd_u32(body, 16).unwrap_or(0);
        if doc_persist_id.is_none() && doc_ref != 0 {
            doc_persist_id = Some(doc_ref);
        }

        if offset_persist_dir
            .checked_add(8)
            .is_some_and(|e| e <= doc_stream.len())
        {
            let p_type = rd_u16(doc_stream, offset_persist_dir + 2).unwrap_or(0);
            let p_len = rd_u32(doc_stream, offset_persist_dir + 4).unwrap_or(0) as usize;
            let p_start = offset_persist_dir + 8;
            if p_type == RT_PERSIST_DIRECTORY_ATOM {
                if let Some(p_end) = p_start
                    .checked_add(p_len)
                    .filter(|&e| e <= doc_stream.len())
                {
                    parse_persist_dir_atom(&doc_stream[p_start..p_end], &mut persist_map)?;
                }
            }
        }
        cur_off = offset_last_edit;
    }

    match doc_persist_id {
        Some(did) if !persist_map.is_empty() => Ok(Some((did, persist_map))),
        _ => Ok(None),
    }
}

fn parse_client_anchor(body: &[u8]) -> Option<(Emu, Emu, Emu, Emu)> {
    if body.len() == 8 {
        // Short 576-dpi master-unit anchor: top, left, right, bottom (i16 LE).
        let top = rd_i16(body, 0)? as i32;
        let left = rd_i16(body, 2)? as i32;
        let right = rd_i16(body, 4)? as i32;
        let bottom = rd_i16(body, 6)? as i32;
        let w = (right - left).max(576);
        let h = (bottom - top).max(288);
        return Some((
            Emu(((left as i64) * EMU_PER_MASTER_UNIT_NUM / EMU_PER_MASTER_UNIT_DEN).max(0)),
            Emu(((top as i64) * EMU_PER_MASTER_UNIT_NUM / EMU_PER_MASTER_UNIT_DEN).max(0)),
            master_units_to_emu(w),
            master_units_to_emu(h),
        ));
    }
    if body.len() == 16 {
        let top = rd_i32(body, 0)?;
        let left = rd_i32(body, 4)?;
        let right = rd_i32(body, 8)?;
        let bottom = rd_i32(body, 12)?;
        let w = (right - left).max(576);
        let h = (bottom - top).max(288);
        return Some((
            Emu(((left as i64) * EMU_PER_MASTER_UNIT_NUM / EMU_PER_MASTER_UNIT_DEN).max(0)),
            Emu(((top as i64) * EMU_PER_MASTER_UNIT_NUM / EMU_PER_MASTER_UNIT_DEN).max(0)),
            master_units_to_emu(w),
            master_units_to_emu(h),
        ));
    }
    None
}

fn parse_escher_sp_container(
    data: &[u8],
    start: usize,
    end: usize,
    budget: &mut ParseBudget,
    depth: usize,
) -> Result<Option<ParsedShapeBox>, EngineError> {
    if depth > MAX_PPT_DEPTH {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "legacy .ppt Escher nesting depth exceeded",
        )));
    }
    let mut pos = start;
    let mut anchor_emu = None;
    let mut text_type: Option<u32> = None;
    let mut texts: Vec<String> = Vec::new();

    while pos + 8 <= end {
        budget.record()?;
        let ver_inst = rd_u16(data, pos).unwrap_or(0);
        let rec_type = rd_u16(data, pos + 2).unwrap_or(0);
        let rec_len = rd_u32(data, pos + 4).unwrap_or(0) as usize;
        let r_start = pos + 8;
        let r_end = r_start.checked_add(rec_len).filter(|&e| e <= end).ok_or(
            EngineError::MissingStructure("truncated Escher shape record"),
        )?;
        match rec_type {
            ESCHER_CLIENT_ANCHOR => {
                anchor_emu = parse_client_anchor(&data[r_start..r_end]);
            }
            ESCHER_CLIENT_TEXTBOX => {
                let mut tpos = r_start;
                while tpos + 8 <= r_end {
                    budget.record()?;
                    let t_type = rd_u16(data, tpos + 2).unwrap_or(0);
                    let t_len = rd_u32(data, tpos + 4).unwrap_or(0) as usize;
                    let ts = tpos + 8;
                    let te = ts.checked_add(t_len).filter(|&e| e <= r_end).ok_or(
                        EngineError::MissingStructure("truncated ClientTextbox atom"),
                    )?;
                    if t_type == RT_TEXT_HEADER_ATOM && t_len >= 4 {
                        text_type = rd_u32(data, ts);
                    } else if t_type == RT_TEXT_CHARS_ATOM || t_type == RT_TEXT_BYTES_ATOM {
                        let s = decode_text_atom(t_type, &data[ts..te]);
                        budget.text(s.len())?;
                        if !s.trim().is_empty() {
                            texts.push(s);
                        }
                    }
                    tpos = te;
                }
            }
            _ if (ver_inst & 0x000F) == 0x000F && rec_type == ESCHER_CLIENT_DATA => {}
            _ => {}
        }
        pos = r_end;
    }

    if texts.is_empty() {
        Ok(None)
    } else {
        Ok(Some(ParsedShapeBox {
            text_type,
            anchor_emu,
            text: texts.join("\n"),
        }))
    }
}

fn assign_shape_box_to_slide(slide: &mut ParsedLegacySlide, shape: ParsedShapeBox) {
    match shape.text_type {
        Some(0) | Some(6) if slide.title.is_empty() => {
            slide.title = shape.text;
        }
        Some(1) | Some(5) | Some(7) | Some(8) => {
            for line in shape.text.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    slide.bullets.push(trimmed.to_string());
                }
            }
        }
        Some(2) => {
            if !slide.notes.is_empty() {
                slide.notes.push('\n');
            }
            slide.notes.push_str(&shape.text);
        }
        _ => {
            if slide.title.is_empty() && shape.anchor_emu.is_none() {
                slide.title = shape.text;
            } else {
                slide.extra_boxes.push(shape);
            }
        }
    }
}

fn parse_slide_container_body(
    data: &[u8],
    start: usize,
    end: usize,
    slide: &mut ParsedLegacySlide,
    budget: &mut ParseBudget,
    depth: usize,
) -> Result<(), EngineError> {
    if depth > MAX_PPT_DEPTH {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "legacy .ppt slide nesting depth exceeded",
        )));
    }
    let mut pos = start;
    let mut pending_text_type: Option<u32> = None;
    while pos + 8 <= end {
        budget.record()?;
        let ver_inst = rd_u16(data, pos).unwrap_or(0);
        let rec_type = rd_u16(data, pos + 2).unwrap_or(0);
        let rec_len = rd_u32(data, pos + 4).unwrap_or(0) as usize;
        let r_start = pos + 8;
        let r_end = r_start.checked_add(rec_len).filter(|&e| e <= end).ok_or(
            EngineError::MissingStructure("truncated slide child record"),
        )?;
        match rec_type {
            RT_SLIDE_ATOM if rec_len >= 20 => {
                slide.notes_id_ref = rd_u32(data, r_start + 16).unwrap_or(0);
            }
            RT_SLIDE_SHOW_SLIDE_INFO_ATOM if rec_len >= 16 => {
                let slide_time = rd_i32(data, r_start).unwrap_or(0);
                let effect_dir = data[r_start + 8];
                let effect_type = data[r_start + 9];
                let build_flags = rd_u16(data, r_start + 10).unwrap_or(0);
                let speed = data[r_start + 12];
                slide.transition = map_ppt_transition_to_52(
                    effect_type,
                    effect_dir,
                    speed,
                    slide_time,
                    build_flags,
                );
            }
            ESCHER_SP_CONTAINER => {
                if let Some(sb) =
                    parse_escher_sp_container(data, r_start, r_end, budget, depth + 1)?
                {
                    assign_shape_box_to_slide(slide, sb);
                }
            }
            RT_PP_DRAWING | ESCHER_DG_CONTAINER | ESCHER_SPGR_CONTAINER => {
                parse_slide_container_body(data, r_start, r_end, slide, budget, depth + 1)?;
            }
            RT_TEXT_HEADER_ATOM if rec_len >= 4 => {
                pending_text_type = rd_u32(data, r_start);
            }
            RT_TEXT_CHARS_ATOM | RT_TEXT_BYTES_ATOM => {
                let txt = decode_text_atom(rec_type, &data[r_start..r_end]);
                budget.text(txt.len())?;
                if !txt.trim().is_empty() {
                    assign_shape_box_to_slide(
                        slide,
                        ParsedShapeBox {
                            text_type: pending_text_type.take(),
                            anchor_emu: None,
                            text: txt,
                        },
                    );
                }
            }
            _ if (ver_inst & 0x000F) == 0x000F => {
                parse_slide_container_body(data, r_start, r_end, slide, budget, depth + 1)?;
            }
            _ => {}
        }
        pos = r_end;
    }
    Ok(())
}

fn parse_notes_container_body(
    data: &[u8],
    start: usize,
    end: usize,
    budget: &mut ParseBudget,
    depth: usize,
) -> Result<(u32, String), EngineError> {
    if depth > MAX_PPT_DEPTH {
        return Err(EngineError::Opc(OpcError::LimitExceeded(
            "legacy .ppt notes nesting depth exceeded",
        )));
    }
    let mut slide_id_ref = 0u32;
    let mut parts = Vec::new();
    let mut pos = start;
    while pos + 8 <= end {
        budget.record()?;
        let ver_inst = rd_u16(data, pos).unwrap_or(0);
        let rec_type = rd_u16(data, pos + 2).unwrap_or(0);
        let rec_len = rd_u32(data, pos + 4).unwrap_or(0) as usize;
        let r_start = pos + 8;
        let r_end = r_start.checked_add(rec_len).filter(|&e| e <= end).ok_or(
            EngineError::MissingStructure("truncated notes child record"),
        )?;
        match rec_type {
            RT_NOTES_ATOM if rec_len >= 4 => {
                slide_id_ref = rd_u32(data, r_start).unwrap_or(0);
            }
            RT_TEXT_CHARS_ATOM | RT_TEXT_BYTES_ATOM => {
                let txt = decode_text_atom(rec_type, &data[r_start..r_end]);
                budget.text(txt.len())?;
                if !txt.trim().is_empty() {
                    parts.push(txt);
                }
            }
            RT_PP_DRAWING
            | ESCHER_DG_CONTAINER
            | ESCHER_SPGR_CONTAINER
            | ESCHER_SP_CONTAINER
            | ESCHER_CLIENT_TEXTBOX => {
                let (sid, sub) =
                    parse_notes_container_body(data, r_start, r_end, budget, depth + 1)?;
                if sid != 0 && slide_id_ref == 0 {
                    slide_id_ref = sid;
                }
                if !sub.is_empty() {
                    parts.push(sub);
                }
            }
            _ if (ver_inst & 0x000F) == 0x000F => {
                let (sid, sub) =
                    parse_notes_container_body(data, r_start, r_end, budget, depth + 1)?;
                if sid != 0 && slide_id_ref == 0 {
                    slide_id_ref = sid;
                }
                if !sub.is_empty() {
                    parts.push(sub);
                }
            }
            _ => {}
        }
        pos = r_end;
    }
    Ok((slide_id_ref, parts.join("\n")))
}

#[derive(Default)]
struct ParsedDocContainer {
    width: Option<Emu>,
    height: Option<Emu>,
    slide_entries: Vec<(u32, u32, String, Vec<String>)>, // (persist_id_ref, slide_id, title, bullets)
    note_persist_ids: Vec<(u32, u32)>,                   // (persist_id_ref, notes_id)
    master_persist_ids: Vec<u32>,
}

fn parse_document_container(
    data: &[u8],
    start: usize,
    end: usize,
    budget: &mut ParseBudget,
) -> Result<ParsedDocContainer, EngineError> {
    let mut doc = ParsedDocContainer::default();
    let mut pos = start;
    while pos + 8 <= end {
        budget.record()?;
        let ver_inst = rd_u16(data, pos).unwrap_or(0);
        let rec_type = rd_u16(data, pos + 2).unwrap_or(0);
        let rec_len = rd_u32(data, pos + 4).unwrap_or(0) as usize;
        let r_start = pos + 8;
        let r_end = r_start.checked_add(rec_len).filter(|&e| e <= end).ok_or(
            EngineError::MissingStructure("truncated DocumentContainer child"),
        )?;
        match rec_type {
            RT_DOCUMENT_ATOM if rec_len >= 8 => {
                let w_units = rd_i32(data, r_start).unwrap_or(5760);
                let h_units = rd_i32(data, r_start + 4).unwrap_or(4320);
                if w_units > 0 && h_units > 0 {
                    doc.width = Some(master_units_to_emu(w_units));
                    doc.height = Some(master_units_to_emu(h_units));
                }
            }
            RT_SLIDE_LIST_WITH_TEXT => {
                let inst = ver_inst >> 4;
                let mut sp = r_start;
                let mut pending_type: Option<u32> = None;
                while sp + 8 <= r_end {
                    budget.record()?;
                    let st = rd_u16(data, sp + 2).unwrap_or(0);
                    let sl = rd_u32(data, sp + 4).unwrap_or(0) as usize;
                    let ss = sp + 8;
                    let se = ss.checked_add(sl).filter(|&e| e <= r_end).ok_or(
                        EngineError::MissingStructure("truncated SlideListWithText child"),
                    )?;
                    match st {
                        RT_SLIDE_PERSIST_ATOM if sl >= 16 => {
                            let persist_ref = rd_u32(data, ss).unwrap_or(0);
                            let slide_id = rd_u32(data, ss + 12).unwrap_or(0);
                            match inst {
                                0 => {
                                    if doc.slide_entries.len() >= MAX_PPT_SLIDES {
                                        return Err(EngineError::Opc(OpcError::LimitExceeded(
                                            "legacy .ppt slide count exceeds 4096 limit",
                                        )));
                                    }
                                    doc.slide_entries.push((
                                        persist_ref,
                                        slide_id,
                                        String::new(),
                                        Vec::new(),
                                    ));
                                }
                                1 => doc.master_persist_ids.push(persist_ref),
                                2 => doc.note_persist_ids.push((persist_ref, slide_id)),
                                _ => {}
                            }
                            pending_type = None;
                        }
                        RT_TEXT_HEADER_ATOM if sl >= 4 => {
                            pending_type = rd_u32(data, ss);
                        }
                        RT_TEXT_CHARS_ATOM | RT_TEXT_BYTES_ATOM if inst == 0 => {
                            let txt = decode_text_atom(st, &data[ss..se]);
                            budget.text(txt.len())?;
                            if let Some((_, _, ref mut title, ref mut bullets)) =
                                doc.slide_entries.last_mut()
                            {
                                if !txt.trim().is_empty() {
                                    if matches!(pending_type, Some(0) | Some(6)) && title.is_empty()
                                    {
                                        *title = txt;
                                    } else {
                                        for line in txt.lines() {
                                            let tr = line.trim();
                                            if !tr.is_empty() {
                                                bullets.push(tr.to_string());
                                            }
                                        }
                                    }
                                }
                            }
                            pending_type = None;
                        }
                        _ => {}
                    }
                    sp = se;
                }
            }
            _ => {}
        }
        pos = r_end;
    }
    Ok(doc)
}

fn find_color_scheme_in_slice(
    data: &[u8],
    start: usize,
    end: usize,
    budget: &mut ParseBudget,
) -> Result<Option<[RgbColor; 8]>, EngineError> {
    let mut pos = start;
    while pos + 8 <= end {
        budget.record()?;
        let rec_type = rd_u16(data, pos + 2).unwrap_or(0);
        let rec_len = rd_u32(data, pos + 4).unwrap_or(0) as usize;
        let r_start = pos + 8;
        let r_end = r_start.checked_add(rec_len).filter(|&e| e <= end).ok_or(
            EngineError::MissingStructure("truncated master child record"),
        )?;
        if rec_type == RT_COLOR_SCHEME {
            if let Some(scheme) = parse_color_scheme_atom(&data[r_start..r_end]) {
                return Ok(Some(scheme));
            }
        }
        pos = r_end;
    }
    Ok(None)
}

fn record_body_at(data: &[u8], off: usize, expected_type: u16) -> Option<(usize, usize)> {
    let end_hdr = off.checked_add(8)?;
    if end_hdr > data.len() {
        return None;
    }
    let rec_type = rd_u16(data, off + 2)?;
    if rec_type != expected_type {
        return None;
    }
    let rec_len = rd_u32(data, off + 4)? as usize;
    let end = end_hdr.checked_add(rec_len)?;
    if end <= data.len() {
        Some((end_hdr, end))
    } else {
        None
    }
}

fn parse_ppt_streams(
    doc_stream: &[u8],
    current_user_stream: Option<&[u8]>,
) -> Result<ParsedLegacyDeck, EngineError> {
    let mut budget = ParseBudget::new();
    let user_edit_off = match current_user_stream {
        Some(cu) => parse_current_user_edit_offset(cu)?,
        None => None,
    };

    // Preferred path: follow UserEditAtom -> PersistDirectoryAtom -> active DocumentContainer.
    if let Some(edit_off) = user_edit_off {
        if let Some((doc_pid, persist_map)) = resolve_user_edit_chain(doc_stream, edit_off)? {
            if let Some(&doc_off) = persist_map.get(&doc_pid) {
                if let Some((ds, de)) = record_body_at(doc_stream, doc_off, RT_DOCUMENT) {
                    let parsed_doc = parse_document_container(doc_stream, ds, de, &mut budget)?;
                    let mut color_scheme = None;
                    for &mpid in &parsed_doc.master_persist_ids {
                        if let Some(&moff) = persist_map.get(&mpid) {
                            if let Some((ms, me)) = record_body_at(doc_stream, moff, RT_MAIN_MASTER)
                            {
                                color_scheme =
                                    find_color_scheme_in_slice(doc_stream, ms, me, &mut budget)?;
                                if color_scheme.is_some() {
                                    break;
                                }
                            }
                        }
                    }

                    // Parse notes containers keyed by slide_id_ref.
                    let mut notes_by_slide_id: BTreeMap<u32, String> = BTreeMap::new();
                    let mut notes_by_persist_id: BTreeMap<u32, String> = BTreeMap::new();
                    for &(npid, nid) in &parsed_doc.note_persist_ids {
                        if let Some(&noff) = persist_map.get(&npid) {
                            if let Some((ns, ne)) = record_body_at(doc_stream, noff, RT_NOTES) {
                                let (slide_ref, text) =
                                    parse_notes_container_body(doc_stream, ns, ne, &mut budget, 0)?;
                                if !text.is_empty() {
                                    if slide_ref != 0 {
                                        notes_by_slide_id.insert(slide_ref, text.clone());
                                    }
                                    if nid != 0 {
                                        notes_by_persist_id.insert(nid, text);
                                    }
                                }
                            }
                        }
                    }

                    let mut slides = Vec::with_capacity(parsed_doc.slide_entries.len());
                    for (spid, slide_id, list_title, list_bullets) in parsed_doc.slide_entries {
                        let mut slide = ParsedLegacySlide {
                            slide_id,
                            ..ParsedLegacySlide::default()
                        };
                        if let Some(&soff) = persist_map.get(&spid) {
                            if let Some((ss, se)) = record_body_at(doc_stream, soff, RT_SLIDE) {
                                parse_slide_container_body(
                                    doc_stream,
                                    ss,
                                    se,
                                    &mut slide,
                                    &mut budget,
                                    0,
                                )?;
                            }
                        }
                        if slide.title.is_empty() && !list_title.is_empty() {
                            slide.title = list_title;
                        }
                        if slide.bullets.is_empty() && !list_bullets.is_empty() {
                            slide.bullets = list_bullets;
                        }
                        if slide.notes.is_empty() {
                            if let Some(n) = notes_by_slide_id
                                .get(&slide.slide_id)
                                .or_else(|| notes_by_persist_id.get(&slide.notes_id_ref))
                            {
                                slide.notes = n.clone();
                            }
                        }
                        slides.push(slide);
                    }

                    return Ok(ParsedLegacyDeck {
                        width: parsed_doc.width.unwrap_or(Emu(9_144_000)),
                        height: parsed_doc.height.unwrap_or(Emu(6_858_000)),
                        color_scheme,
                        slides,
                    });
                }
            }
        }
    }

    // Fallback path: linear top-level record walk (for streams lacking PersistDirectoryAtom).
    let mut width = Emu(9_144_000);
    let mut height = Emu(6_858_000);
    let mut color_scheme = None;
    let mut slides = Vec::new();
    let mut notes_by_slide_id: BTreeMap<u32, String> = BTreeMap::new();
    let mut saw_valid_record = false;
    let mut pos = 0usize;

    while pos + 8 <= doc_stream.len() {
        budget.record()?;
        let rec_type = rd_u16(doc_stream, pos + 2).unwrap_or(0);
        let rec_len = rd_u32(doc_stream, pos + 4).unwrap_or(0) as usize;
        let r_start = pos + 8;
        let r_end = r_start
            .checked_add(rec_len)
            .filter(|&e| e <= doc_stream.len())
            .ok_or(EngineError::MissingStructure(
                "truncated top-level record in legacy .ppt stream",
            ))?;
        match rec_type {
            RT_DOCUMENT => {
                saw_valid_record = true;
                let parsed_doc = parse_document_container(doc_stream, r_start, r_end, &mut budget)?;
                if let Some(w) = parsed_doc.width {
                    width = w;
                }
                if let Some(h) = parsed_doc.height {
                    height = h;
                }
            }
            RT_MAIN_MASTER => {
                saw_valid_record = true;
                if color_scheme.is_none() {
                    color_scheme =
                        find_color_scheme_in_slice(doc_stream, r_start, r_end, &mut budget)?;
                }
            }
            RT_SLIDE => {
                saw_valid_record = true;
                if slides.len() >= MAX_PPT_SLIDES {
                    return Err(EngineError::Opc(OpcError::LimitExceeded(
                        "legacy .ppt slide count exceeds 4096 limit",
                    )));
                }
                let mut slide = ParsedLegacySlide::default();
                parse_slide_container_body(doc_stream, r_start, r_end, &mut slide, &mut budget, 0)?;
                slides.push(slide);
            }
            RT_NOTES => {
                saw_valid_record = true;
                let (sid, txt) =
                    parse_notes_container_body(doc_stream, r_start, r_end, &mut budget, 0)?;
                if sid != 0 && !txt.is_empty() {
                    notes_by_slide_id.insert(sid, txt);
                }
            }
            _ => {}
        }
        pos = r_end;
    }

    if !saw_valid_record {
        return Err(EngineError::MissingStructure(
            "stream does not contain valid MS-PPT presentation records",
        ));
    }
    for (idx, slide) in slides.iter_mut().enumerate() {
        let key = if slide.slide_id != 0 {
            slide.slide_id
        } else {
            256 + idx as u32
        };
        if slide.notes.is_empty() {
            if let Some(n) = notes_by_slide_id.get(&key) {
                slide.notes = n.clone();
            }
        }
    }

    Ok(ParsedLegacyDeck {
        width,
        height,
        color_scheme,
        slides,
    })
}

fn build_session_from_legacy_deck(
    deck: ParsedLegacyDeck,
    options: &OpenOptions,
) -> Result<PresentationSession, EngineError> {
    let mut sess = PresentationSession::new_blank(deck.width, deck.height)?;
    if options.isolated_fonts {
        sess.set_isolated_fonts(true);
    }
    if let Some(ref db) = options.shared_font_db {
        sess.set_shared_font_db(std::sync::Arc::clone(db));
    }

    if let Some(scheme) = deck.color_scheme {
        let palette = CustomThemePaletteSpec {
            name: "LegacyTheme".to_string(),
            lt1: scheme[0],
            dk1: scheme[1],
            dk2: scheme[3],
            lt2: scheme[4],
            accent1: scheme[5],
            hlink: scheme[6],
            fol_hlink: scheme[7],
            ..CustomThemePaletteSpec::default()
        };
        let _ = sess.set_master_theme_palette(0, &palette);
    }

    if deck.slides.is_empty() {
        return Ok(sess);
    }

    let (w, h) = (deck.width.0, deck.height.0);
    let margin_x = w / 16;
    let content_w = (w - margin_x * 2).max(914_400);

    for (idx, slide) in deck.slides.iter().enumerate() {
        let s_idx = if idx == 0 { 0 } else { sess.add_slide(1)? };

        if !slide.title.is_empty() {
            let _ = sess.add_preset_shape(
                s_idx,
                PresetId::RECT,
                Emu(margin_x),
                Emu(h / 16),
                Emu(content_w),
                Emu((h / 6).max(685_800)),
                None,
                Some(&slide.title),
            );
        }

        if !slide.bullets.is_empty() {
            let body_text = slide.bullets.join("\n");
            let _ = sess.add_preset_shape(
                s_idx,
                PresetId::RECT,
                Emu(margin_x),
                Emu(h / 4),
                Emu(content_w),
                Emu((h * 5 / 8).max(914_400)),
                None,
                Some(&body_text),
            );
        }

        for extra in &slide.extra_boxes {
            if extra.text.trim().is_empty() {
                continue;
            }
            let (x, y, cx, cy) =
                extra
                    .anchor_emu
                    .unwrap_or((Emu(margin_x), Emu(h / 3), Emu(content_w), Emu(h / 3)));
            let _ =
                sess.add_preset_shape(s_idx, PresetId::RECT, x, y, cx, cy, None, Some(&extra.text));
        }

        if !slide.notes.is_empty() {
            let _ = sess.set_notes_slide_text(s_idx, &slide.notes);
        }

        if let Some(ref tr) = slide.transition {
            let _ = sess.set_slide_transition_52(s_idx, tr, None);
        }
    }

    Ok(sess)
}

// ============================================================================
// MS-PPT Binary Writer (main document stream + Current User)
// ============================================================================

fn emit_rec(
    buf: &mut Vec<u8>,
    ver: u8,
    inst: u16,
    rec_type: u16,
    body: &[u8],
) -> Result<(), EngineError> {
    let len_u32 = u32::try_from(body.len()).map_err(|_| {
        EngineError::Opc(OpcError::LimitExceeded("legacy .ppt record exceeds 4 GiB"))
    })?;
    let header_word = (inst << 4) | u16::from(ver & 0x0F);
    buf.extend_from_slice(&header_word.to_le_bytes());
    buf.extend_from_slice(&rec_type.to_le_bytes());
    buf.extend_from_slice(&len_u32.to_le_bytes());
    buf.extend_from_slice(body);
    Ok(())
}

fn build_rec(ver: u8, inst: u16, rec_type: u16, body: &[u8]) -> Result<Vec<u8>, EngineError> {
    let mut out = Vec::with_capacity(body.len() + 8);
    emit_rec(&mut out, ver, inst, rec_type, body)?;
    Ok(out)
}

fn build_escher_text_shape(
    spid: u32,
    anchor_units: [i16; 4], // top, left, right, bottom
    placement_id: u32,
    placeholder_id: u8,
    text_type: u32,
    text: &str,
) -> Result<Vec<u8>, EngineError> {
    let mut sp = Vec::with_capacity(8);
    sp.extend_from_slice(&spid.to_le_bytes());
    sp.extend_from_slice(&0x0A00u32.to_le_bytes()); // fHaveAnchor | fHaveSpt
    let mut kids = build_rec(2, 1, ESCHER_SP, &sp)?;

    // OfficeArtFOPT sorted strictly by pid
    let props: [(u16, u32); 4] = [
        (0x0080, spid),
        (0x01BF, 0x0010_0000),
        (0x01FF, 0x0008_0000),
        (0x023F, 0x0002_0000),
    ];
    let mut opt = Vec::with_capacity(props.len() * 6);
    for (pid, val) in props {
        opt.extend_from_slice(&pid.to_le_bytes());
        opt.extend_from_slice(&val.to_le_bytes());
    }
    kids.extend(build_rec(3, props.len() as u16, ESCHER_OPT, &opt)?);

    let mut anchor = Vec::with_capacity(8);
    for v in anchor_units {
        anchor.extend_from_slice(&v.to_le_bytes());
    }
    kids.extend(build_rec(0, 0, ESCHER_CLIENT_ANCHOR, &anchor)?);

    if placeholder_id != 0 {
        let mut oe = Vec::with_capacity(8);
        oe.extend_from_slice(&placement_id.to_le_bytes());
        oe.extend_from_slice(&[placeholder_id, 0, 0, 0]);
        let oe_rec = build_rec(0, 0, RT_OE_PLACEHOLDER, &oe)?;
        kids.extend(build_rec(0xF, 0, ESCHER_CLIENT_DATA, &oe_rec)?);
    }

    let mut tb = build_rec(0, 0, RT_TEXT_HEADER_ATOM, &text_type.to_le_bytes())?;
    let cr_text = text.replace('\n', "\r");
    tb.extend(build_rec(
        0,
        0,
        RT_TEXT_CHARS_ATOM,
        &encode_utf16le(&cr_text),
    )?);
    kids.extend(build_rec(0xF, 0, ESCHER_CLIENT_TEXTBOX, &tb)?);

    build_rec(0xF, 0, ESCHER_SP_CONTAINER, &kids)
}

fn build_background_sp(spid: u32) -> Result<Vec<u8>, EngineError> {
    let mut sp = Vec::with_capacity(8);
    sp.extend_from_slice(&spid.to_le_bytes());
    sp.extend_from_slice(&0x0C00u32.to_le_bytes()); // fBackground | fHaveSpt
    let mut kids = build_rec(2, 1, ESCHER_SP, &sp)?;
    let props: [(u16, u32); 6] = [
        (0x0181, 0x0800_0000),
        (0x0183, 0x0800_0005),
        (0x01BF, 0x0012_0012),
        (0x01FF, 0x0008_0000),
        (0x0304, 0x0000_0009),
        (0x033F, 0x0001_0001),
    ];
    let mut opt = Vec::with_capacity(props.len() * 6);
    for (pid, val) in props {
        opt.extend_from_slice(&pid.to_le_bytes());
        opt.extend_from_slice(&val.to_le_bytes());
    }
    kids.extend(build_rec(3, props.len() as u16, ESCHER_OPT, &opt)?);
    build_rec(0xF, 0, ESCHER_SP_CONTAINER, &kids)
}

fn build_color_scheme_record(colors: [RgbColor; 8]) -> Result<Vec<u8>, EngineError> {
    let mut body = Vec::with_capacity(32);
    for c in colors {
        body.extend_from_slice(&[c.r, c.g, c.b, 0x00]);
    }
    build_rec(0, 1, RT_COLOR_SCHEME, &body)
}

fn build_main_master_container(colors: [RgbColor; 8]) -> Result<Vec<u8>, EngineError> {
    let mut slide_atom = Vec::with_capacity(24);
    slide_atom.extend_from_slice(&1u32.to_le_bytes());
    slide_atom.extend_from_slice(&[1, 2, 7, 9, 8, 0, 0, 0]);
    slide_atom.extend_from_slice(&0u32.to_le_bytes());
    slide_atom.extend_from_slice(&0u32.to_le_bytes());
    slide_atom.extend_from_slice(&0u16.to_le_bytes());
    slide_atom.extend_from_slice(&0u16.to_le_bytes());

    let mut dg = Vec::with_capacity(8);
    dg.extend_from_slice(&2u32.to_le_bytes());
    dg.extend_from_slice(&1025u32.to_le_bytes());
    let mut dg_body = build_rec(0, 1, ESCHER_DG, &dg)?;

    let mut grp_sp = Vec::with_capacity(8);
    grp_sp.extend_from_slice(&1024u32.to_le_bytes());
    grp_sp.extend_from_slice(&0x0005u32.to_le_bytes());
    let mut grp_kids = build_rec(1, 0, ESCHER_SPGR, &[0u8; 16])?;
    grp_kids.extend(build_rec(2, 0, ESCHER_SP, &grp_sp)?);
    let patriarch = build_rec(0xF, 0, ESCHER_SP_CONTAINER, &grp_kids)?;
    dg_body.extend(build_rec(0xF, 0, ESCHER_SPGR_CONTAINER, &patriarch)?);
    dg_body.extend(build_background_sp(1025)?);

    let dg_container = build_rec(0xF, 0, ESCHER_DG_CONTAINER, &dg_body)?;
    let pp_drawing = build_rec(0xF, 0, RT_PP_DRAWING, &dg_container)?;

    let mut body = build_rec(2, 0, RT_SLIDE_ATOM, &slide_atom)?;
    body.extend(build_color_scheme_record(colors)?);
    body.extend(pp_drawing);
    build_rec(0xF, 0, RT_MAIN_MASTER, &body)
}

fn build_slide_container(
    drawing_id: u16,
    notes_id_ref: u32,
    colors: [RgbColor; 8],
    slide_w_units: i32,
    slide_h_units: i32,
    texts: &[(Option<u32>, [i16; 4], String)],
    transition: Option<&SlideTransition52Spec>,
) -> Result<Vec<u8>, EngineError> {
    let mut slide_atom = Vec::with_capacity(24);
    slide_atom.extend_from_slice(&1u32.to_le_bytes()); // geom: title + body
    slide_atom.extend_from_slice(&[13, 14, 0, 0, 0, 0, 0, 0]);
    slide_atom.extend_from_slice(&0x8000_0000u32.to_le_bytes()); // masterIdRef
    slide_atom.extend_from_slice(&notes_id_ref.to_le_bytes());
    slide_atom.extend_from_slice(&7u16.to_le_bytes()); // fMasterObjects | fMasterScheme | fMasterBackground
    slide_atom.extend_from_slice(&0u16.to_le_bytes());

    let spid_base = (u32::from(drawing_id)) * 1024;
    let mut spgr_children = Vec::new();
    let mut grp_sp = Vec::with_capacity(8);
    grp_sp.extend_from_slice(&spid_base.to_le_bytes());
    grp_sp.extend_from_slice(&0x0005u32.to_le_bytes());
    let mut grp_kids = build_rec(1, 0, ESCHER_SPGR, &[0u8; 16])?;
    grp_kids.extend(build_rec(2, 0, ESCHER_SP, &grp_sp)?);
    spgr_children.extend(build_rec(0xF, 0, ESCHER_SP_CONTAINER, &grp_kids)?);

    let mut sp_count = 2u32; // patriarch + background
    let mut spid_cur = spid_base + 1;
    for (idx, (text_type, anchor, text)) in texts.iter().enumerate() {
        spid_cur += 1;
        sp_count += 1;
        let tt = text_type.unwrap_or(if idx == 0 { 0 } else { 1 });
        let ph = match tt {
            0 => 13,
            1 => 14,
            _ => 0,
        };
        let clamped_anchor = [
            anchor[0].clamp(0, slide_h_units.min(i16::MAX as i32) as i16),
            anchor[1].clamp(0, slide_w_units.min(i16::MAX as i32) as i16),
            anchor[2].clamp(1, slide_w_units.min(i16::MAX as i32) as i16),
            anchor[3].clamp(1, slide_h_units.min(i16::MAX as i32) as i16),
        ];
        spgr_children.extend(build_escher_text_shape(
            spid_cur,
            clamped_anchor,
            idx as u32,
            ph,
            tt,
            text,
        )?);
    }

    let mut dg = Vec::with_capacity(8);
    dg.extend_from_slice(&sp_count.to_le_bytes());
    dg.extend_from_slice(&spid_cur.to_le_bytes());
    let mut dg_body = build_rec(0, drawing_id, ESCHER_DG, &dg)?;
    dg_body.extend(build_rec(0xF, 0, ESCHER_SPGR_CONTAINER, &spgr_children)?);
    dg_body.extend(build_background_sp(spid_base + 1)?);

    let dg_container = build_rec(0xF, 0, ESCHER_DG_CONTAINER, &dg_body)?;
    let pp_drawing = build_rec(0xF, 0, RT_PP_DRAWING, &dg_container)?;

    let mut body = build_rec(2, 0, RT_SLIDE_ATOM, &slide_atom)?;
    body.extend(pp_drawing);
    body.extend(build_color_scheme_record(colors)?);
    if let Some(tr) = transition {
        if let Some((eff, dir, speed)) = map_52_to_ppt_transition(tr) {
            let mut info = [0u8; 16];
            let adv_ms = tr.advance_after_ms.unwrap_or(0) as i32;
            info[0..4].copy_from_slice(&adv_ms.to_le_bytes());
            info[8] = dir;
            info[9] = eff;
            let mut flags: u16 = 0x0004; // fEffect
            if tr.advance_on_click {
                flags |= 0x0001;
            }
            if tr.advance_after_ms.is_some() {
                flags |= 0x0400;
            }
            info[10..12].copy_from_slice(&flags.to_le_bytes());
            info[12] = speed;
            body.extend(build_rec(0, 0, RT_SLIDE_SHOW_SLIDE_INFO_ATOM, &info)?);
        }
    }
    build_rec(0xF, 0, RT_SLIDE, &body)
}

fn build_notes_container(
    drawing_id: u16,
    slide_id_ref: u32,
    notes_text: &str,
) -> Result<Vec<u8>, EngineError> {
    let mut notes_atom = Vec::with_capacity(8);
    notes_atom.extend_from_slice(&slide_id_ref.to_le_bytes());
    notes_atom.extend_from_slice(&7u16.to_le_bytes());
    notes_atom.extend_from_slice(&0u16.to_le_bytes());

    let spid_base = (u32::from(drawing_id)) * 1024;
    let mut grp_sp = Vec::with_capacity(8);
    grp_sp.extend_from_slice(&spid_base.to_le_bytes());
    grp_sp.extend_from_slice(&0x0005u32.to_le_bytes());
    let mut grp_kids = build_rec(1, 0, ESCHER_SPGR, &[0u8; 16])?;
    grp_kids.extend(build_rec(2, 0, ESCHER_SP, &grp_sp)?);
    let mut spgr_children = build_rec(0xF, 0, ESCHER_SP_CONTAINER, &grp_kids)?;
    spgr_children.extend(build_escher_text_shape(
        spid_base + 2,
        [2800, 360, 4000, 5200],
        0,
        12,
        2,
        notes_text,
    )?);

    let mut dg = Vec::with_capacity(8);
    dg.extend_from_slice(&2u32.to_le_bytes());
    dg.extend_from_slice(&(spid_base + 2).to_le_bytes());
    let mut dg_body = build_rec(0, drawing_id, ESCHER_DG, &dg)?;
    dg_body.extend(build_rec(0xF, 0, ESCHER_SPGR_CONTAINER, &spgr_children)?);

    let pp_drawing = build_rec(
        0xF,
        0,
        RT_PP_DRAWING,
        &build_rec(0xF, 0, ESCHER_DG_CONTAINER, &dg_body)?,
    )?;

    let mut body = build_rec(1, 0, RT_NOTES_ATOM, &notes_atom)?;
    body.extend(pp_drawing);
    build_rec(0xF, 0, RT_NOTES, &body)
}

fn build_current_user_stream(user_edit_offset: u32) -> Result<Vec<u8>, EngineError> {
    let user = b"pptx5";
    let mut body = Vec::with_capacity(24 + user.len() * 3);
    body.extend_from_slice(&20u32.to_le_bytes()); // size of fixed portion
    body.extend_from_slice(&CURRENT_USER_MAGIC_PLAIN.to_le_bytes());
    body.extend_from_slice(&user_edit_offset.to_le_bytes());
    body.extend_from_slice(&(user.len() as u16).to_le_bytes());
    body.extend_from_slice(&0x03F4u16.to_le_bytes()); // docFileVersion
    body.push(0x03); // majorVersion
    body.push(0x00); // minorVersion
    body.extend_from_slice(&0u16.to_le_bytes()); // unused
    body.extend_from_slice(user);
    body.extend_from_slice(&8u32.to_le_bytes()); // relVersion
    for &b in user {
        body.extend_from_slice(&u16::from(b).to_le_bytes());
    }
    build_rec(0, 0, RT_CURRENT_USER_ATOM, &body)
}

impl PresentationSession {
    /// Opens a legacy binary `.ppt` (MS-PPT 97–2003 OLE2/CFB) presentation with Fail-Closed
    /// bounds and lowers its slides, dimensions, theme colors, shapes, notes, and transitions
    /// into a live [`PresentationSession`].
    pub fn open_ppt(bytes: &[u8]) -> Result<Self, EngineError> {
        Self::open_ppt_with_options(bytes, &OpenOptions::default())
    }

    /// Opens a legacy binary `.ppt` presentation with explicit [`OpenOptions`] (e.g.,
    /// isolated host fonts and `SharedFontDb`).
    pub fn open_ppt_with_options(bytes: &[u8], options: &OpenOptions) -> Result<Self, EngineError> {
        if bytes.is_empty() {
            return Err(EngineError::MissingStructure("empty .ppt payload"));
        }
        if bytes.len() > MAX_PPT_BYTES {
            return Err(EngineError::Opc(OpcError::LimitExceeded(
                ".ppt file exceeds 64 MiB limit",
            )));
        }
        let cfb = CfbContainer::from_bytes(bytes, CfbLimits::default())?;
        let stream_name = ppt_document_stream_name();
        let doc_stream = cfb
            .get_stream(&stream_name)
            .ok_or(EngineError::MissingStructure(
                "CFB container missing MS-PPT document stream",
            ))?;
        let current_user = cfb.get_stream("Current User");
        let parsed = parse_ppt_streams(doc_stream, current_user)?;
        build_session_from_legacy_deck(parsed, options)
    }

    /// Exports this presentation to a standards-compliant MS-PPT (97–2003 binary `.ppt`)
    /// OLE2/CFB container containing slide dimensions, theme colors, slide text shapes,
    /// speaker notes, and transitions.
    pub fn export_ppt(&self) -> Result<Vec<u8>, EngineError> {
        let slide_count = self.slide_count();
        if slide_count > MAX_PPT_SLIDES {
            return Err(EngineError::Opc(OpcError::LimitExceeded(
                "slide count exceeds legacy .ppt limit",
            )));
        }

        let (w_emu, h_emu) = self.slide_dimensions();
        let w_units = emu_to_master_units(w_emu);
        let h_units = emu_to_master_units(h_emu);

        // Extract theme palette colors for the 8-slot MS-PPT ColorSchemeAtom.
        let colors: [RgbColor; 8] = self
            .export_thmx_bytes(0)
            .ok()
            .and_then(|b| crate::read_thmx_bytes(&b).ok())
            .map(|t| {
                [
                    t.colors_12[1], // lt1 (background)
                    t.colors_12[0], // dk1 (text and lines)
                    RgbColor {
                        r: 0x80,
                        g: 0x80,
                        b: 0x80,
                    }, // shadow
                    t.colors_12[2], // dk2 (title)
                    t.colors_12[3], // lt2 (fill)
                    t.colors_12[4], // accent1
                    t.colors_12[10], // hlink
                    t.colors_12[11], // folHlink
                ]
            })
            .unwrap_or([
                RgbColor::WHITE,
                RgbColor::BLACK,
                RgbColor {
                    r: 0x80,
                    g: 0x80,
                    b: 0x80,
                },
                RgbColor::BLACK,
                RgbColor {
                    r: 0xEE,
                    g: 0xEC,
                    b: 0xE1,
                },
                RgbColor {
                    r: 0x4F,
                    g: 0x81,
                    b: 0xBD,
                },
                RgbColor {
                    r: 0x00,
                    g: 0x00,
                    b: 0xFF,
                },
                RgbColor {
                    r: 0x80,
                    g: 0x00,
                    b: 0x80,
                },
            ]);

        struct ExportedSlide {
            texts: Vec<(Option<u32>, [i16; 4], String)>,
            notes: Option<String>,
            transition: Option<SlideTransition52Spec>,
        }

        let mut exported_slides = Vec::with_capacity(slide_count);
        for s_idx in 0..slide_count {
            let resolved = self.resolve_slide(s_idx)?;
            let mut texts = Vec::new();
            let mut shape_idx = 0usize;
            for node in &resolved.nodes {
                let Some(ref tl) = node.text_layout else {
                    continue;
                };
                let mut lines: Vec<String> = Vec::new();
                let mut last_y: Option<f64> = None;
                for span in &tl.svg_spans {
                    let t = span.text.trim_end_matches('\r');
                    if t.is_empty() {
                        continue;
                    }
                    let new_line = last_y
                        .map(|py| (span.y_emu - py).abs() > 10_000.0)
                        .unwrap_or(true);
                    if new_line || lines.is_empty() {
                        lines.push(t.to_string());
                    } else if let Some(last) = lines.last_mut() {
                        last.push_str(t);
                    }
                    last_y = Some(span.y_emu);
                }
                let joined = lines
                    .into_iter()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n");
                if joined.is_empty() {
                    continue;
                }
                let left = emu_to_master_units(Emu(node.world_aabb.min_x)).clamp(0, i16::MAX as i32)
                    as i16;
                let top = emu_to_master_units(Emu(node.world_aabb.min_y)).clamp(0, i16::MAX as i32)
                    as i16;
                let right = emu_to_master_units(Emu(node.world_aabb.max_x))
                    .clamp(1, i16::MAX as i32) as i16;
                let bottom = emu_to_master_units(Emu(node.world_aabb.max_y))
                    .clamp(1, i16::MAX as i32) as i16;
                let tt = if shape_idx == 0 {
                    Some(0u32) // title
                } else if shape_idx == 1 {
                    Some(1u32) // body
                } else {
                    Some(4u32) // other
                };
                shape_idx += 1;
                texts.push((tt, [top, left, right, bottom], joined));
            }
            let notes = self
                .notes_slide_text(s_idx)
                .filter(|n| !n.trim().is_empty());
            let tr = self
                .slide_transition_52(s_idx)
                .ok()
                .filter(|t| t.preset != TransitionPreset52::None);
            exported_slides.push(ExportedSlide {
                texts,
                notes,
                transition: tr,
            });
        }

        // Persist IDs: 1 = Document, 2 = MainMaster, 3..3+N = Slides, 3+N.. = Notes
        let master_pid: u32 = 2;
        let first_slide_pid: u32 = 3;
        let first_notes_pid: u32 = first_slide_pid + (exported_slides.len() as u32);
        let mut next_notes_pid = first_notes_pid;
        let mut slide_notes_map: Vec<Option<(u32, u32)>> =
            Vec::with_capacity(exported_slides.len());
        for (i, es) in exported_slides.iter().enumerate() {
            if es.notes.is_some() {
                let npid = next_notes_pid;
                next_notes_pid += 1;
                let nid = 0x0001_0000u32 + (i as u32);
                slide_notes_map.push(Some((npid, nid)));
            } else {
                slide_notes_map.push(None);
            }
        }

        // Build DocumentContainer children.
        let mut doc_atom = [0u8; 40];
        doc_atom[0..4].copy_from_slice(&w_units.to_le_bytes());
        doc_atom[4..8].copy_from_slice(&h_units.to_le_bytes());
        doc_atom[8..12].copy_from_slice(&4320i32.to_le_bytes()); // notes width
        doc_atom[12..16].copy_from_slice(&5760i32.to_le_bytes()); // notes height
        doc_atom[16..20].copy_from_slice(&1i32.to_le_bytes()); // zoom num
        doc_atom[20..24].copy_from_slice(&1i32.to_le_bytes()); // zoom den
        doc_atom[32..34].copy_from_slice(&1u16.to_le_bytes()); // firstSlideNum
        let mut doc_body = build_rec(1, 0, RT_DOCUMENT_ATOM, &doc_atom)?;

        // Environment with minimal FontCollection ("Arial")
        let mut font_entity = [0u8; 68];
        for (i, u) in "Arial".encode_utf16().enumerate() {
            font_entity[i * 2..i * 2 + 2].copy_from_slice(&u.to_le_bytes());
        }
        let font_coll = build_rec(
            0xF,
            0,
            RT_FONT_COLLECTION,
            &build_rec(0, 0, RT_FONT_ENTITY_ATOM, &font_entity)?,
        )?;
        doc_body.extend(build_rec(0xF, 0, RT_ENVIRONMENT, &font_coll)?);

        // DrawingGroup
        let total_drawings =
            (1 + exported_slides.len() + slide_notes_map.iter().flatten().count()) as u32;
        let mut fdgg = Vec::with_capacity(24);
        fdgg.extend_from_slice(&((total_drawings + 1) * 1024).to_le_bytes());
        fdgg.extend_from_slice(&(total_drawings + 1).to_le_bytes());
        fdgg.extend_from_slice(&(total_drawings * 4).to_le_bytes());
        fdgg.extend_from_slice(&total_drawings.to_le_bytes());
        let mut dgg_kids = build_rec(0, 0, ESCHER_FDGG, &fdgg)?;
        dgg_kids.extend(build_rec(0, 4, ESCHER_SPLIT_MENU_COLORS, &[0u8; 16])?);
        doc_body.extend(build_rec(
            0xF,
            0,
            RT_DRAWING_GROUP,
            &build_rec(0xF, 0, ESCHER_DGG_CONTAINER, &dgg_kids)?,
        )?);

        // Master SlideListWithText (instance = 1)
        let mut master_persist = [0u8; 20];
        master_persist[0..4].copy_from_slice(&master_pid.to_le_bytes());
        master_persist[12..16].copy_from_slice(&0x8000_0000u32.to_le_bytes());
        doc_body.extend(build_rec(
            0xF,
            1,
            RT_SLIDE_LIST_WITH_TEXT,
            &build_rec(0, 0, RT_SLIDE_PERSIST_ATOM, &master_persist)?,
        )?);

        // Slides SlideListWithText (instance = 0)
        if !exported_slides.is_empty() {
            let mut slwt_slides = Vec::new();
            for (i, es) in exported_slides.iter().enumerate() {
                let mut sp = [0u8; 20];
                let pid = first_slide_pid + (i as u32);
                let sid = 256u32 + (i as u32);
                sp[0..4].copy_from_slice(&pid.to_le_bytes());
                sp[4..8].copy_from_slice(&4u32.to_le_bytes()); // fNonOutlineData
                sp[8..12].copy_from_slice(&(es.texts.len() as u32).to_le_bytes());
                sp[12..16].copy_from_slice(&sid.to_le_bytes());
                slwt_slides.extend(build_rec(0, 0, RT_SLIDE_PERSIST_ATOM, &sp)?);
            }
            doc_body.extend(build_rec(0xF, 0, RT_SLIDE_LIST_WITH_TEXT, &slwt_slides)?);
        }

        // Notes SlideListWithText (instance = 2)
        let mut slwt_notes = Vec::new();
        for (npid, nid) in slide_notes_map.iter().flatten() {
            let mut np = [0u8; 20];
            np[0..4].copy_from_slice(&npid.to_le_bytes());
            np[12..16].copy_from_slice(&nid.to_le_bytes());
            slwt_notes.extend(build_rec(0, 0, RT_SLIDE_PERSIST_ATOM, &np)?);
        }
        if !slwt_notes.is_empty() {
            doc_body.extend(build_rec(0xF, 2, RT_SLIDE_LIST_WITH_TEXT, &slwt_notes)?);
        }

        doc_body.extend(build_rec(0, 0, RT_END_DOCUMENT, &[])?);
        let document_rec = build_rec(0xF, 0, RT_DOCUMENT, &doc_body)?;

        // Assemble the full presentation stream and record persist offsets.
        let mut stream = Vec::with_capacity(8192);
        let mut persist_offsets: Vec<(u32, u32)> = Vec::new();

        let doc_off = stream.len() as u32;
        persist_offsets.push((1, doc_off));
        stream.extend_from_slice(&document_rec);

        let master_off = stream.len() as u32;
        persist_offsets.push((master_pid, master_off));
        stream.extend_from_slice(&build_main_master_container(colors)?);

        let mut next_drawing_id: u16 = 2;
        for (i, es) in exported_slides.iter().enumerate() {
            let spid = first_slide_pid + (i as u32);
            let notes_ref = slide_notes_map[i].map(|(_, nid)| nid).unwrap_or(0);
            let soff = stream.len() as u32;
            persist_offsets.push((spid, soff));
            let srec = build_slide_container(
                next_drawing_id,
                notes_ref,
                colors,
                w_units,
                h_units,
                &es.texts,
                es.transition.as_ref(),
            )?;
            next_drawing_id = next_drawing_id.saturating_add(1);
            stream.extend_from_slice(&srec);
        }

        for (i, es) in exported_slides.iter().enumerate() {
            if let (Some((npid, _)), Some(ref notes_text)) = (slide_notes_map[i], &es.notes) {
                let noff = stream.len() as u32;
                persist_offsets.push((npid, noff));
                let sid = 256u32 + (i as u32);
                let nrec = build_notes_container(next_drawing_id, sid, notes_text)?;
                next_drawing_id = next_drawing_id.saturating_add(1);
                stream.extend_from_slice(&nrec);
            }
        }

        // PersistDirectoryAtom (chunked to <= 4000 contiguous IDs per header word).
        let persist_dir_off = stream.len() as u32;
        let mut pdir_body = Vec::new();
        let mut idx = 0usize;
        while idx < persist_offsets.len() {
            let chunk_end = (idx + 4000).min(persist_offsets.len());
            let base_id = persist_offsets[idx].0;
            let count = (chunk_end - idx) as u32;
            let hdr = (base_id & 0x000F_FFFF) | ((count & 0x0FFF) << 20);
            pdir_body.extend_from_slice(&hdr.to_le_bytes());
            for &(_, off) in &persist_offsets[idx..chunk_end] {
                pdir_body.extend_from_slice(&off.to_le_bytes());
            }
            idx = chunk_end;
        }
        emit_rec(&mut stream, 0, 0, RT_PERSIST_DIRECTORY_ATOM, &pdir_body)?;

        // UserEditAtom
        let user_edit_off = stream.len() as u32;
        let mut uedit = [0u8; 32];
        uedit[0..4].copy_from_slice(&256u32.to_le_bytes()); // lastSlideIdRef
        uedit[4..8].copy_from_slice(&0x0003_0000u32.to_le_bytes()); // version
        uedit[8..12].copy_from_slice(&0u32.to_le_bytes()); // offsetLastEdit
        uedit[12..16].copy_from_slice(&persist_dir_off.to_le_bytes());
        uedit[16..20].copy_from_slice(&1u32.to_le_bytes()); // docPersistIdRef
        uedit[20..24].copy_from_slice(&(persist_offsets.len() as u32 + 1).to_le_bytes());
        uedit[24..26].copy_from_slice(&1u16.to_le_bytes()); // lastView = slide view
        emit_rec(&mut stream, 0, 0, RT_USER_EDIT_ATOM, &uedit)?;

        let current_user = build_current_user_stream(user_edit_off)?;
        let doc_name = ppt_document_stream_name();
        Ok(CfbContainer::write_streams(&[
            ("Current User", &current_user),
            (doc_name.as_str(), &stream),
        ])?)
    }
}
