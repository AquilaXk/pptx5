//! Phase 4 Bit-Packed DrawingML Table (`a:tbl`) Domain Model, 13-Region Table Style
//! Cascade (`ppt/tableStyles.xml` + 74 Built-In Office Style GUIDs), Cell Merge/Border
//! Bitmasks, and SmartArt (`dsp:drawing` + `dgm:dataModel`) Parsers.

use crate::{
    parse_fill_from_container, parse_leaf_shape, parse_paragraphs, parse_stroke_element,
    parse_xfrm, resolve_color_container, resolve_color_with_alpha, Angle60k, ArrowEndKind,
    DashPreset, Emu, FillStyle, NineLevelStyleSheet, ParagraphModel, PropMask, RawChartRef,
    RawGroupNode, RawSceneNode, RawShapeStyle, RgbColor, ShapeFlags, StrokeStyle, TextAnchor,
    TextBodyProps, TextVerticalMode, ThemePalette, Transform2D,
};
use pptx5_geom::PresetId;
use pptx5_xml::XmlElement;
use std::collections::{BTreeMap, HashMap};

/// Compact bitflags storing OOXML `a:tblPr` banding, header/total, and RTL toggles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct TableFlags(pub u16);

impl TableFlags {
    /// Highlight the first row with the table style header band.
    pub const FIRST_ROW: u16 = 1 << 0;
    /// Highlight the last row with the table style total band.
    pub const LAST_ROW: u16 = 1 << 1;
    /// Highlight the first column with the first-column style.
    pub const FIRST_COL: u16 = 1 << 2;
    /// Highlight the last column with the last-column style.
    pub const LAST_COL: u16 = 1 << 3;
    /// Alternate horizontal row banding fills.
    pub const BAND_ROW: u16 = 1 << 4;
    /// Alternate vertical column banding fills.
    pub const BAND_COL: u16 = 1 << 5;
    /// Lay out table columns right-to-left.
    pub const RTL: u16 = 1 << 6;

    /// Returns `true` if the specified flag bit is set.
    #[inline(always)]
    pub const fn has(self, bit: u16) -> bool {
        (self.0 & bit) != 0
    }

    /// Sets or clears the specified flag bit.
    #[inline(always)]
    pub fn set(&mut self, bit: u16, on: bool) {
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }
}

/// Compact bitflags storing table cell merge continuation and explicit override state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct CellFlags(pub u8);

impl CellFlags {
    /// Cell is a horizontal merge continuation (`hMerge="1"`).
    pub const H_MERGE: u8 = 1 << 0;
    /// Cell is a vertical merge continuation (`vMerge="1"`).
    pub const V_MERGE: u8 = 1 << 1;
    /// Cell specifies an explicit fill overriding table style fills.
    pub const EXPLICIT_FILL: u8 = 1 << 2;
    /// Cell specifies an explicit vertical text anchor.
    pub const EXPLICIT_ANCHOR: u8 = 1 << 3;
    /// Cell specifies an explicit vertical text orientation.
    pub const EXPLICIT_VERT: u8 = 1 << 4;
    /// Cell centers text vertically (`anchorCtr="1"`).
    pub const ANCHOR_CTR: u8 = 1 << 5;

    /// Returns `true` if the specified cell flag bit is set.
    #[inline(always)]
    pub const fn has(self, bit: u8) -> bool {
        (self.0 & bit) != 0
    }

    /// Sets or clears the specified cell flag bit.
    #[inline(always)]
    pub fn set(&mut self, bit: u8, on: bool) {
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }

    /// Returns `true` if this cell is covered by an earlier horizontal or vertical span.
    #[inline(always)]
    pub const fn is_merged_continuation(self) -> bool {
        (self.0 & (Self::H_MERGE | Self::V_MERGE)) != 0
    }
}

/// Bitmask indicating which of the 8 cell border slots are populated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct BorderMask(pub u8);

impl BorderMask {
    /// Left cell border slot (`a:lnL`).
    pub const LEFT: u8 = 1 << 0;
    /// Right cell border slot (`a:lnR`).
    pub const RIGHT: u8 = 1 << 1;
    /// Top cell border slot (`a:lnT`).
    pub const TOP: u8 = 1 << 2;
    /// Bottom cell border slot (`a:lnB`).
    pub const BOTTOM: u8 = 1 << 3;
    /// Inside horizontal border slot (`a:insideH`).
    pub const INSIDE_H: u8 = 1 << 4;
    /// Inside vertical border slot (`a:insideV`).
    pub const INSIDE_V: u8 = 1 << 5;
    /// Top-left to bottom-right diagonal border (`a:lnTlToBr`).
    pub const TL_TO_BR: u8 = 1 << 6;
    /// Bottom-left to top-right diagonal border (`a:lnBlToTr`).
    pub const BL_TO_TR: u8 = 1 << 7;

    /// Returns `true` if the specified cell flag bit is set.
    #[inline(always)]
    pub const fn has(self, bit: u8) -> bool {
        (self.0 & bit) != 0
    }

    /// Marks the given border slot bit as present.
    #[inline(always)]
    pub fn set(&mut self, bit: u8) {
        self.0 |= bit;
    }
}

/// Eight-slot border stroke container for a table cell or table style part.
#[derive(Debug, Clone, Default)]
pub struct BorderSet {
    pub present: BorderMask,
    pub active: BorderMask,
    pub left: StrokeStyle,
    pub right: StrokeStyle,
    pub top: StrokeStyle,
    pub bottom: StrokeStyle,
    pub inside_h: StrokeStyle,
    pub inside_v: StrokeStyle,
    pub tl_to_br: StrokeStyle,
    pub bl_to_tr: StrokeStyle,
}

impl BorderSet {
    /// Assigns an explicit stroke (or `noFill` `None`) to the border slot identified by `bit`.
    pub fn set_slot(&mut self, bit: u8, stroke: Option<StrokeStyle>) {
        self.present.set(bit);
        if let Some(st) = stroke {
            self.active.set(bit);
            match bit {
                BorderMask::LEFT => self.left = st,
                BorderMask::RIGHT => self.right = st,
                BorderMask::TOP => self.top = st,
                BorderMask::BOTTOM => self.bottom = st,
                BorderMask::INSIDE_H => self.inside_h = st,
                BorderMask::INSIDE_V => self.inside_v = st,
                BorderMask::TL_TO_BR => self.tl_to_br = st,
                BorderMask::BL_TO_TR => self.bl_to_tr = st,
                _ => {}
            }
        }
    }

    /// Returns the stroke assigned to `bit`, or `None` if that slot is unset.
    #[inline]
    pub fn get_slot(&self, bit: u8) -> Option<Option<StrokeStyle>> {
        if !self.present.has(bit) {
            return None;
        }
        if !self.active.has(bit) {
            return Some(None);
        }
        let st = match bit {
            BorderMask::LEFT => self.left,
            BorderMask::RIGHT => self.right,
            BorderMask::TOP => self.top,
            BorderMask::BOTTOM => self.bottom,
            BorderMask::INSIDE_H => self.inside_h,
            BorderMask::INSIDE_V => self.inside_v,
            BorderMask::TL_TO_BR => self.tl_to_br,
            BorderMask::BL_TO_TR => self.bl_to_tr,
            _ => return None,
        };
        Some(Some(st))
    }
}

/// Fill, border, and text styling rules for a single OOXML table style region.
#[derive(Debug, Clone, Default)]
pub struct TablePartStyle {
    pub fill: Option<FillStyle>,
    pub borders: BorderSet,
    pub text_color: Option<RgbColor>,
    pub font_family: Option<String>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
}

/// One of the 13 ECMA-376 table style regions (`wholeTbl`, bands, headers, corners).
#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableRegion {
    WholeTbl = 0,
    Band1H = 1,
    Band2H = 2,
    Band1V = 3,
    Band2V = 4,
    LastCol = 5,
    FirstCol = 6,
    LastRow = 7,
    FirstRow = 8,
    SeCell = 9,
    SwCell = 10,
    NeCell = 11,
    NwCell = 12,
}

/// Complete parsed `a:tblStyle` definition keyed by GUID.
#[derive(Debug, Clone, Default)]
pub struct TableStyleDef {
    pub style_id: String,
    pub table_bg: Option<FillStyle>,
    pub parts: [Option<TablePartStyle>; 13],
}

/// Parsed `ppt/tableStyles.xml` registry mapping style GUIDs to `TableStyleDef` entries.
#[derive(Debug, Clone, Default)]
pub struct RawTableStylesXml {
    pub default_style_id: Option<String>,
    pub styles: HashMap<String, XmlElement>,
}

impl RawTableStylesXml {
    /// Parses a `ppt/tableStyles.xml` root element into a style registry.
    pub fn from_xml(root: &XmlElement) -> Self {
        let default_style_id = root.attr("def").map(|s| s.trim().to_ascii_uppercase());
        let mut styles = HashMap::new();
        for ch in root.child_elements() {
            if ch.local_name() == "tblStyle" {
                if let Some(sid) = ch.attr("styleId") {
                    styles.insert(sid.trim().to_ascii_uppercase(), ch.clone());
                }
            }
        }
        Self {
            default_style_id,
            styles,
        }
    }

    /// Resolves a table style GUID from package `tableStyles.xml` or built-in Office presets.
    pub fn resolve_style(
        &self,
        requested_id: Option<&str>,
        theme: &ThemePalette,
        color_map: &BTreeMap<String, String>,
    ) -> TableStyleDef {
        let norm_id = requested_id
            .map(|s| s.trim().to_ascii_uppercase())
            .or_else(|| self.default_style_id.clone())
            .unwrap_or_else(|| "{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}".to_string());

        if let Some(el) = self.styles.get(&norm_id) {
            return parse_tbl_style_element(&norm_id, el, theme, color_map);
        }
        synthesize_builtin_office_table_style(&norm_id, theme, color_map)
    }
}

fn parse_style_border_slot(
    slot_el: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<StrokeStyle> {
    if let Some(ln) = slot_el.find_child("ln") {
        if ln.find_child("noFill").is_some() {
            return None;
        }
        return parse_stroke_element(ln, theme, color_map);
    }
    if let Some(ln_ref) = slot_el.find_child("lnRef") {
        let idx = ln_ref.attr_u32("idx").unwrap_or(0);
        if idx == 0 {
            return None;
        }
        if let Some((color, alpha)) = resolve_color_with_alpha(ln_ref, theme, color_map) {
            return Some(StrokeStyle {
                color,
                alpha,
                width: Emu(12_700 * (idx.min(3) as i64)),
                dash: DashPreset::Solid,
                head_end: ArrowEndKind::None,
                tail_end: ArrowEndKind::None,
            });
        }
    }
    None
}

fn parse_table_part_style(
    part_el: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> TablePartStyle {
    let mut out = TablePartStyle::default();
    if let Some(tx_st) = part_el.find_child("tcTxStyle") {
        if let Some(b) = tx_st.attr("b") {
            out.bold = Some(b == "on" || b == "1" || b == "true");
        }
        if let Some(i) = tx_st.attr("i") {
            out.italic = Some(i == "on" || i == "1" || i == "true");
        }
        out.text_color = resolve_color_container(tx_st, theme, color_map);
        if let Some(fref) = tx_st.find_child("fontRef") {
            out.font_family = match fref.attr("idx") {
                Some("major") => Some(theme.major_font.clone()),
                Some("minor") => Some(theme.minor_font.clone()),
                _ => None,
            };
            if out.text_color.is_none() {
                out.text_color = resolve_color_container(fref, theme, color_map);
            }
        }
    }

    if let Some(tc_st) = part_el.find_child("tcStyle") {
        if let Some(fill_wrap) = tc_st.find_child("fill") {
            out.fill = parse_fill_from_container(fill_wrap, theme, color_map);
        } else if let Some(fref) = tc_st.find_child("fillRef") {
            if fref.attr_u32("idx").unwrap_or(0) > 0 {
                if let Some((c, a)) = resolve_color_with_alpha(fref, theme, color_map) {
                    out.fill = Some(FillStyle::Solid { color: c, alpha: a });
                }
            } else {
                out.fill = Some(FillStyle::None);
            }
        }

        if let Some(bdr) = tc_st.find_child("tcBdr") {
            const SLOTS: [(&str, u8); 8] = [
                ("left", BorderMask::LEFT),
                ("right", BorderMask::RIGHT),
                ("top", BorderMask::TOP),
                ("bottom", BorderMask::BOTTOM),
                ("insideH", BorderMask::INSIDE_H),
                ("insideV", BorderMask::INSIDE_V),
                ("tl2br", BorderMask::TL_TO_BR),
                ("tr2bl", BorderMask::BL_TO_TR),
            ];
            for &(tag, bit) in &SLOTS {
                if let Some(s_el) = bdr.find_child(tag) {
                    if s_el.child_elements().next().is_some() {
                        let parsed = parse_style_border_slot(s_el, theme, color_map);
                        out.borders.set_slot(bit, parsed);
                    }
                }
            }
        }
    }
    out
}

/// Parses a single `a:tblStyle` element into a `TableStyleDef`.
pub fn parse_tbl_style_element(
    norm_id: &str,
    el: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> TableStyleDef {
    let mut def = TableStyleDef {
        style_id: norm_id.to_string(),
        table_bg: None,
        parts: Default::default(),
    };
    if let Some(bg) = el.find_child("tblBg") {
        if let Some(fill_wrap) = bg.find_child("fill") {
            def.table_bg = parse_fill_from_container(fill_wrap, theme, color_map);
        } else if let Some(fref) = bg.find_child("fillRef") {
            if fref.attr_u32("idx").unwrap_or(0) > 0 {
                if let Some((c, a)) = resolve_color_with_alpha(fref, theme, color_map) {
                    def.table_bg = Some(FillStyle::Solid { color: c, alpha: a });
                }
            }
        }
    }

    const REGION_TAGS: [(&str, TableRegion); 13] = [
        ("wholeTbl", TableRegion::WholeTbl),
        ("band1H", TableRegion::Band1H),
        ("band2H", TableRegion::Band2H),
        ("band1V", TableRegion::Band1V),
        ("band2V", TableRegion::Band2V),
        ("lastCol", TableRegion::LastCol),
        ("firstCol", TableRegion::FirstCol),
        ("lastRow", TableRegion::LastRow),
        ("firstRow", TableRegion::FirstRow),
        ("seCell", TableRegion::SeCell),
        ("swCell", TableRegion::SwCell),
        ("neCell", TableRegion::NeCell),
        ("nwCell", TableRegion::NwCell),
    ];

    for &(tag, reg) in &REGION_TAGS {
        if let Some(child) = el.find_child(tag) {
            def.parts[reg as usize] = Some(parse_table_part_style(child, theme, color_map));
        }
    }
    def
}

/// Synthesizes one of the 74 built-in Office theme table styles for a known GUID.
pub fn synthesize_builtin_office_table_style(
    guid: &str,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> TableStyleDef {
    crate::predefined_table_styles::synthesize_predefined_table_style(guid, theme, color_map)
}

/// Parsed OOXML table cell (`a:tc`) with text, spans, margins, fills, and borders.
#[derive(Debug, Clone)]
pub struct RawTableCell {
    pub grid_span: u16,
    pub row_span: u16,
    pub flags: CellFlags,
    pub mar_l: Emu,
    pub mar_r: Emu,
    pub mar_t: Emu,
    pub mar_b: Emu,
    pub anchor: TextAnchor,
    pub vert: TextVerticalMode,
    pub fill: Option<FillStyle>,
    pub borders: BorderSet,
    pub body_props: Option<TextBodyProps>,
    pub lst_style: Option<Box<NineLevelStyleSheet>>,
    pub paragraphs: Vec<ParagraphModel>,
}

/// Parsed OOXML table (`a:tbl`) with column widths, row heights, cells, and style GUID.
#[derive(Debug, Clone)]
pub struct RawTableNode {
    pub id: u32,
    pub name: String,
    pub flags: ShapeFlags,
    pub table_flags: TableFlags,
    pub xfrm: Transform2D,
    pub style_id: Option<String>,
    pub rows: usize,
    pub cols: usize,
    pub col_widths: Vec<Emu>,
    pub row_heights: Vec<Emu>,
    pub cells: Vec<RawTableCell>,
}

/// Reference to SmartArt diagram data, layout, and cached drawing relationship IDs.
#[derive(Debug, Clone)]
pub struct RawSmartArtRef {
    pub id: u32,
    pub name: String,
    pub flags: ShapeFlags,
    pub xfrm: Transform2D,
    pub dm_rel_id: Option<String>,
    pub lo_rel_id: Option<String>,
    pub cs_rel_id: Option<String>,
    pub drawing_rel_id: Option<String>,
}

/// Parses a `p:graphicFrame` element into a table, chart reference, SmartArt reference, or OLE fallback.
pub fn parse_graphic_frame(
    gf: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<RawSceneNode> {
    let nv = gf.find_child("nvGraphicFramePr")?;
    let c_nv = nv.find_child("cNvPr")?;
    let id = c_nv.attr_u32("id").unwrap_or(0);
    let name = c_nv.attr("name").unwrap_or("").to_string();

    let mut flags = ShapeFlags::default();
    if c_nv.attr_bool("hidden").unwrap_or(false) {
        flags.set(ShapeFlags::HIDDEN, true);
    }

    let xfrm = parse_xfrm(gf).unwrap_or_default();
    let g_data = gf.find_child("graphic")?.find_child("graphicData")?;
    let uri = g_data.attr("uri").unwrap_or("");

    if uri.ends_with("/table") || g_data.find_child("tbl").is_some() {
        let tbl = g_data.find_child("tbl")?;
        return parse_table_element(tbl, id, name, flags, xfrm, theme, color_map)
            .map(RawSceneNode::Table);
    }

    let uri_low = uri.to_ascii_lowercase();
    if uri_low.ends_with("/chart")
        || uri_low.contains("chartex")
        || g_data.find_child("chart").is_some()
        || g_data.find_child("chartEx").is_some()
    {
        if let Some(ch_el) = g_data
            .find_child("chart")
            .or_else(|| g_data.find_child("chartEx"))
        {
            if let Some(rid) = ch_el.attr("r:id").or_else(|| ch_el.attr("id")) {
                return Some(RawSceneNode::Chart(RawChartRef {
                    id,
                    name,
                    flags,
                    xfrm,
                    rel_id: rid.to_string(),
                }));
            }
        }
    }

    if uri.ends_with("/diagram") || g_data.find_child("relIds").is_some() {
        let rel_ids = g_data.find_child("relIds");
        let dm_rel_id = rel_ids
            .and_then(|r| r.attr("r:dm").or_else(|| r.attr("dm")))
            .map(|s| s.to_string());
        let lo_rel_id = rel_ids
            .and_then(|r| r.attr("r:lo").or_else(|| r.attr("lo")))
            .map(|s| s.to_string());
        let cs_rel_id = rel_ids
            .and_then(|r| r.attr("r:cs").or_else(|| r.attr("cs")))
            .map(|s| s.to_string());

        let mut drawing_rel_id = None;
        if let Some(ext_lst) = nv.find_child("nvPr").and_then(|np| np.find_child("extLst")) {
            for ext in ext_lst.child_elements() {
                if let Some(drw) = ext.find_child("drawing") {
                    drawing_rel_id = drw
                        .attr("r:id")
                        .or_else(|| drw.attr("id"))
                        .map(|s| s.to_string());
                }
            }
        }
        return Some(RawSceneNode::SmartArt(RawSmartArtRef {
            id,
            name,
            flags,
            xfrm,
            dm_rel_id,
            lo_rel_id,
            cs_rel_id,
            drawing_rel_id,
        }));
    }

    for child in g_data.effective_children() {
        if child.local_name() == "oleObj" {
            for sub in child.effective_children() {
                if sub.local_name() == "pic" {
                    if let Some(mut leaf) = crate::parse_leaf_shape(sub, theme, color_map) {
                        leaf.id = id;
                        if leaf.xfrm.is_none() {
                            leaf.xfrm = Some(xfrm);
                            leaf.prop_mask.set(crate::PropMask::XFRM);
                        }
                        return Some(RawSceneNode::leaf(leaf));
                    }
                }
            }
        }
    }

    None
}

fn parse_table_element(
    tbl: &XmlElement,
    id: u32,
    name: String,
    flags: ShapeFlags,
    mut xfrm: Transform2D,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<RawTableNode> {
    let mut table_flags = TableFlags::default();
    let mut style_id = None;

    if let Some(tpr) = tbl.find_child("tblPr") {
        table_flags.set(
            TableFlags::FIRST_ROW,
            tpr.attr_bool("firstRow").unwrap_or(false),
        );
        table_flags.set(
            TableFlags::LAST_ROW,
            tpr.attr_bool("lastRow").unwrap_or(false),
        );
        table_flags.set(
            TableFlags::FIRST_COL,
            tpr.attr_bool("firstCol").unwrap_or(false),
        );
        table_flags.set(
            TableFlags::LAST_COL,
            tpr.attr_bool("lastCol").unwrap_or(false),
        );
        table_flags.set(
            TableFlags::BAND_ROW,
            tpr.attr_bool("bandRow").unwrap_or(false),
        );
        table_flags.set(
            TableFlags::BAND_COL,
            tpr.attr_bool("bandCol").unwrap_or(false),
        );
        table_flags.set(TableFlags::RTL, tpr.attr_bool("rtl").unwrap_or(false));
        style_id = tpr
            .attr("tableStyleId")
            .map(|s| s.trim().to_string())
            .or_else(|| {
                tpr.find_child("tableStyleId")
                    .map(|e| e.text_content().trim().to_string())
            })
            .filter(|s| !s.is_empty());
    }

    let mut col_widths = Vec::new();
    if let Some(grid) = tbl.find_child("tblGrid") {
        for gc in grid.child_elements() {
            if gc.local_name() == "gridCol" {
                col_widths.push(Emu(gc.attr_i64("w").unwrap_or(914_400).max(12_700)));
            }
        }
    }

    let tr_elems: Vec<&XmlElement> = tbl
        .child_elements()
        .filter(|e| e.local_name() == "tr")
        .collect();
    if tr_elems.is_empty() {
        return None;
    }

    let max_tr_cols = tr_elems
        .iter()
        .map(|tr| {
            tr.child_elements()
                .filter(|e| e.local_name() == "tc")
                .count()
        })
        .max()
        .unwrap_or(0);
    if col_widths.is_empty() {
        if max_tr_cols == 0 {
            return None;
        }
        let even_w = (xfrm.cx.0.max(914_400)) / (max_tr_cols as i64);
        col_widths = vec![Emu(even_w.max(12_700)); max_tr_cols];
    } else if max_tr_cols > col_widths.len() {
        let pad_w = col_widths.last().copied().unwrap_or(Emu(914_400));
        col_widths.resize(max_tr_cols, pad_w);
    }

    let cols = col_widths.len();
    let rows = tr_elems.len();
    let mut row_heights = Vec::with_capacity(rows);
    let mut cells = Vec::with_capacity(rows * cols);

    for tr in &tr_elems {
        row_heights.push(Emu(tr.attr_i64("h").unwrap_or(370_840).max(0)));
        let mut row_cells = Vec::with_capacity(cols);
        for tc in tr.child_elements() {
            if tc.local_name() == "tc" && row_cells.len() < cols {
                row_cells.push(parse_table_cell(tc, theme, color_map));
            }
        }
        while row_cells.len() < cols {
            row_cells.push(empty_continuation_cell());
        }
        cells.extend(row_cells);
    }

    for r in 0..rows {
        for c in 0..cols {
            let idx = r * cols + c;
            if cells[idx].flags.is_merged_continuation() {
                continue;
            }
            let gs = (cells[idx].grid_span as usize).clamp(1, cols - c);
            let rs = (cells[idx].row_span as usize).clamp(1, rows - r);
            cells[idx].grid_span = gs as u16;
            cells[idx].row_span = rs as u16;
            for dr in 0..rs {
                for dc in 0..gs {
                    if dr == 0 && dc == 0 {
                        continue;
                    }
                    let cov = (r + dr) * cols + (c + dc);
                    if dc > 0 {
                        cells[cov].flags.set(CellFlags::H_MERGE, true);
                    }
                    if dr > 0 {
                        cells[cov].flags.set(CellFlags::V_MERGE, true);
                    }
                }
            }
        }
    }

    let grid_w_sum: i64 = col_widths.iter().map(|w| w.0).sum();
    let row_h_sum: i64 = row_heights.iter().map(|h| h.0.max(228_600)).sum();
    if grid_w_sum > 0 {
        xfrm.cx = Emu(grid_w_sum);
    }
    if row_h_sum > 0 {
        xfrm.cy = Emu(row_h_sum);
    }

    Some(RawTableNode {
        id,
        name,
        flags,
        table_flags,
        xfrm,
        style_id,
        rows,
        cols,
        col_widths,
        row_heights,
        cells,
    })
}

fn empty_continuation_cell() -> RawTableCell {
    let mut flags = CellFlags::default();
    flags.set(CellFlags::H_MERGE, true);
    RawTableCell {
        grid_span: 1,
        row_span: 1,
        flags,
        mar_l: Emu(91_440),
        mar_r: Emu(91_440),
        mar_t: Emu(45_720),
        mar_b: Emu(45_720),
        anchor: TextAnchor::Top,
        vert: TextVerticalMode::Horz,
        fill: None,
        borders: BorderSet::default(),
        body_props: None,
        lst_style: None,
        paragraphs: Vec::new(),
    }
}

fn parse_table_cell(
    tc: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> RawTableCell {
    let grid_span = tc.attr_u32("gridSpan").unwrap_or(1).max(1) as u16;
    let row_span = tc.attr_u32("rowSpan").unwrap_or(1).max(1) as u16;
    let mut flags = CellFlags::default();
    if tc.attr_bool("hMerge").unwrap_or(false) {
        flags.set(CellFlags::H_MERGE, true);
    }
    if tc.attr_bool("vMerge").unwrap_or(false) {
        flags.set(CellFlags::V_MERGE, true);
    }

    let mut mar_l = Emu(91_440);
    let mut mar_r = Emu(91_440);
    let mut mar_t = Emu(45_720);
    let mut mar_b = Emu(45_720);
    let mut anchor = TextAnchor::Top;
    let mut vert = TextVerticalMode::Horz;
    let mut fill = None;
    let mut borders = BorderSet::default();

    if let Some(tc_pr) = tc.find_child("tcPr") {
        if let Some(v) = tc_pr.attr_i64("marL") {
            mar_l = Emu(v.max(0));
        }
        if let Some(v) = tc_pr.attr_i64("marR") {
            mar_r = Emu(v.max(0));
        }
        if let Some(v) = tc_pr.attr_i64("marT") {
            mar_t = Emu(v.max(0));
        }
        if let Some(v) = tc_pr.attr_i64("marB") {
            mar_b = Emu(v.max(0));
        }
        if let Some(anc) = tc_pr.attr("anchor") {
            anchor = match anc {
                "ctr" => TextAnchor::Middle,
                "b" => TextAnchor::Bottom,
                _ => TextAnchor::Top,
            };
            flags.set(CellFlags::EXPLICIT_ANCHOR, true);
        }
        if tc_pr.attr_bool("anchorCtr").unwrap_or(false) {
            flags.set(CellFlags::ANCHOR_CTR, true);
        }
        if let Some(vt) = tc_pr.attr("vert") {
            vert = match vt {
                "vert" => TextVerticalMode::Vert90,
                "vert270" => TextVerticalMode::Vert270,
                "eaVert" => TextVerticalMode::EaVert,
                "wordArtVert" | "wordArtVertRtl" => TextVerticalMode::WordArtVert,
                _ => TextVerticalMode::Horz,
            };
            flags.set(CellFlags::EXPLICIT_VERT, true);
        }
        if let Some(parsed_fill) = parse_fill_from_container(tc_pr, theme, color_map) {
            fill = Some(parsed_fill);
            flags.set(CellFlags::EXPLICIT_FILL, true);
        }

        const CELL_BDRS: [(&str, u8); 6] = [
            ("lnL", BorderMask::LEFT),
            ("lnR", BorderMask::RIGHT),
            ("lnT", BorderMask::TOP),
            ("lnB", BorderMask::BOTTOM),
            ("lnTlToBr", BorderMask::TL_TO_BR),
            ("lnBlToTr", BorderMask::BL_TO_TR),
        ];
        for &(tag, bit) in &CELL_BDRS {
            if let Some(ln) = tc_pr.find_child(tag) {
                if ln.find_child("noFill").is_some() {
                    borders.set_slot(bit, None);
                } else if let Some(st) = parse_stroke_element(ln, theme, color_map) {
                    borders.set_slot(bit, Some(st));
                }
            }
        }
    }

    let mut body_props = None;
    let mut lst_style = None;
    let mut paragraphs = Vec::new();
    if let Some(tb) = tc.find_child("txBody") {
        let mut bp = TextBodyProps::from_xml(tb.find_child("bodyPr"));
        bp.l_ins = mar_l;
        bp.r_ins = mar_r;
        bp.t_ins = mar_t;
        bp.b_ins = mar_b;
        if flags.has(CellFlags::EXPLICIT_ANCHOR) {
            bp.anchor = anchor;
        }
        if flags.has(CellFlags::ANCHOR_CTR) {
            bp.anchor_ctr = true;
        }
        if flags.has(CellFlags::EXPLICIT_VERT) {
            bp.vert = vert;
        }
        body_props = Some(bp);
        if let Some(ls) = tb.find_child("lstStyle") {
            if ls.child_elements().next().is_some() {
                lst_style = Some(Box::new(NineLevelStyleSheet::from_style_container(
                    Some(ls),
                    theme,
                    color_map,
                )));
            }
        }
        paragraphs = parse_paragraphs(tb, theme, color_map);
    }

    RawTableCell {
        grid_span,
        row_span,
        flags,
        mar_l,
        mar_r,
        mar_t,
        mar_b,
        anchor,
        vert,
        fill,
        borders,
        body_props,
        lst_style,
        paragraphs,
    }
}

/// Parses a cached `ppt/diagrams/drawing*.xml` (`dsp:drawing`) into raw scene nodes.
pub fn parse_smartart_dsp_drawing(
    drawing_root: &XmlElement,
    gf_id: u32,
    gf_name: &str,
    gf_flags: ShapeFlags,
    gf_xfrm: Transform2D,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<RawGroupNode> {
    let sp_tree = if drawing_root.local_name() == "spTree" {
        drawing_root
    } else {
        drawing_root.find_child("spTree")?
    };

    let mut next_synthetic_id = gf_id.saturating_mul(1000).saturating_add(1);
    let children = parse_dsp_children(sp_tree, theme, color_map, &mut next_synthetic_id);
    if children.is_empty() {
        return None;
    }

    let mut max_ext_x = gf_xfrm.cx.0.max(1);
    let mut max_ext_y = gf_xfrm.cy.0.max(1);
    for ch in &children {
        if let RawSceneNode::Leaf(ref lf) = ch {
            if let Some(xf) = lf.xfrm {
                max_ext_x = max_ext_x.max(xf.x.0.saturating_add(xf.cx.0));
                max_ext_y = max_ext_y.max(xf.y.0.saturating_add(xf.cy.0));
            }
        }
    }
    let ch_cx = if max_ext_x <= (gf_xfrm.cx.0 as f64 * 1.08) as i64 {
        gf_xfrm.cx.0.max(1)
    } else {
        max_ext_x
    };
    let ch_cy = if max_ext_y <= (gf_xfrm.cy.0 as f64 * 1.08) as i64 {
        gf_xfrm.cy.0.max(1)
    } else {
        max_ext_y
    };

    let mut grp_flags = gf_flags;
    grp_flags.set(ShapeFlags::IS_GROUP, true);

    Some(RawGroupNode {
        id: gf_id,
        name: gf_name.to_string(),
        flags: grp_flags,
        xfrm: gf_xfrm,
        ch_off: (Emu(0), Emu(0)),
        ch_ext: (Emu(ch_cx), Emu(ch_cy)),
        group_fill: None,
        children,
    })
}

fn parse_dsp_children(
    container: &XmlElement,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
    next_id: &mut u32,
) -> Vec<RawSceneNode> {
    let mut out = Vec::new();
    for el in container.effective_children() {
        match el.local_name() {
            "sp" => {
                if let Some(mut leaf) = parse_leaf_shape(el, theme, color_map) {
                    if leaf.id == 0 {
                        leaf.id = *next_id;
                        *next_id = next_id.saturating_add(1);
                    }
                    let tx_xfrm = el.find_child("txXfrm").and_then(|tx| {
                        let off = tx.find_child("off")?;
                        let ext = tx.find_child("ext")?;
                        Some(Transform2D {
                            x: Emu(off.attr_i64("x")?),
                            y: Emu(off.attr_i64("y")?),
                            cx: Emu(ext.attr_i64("cx")?),
                            cy: Emu(ext.attr_i64("cy")?),
                            rot: Angle60k(tx.attr_i32("rot").unwrap_or(0)),
                            flip_h: tx.attr_bool("flipH").unwrap_or(false),
                            flip_v: tx.attr_bool("flipV").unwrap_or(false),
                        })
                    });

                    let separate_tx = match (leaf.xfrm, tx_xfrm) {
                        (Some(s_xf), Some(t_xf)) if !leaf.paragraphs.is_empty() => {
                            (s_xf.x.0 - t_xf.x.0).abs() > 12_700
                                || (s_xf.y.0 - t_xf.y.0).abs() > 12_700
                                || (s_xf.cx.0 - t_xf.cx.0).abs() > 12_700
                                || (s_xf.cy.0 - t_xf.cy.0).abs() > 12_700
                                || (s_xf.rot.0 - t_xf.rot.0).abs() > 60_000
                        }
                        _ => false,
                    };

                    if let Some(t_xf) = tx_xfrm.filter(|_| separate_tx) {
                        let paras = std::mem::take(&mut leaf.paragraphs);
                        let bp = leaf.body_props.take();
                        let ls = leaf.lst_style.take();
                        let sfc = leaf.style_font_color;
                        let sff = leaf.style_font_family.clone();
                        leaf.prop_mask.0 &= !PropMask::TEXT;
                        out.push(RawSceneNode::leaf(leaf));

                        let tid = *next_id;
                        *next_id = next_id.saturating_add(1);
                        let mut tmask = PropMask::default();
                        tmask.set(
                            PropMask::XFRM
                                | PropMask::GEOM
                                | PropMask::FILL
                                | PropMask::STROKE
                                | PropMask::TEXT,
                        );
                        let mut tflags = ShapeFlags::default();
                        tflags.set(ShapeFlags::NO_FILL | ShapeFlags::NO_STROKE, true);
                        out.push(RawSceneNode::leaf(RawShapeStyle {
                            id: tid,
                            name: "SmartArtText".to_string(),
                            prop_mask: tmask,
                            flags: tflags,
                            placeholder: None,
                            xfrm: Some(t_xf),
                            geom: Some(crate::GeometrySource::Preset {
                                preset: PresetId::RECT,
                                adjustments: Vec::new(),
                            }),
                            fill: Some(FillStyle::None),
                            stroke: None,
                            shadow: None,
                            extra_effects: crate::ExtraShapeEffects::default(),
                            style_font_color: sfc,
                            style_font_family: sff,
                            body_props: bp,
                            lst_style: ls,
                            paragraphs: paras,
                        }));
                    } else {
                        out.push(RawSceneNode::leaf(leaf));
                    }
                }
            }
            "grpSp" => {
                let sub = parse_dsp_children(el, theme, color_map, next_id);
                if !sub.is_empty() {
                    let gid = *next_id;
                    *next_id = next_id.saturating_add(1);
                    let mut xfrm = Transform2D::default();
                    let mut ch_off = (Emu(0), Emu(0));
                    let mut ch_ext = (Emu(1), Emu(1));
                    if let Some(xf) = el
                        .find_child("grpSpPr")
                        .and_then(|gp| gp.find_child("xfrm"))
                    {
                        if let (Some(off), Some(ext)) = (xf.find_child("off"), xf.find_child("ext"))
                        {
                            xfrm = Transform2D {
                                x: Emu(off.attr_i64("x").unwrap_or(0)),
                                y: Emu(off.attr_i64("y").unwrap_or(0)),
                                cx: Emu(ext.attr_i64("cx").unwrap_or(1)),
                                cy: Emu(ext.attr_i64("cy").unwrap_or(1)),
                                rot: Angle60k(xf.attr_i32("rot").unwrap_or(0)),
                                flip_h: xf.attr_bool("flipH").unwrap_or(false),
                                flip_v: xf.attr_bool("flipV").unwrap_or(false),
                            };
                        }
                        if let Some(co) = xf.find_child("chOff") {
                            ch_off = (
                                Emu(co.attr_i64("x").unwrap_or(0)),
                                Emu(co.attr_i64("y").unwrap_or(0)),
                            );
                        }
                        if let Some(ce) = xf.find_child("chExt") {
                            ch_ext = (
                                Emu(ce.attr_i64("cx").unwrap_or(xfrm.cx.0).max(1)),
                                Emu(ce.attr_i64("cy").unwrap_or(xfrm.cy.0).max(1)),
                            );
                        }
                    }
                    let mut gflags = ShapeFlags::default();
                    gflags.set(ShapeFlags::IS_GROUP, true);
                    out.push(RawSceneNode::Group(RawGroupNode {
                        id: gid,
                        name: "SmartArtSubGroup".to_string(),
                        flags: gflags,
                        xfrm,
                        ch_off,
                        ch_ext,
                        group_fill: None,
                        children: sub,
                    }));
                }
            }
            _ => {}
        }
    }
    out
}

/// Synthesizes fallback SmartArt diagram shapes directly from `dgm:dataModel` XML when cached drawing XML is absent.
pub fn synthesize_smartart_from_data_model(
    data_root: &XmlElement,
    gf_id: u32,
    gf_name: &str,
    gf_flags: ShapeFlags,
    gf_xfrm: Transform2D,
    theme: &ThemePalette,
    color_map: &BTreeMap<String, String>,
) -> Option<RawGroupNode> {
    let pt_lst = data_root.find_child("ptLst")?;
    let mut node_items: Vec<Vec<ParagraphModel>> = Vec::new();

    for pt in pt_lst.child_elements() {
        if pt.local_name() != "pt" {
            continue;
        }
        let ptype = pt.attr("type").unwrap_or("node");
        if matches!(ptype, "doc" | "parTrans" | "sibTrans" | "pres") {
            continue;
        }
        if let Some(t_el) = pt.find_child("t") {
            let paras = parse_paragraphs(t_el, theme, color_map);
            let has_text = paras
                .iter()
                .any(|p| p.runs.iter().any(|r| !r.text.trim().is_empty()));
            if has_text {
                node_items.push(paras);
            }
        }
    }

    if node_items.is_empty() {
        return None;
    }

    let count = node_items.len();
    let total_w = gf_xfrm.cx.0.max(914_400);
    let total_h = gf_xfrm.cy.0.max(457_200);
    let gap = (total_w / ((count as i64) * 7).max(4)).clamp(45_720, 381_000);
    let card_w =
        ((total_w - gap * ((count.saturating_sub(1)) as i64)) / (count as i64)).max(182_880);
    let card_h = ((total_h as f64) * 0.70).round() as i64;
    let card_y = (total_h - card_h) / 2;

    const ACCENTS: [&str; 6] = [
        "accent1", "accent2", "accent3", "accent4", "accent5", "accent6",
    ];
    let lt1 = theme
        .resolve_slot("lt1", color_map)
        .unwrap_or(RgbColor::WHITE);
    let mut children = Vec::with_capacity(count * 2);
    let mut synth_id = gf_id.saturating_mul(1000).saturating_add(1);

    for (idx, mut paras) in node_items.into_iter().enumerate() {
        let x = (idx as i64) * (card_w + gap);
        let fill_color = theme
            .resolve_slot(ACCENTS[idx % ACCENTS.len()], color_map)
            .unwrap_or(RgbColor {
                r: 68,
                g: 114,
                b: 196,
            });

        for p in &mut paras {
            p.p_style.align = crate::TextAlign::Center;
            p.p_style.p_mask.set(crate::ParaPropMask::ALIGN);
        }

        let bp = TextBodyProps {
            anchor: TextAnchor::Middle,
            ..Default::default()
        };

        let mut pmask = PropMask::default();
        pmask.set(
            PropMask::XFRM | PropMask::GEOM | PropMask::FILL | PropMask::STROKE | PropMask::TEXT,
        );

        children.push(RawSceneNode::leaf(RawShapeStyle {
            id: synth_id,
            name: format!("SmartArtNode {}", idx + 1),
            prop_mask: pmask,
            flags: ShapeFlags::default(),
            placeholder: None,
            xfrm: Some(Transform2D {
                x: Emu(x),
                y: Emu(card_y),
                cx: Emu(card_w),
                cy: Emu(card_h),
                rot: Angle60k(0),
                flip_h: false,
                flip_v: false,
            }),
            geom: Some(crate::GeometrySource::Preset {
                preset: PresetId::from_name_or_rect("roundRect"),
                adjustments: Vec::new(),
            }),
            fill: Some(FillStyle::solid_opaque(fill_color)),
            stroke: None,
            shadow: None,
            extra_effects: crate::ExtraShapeEffects::default(),
            style_font_color: Some(lt1),
            style_font_family: Some(theme.minor_font.clone()),
            body_props: Some(bp),
            lst_style: None,
            paragraphs: paras,
        }));
        synth_id += 1;

        if idx + 1 < count && gap >= 91_440 {
            let arrow_w = (gap * 3) / 4;
            let arrow_h = (card_h / 4).clamp(68_580, 274_320);
            let arrow_x = x + card_w + (gap - arrow_w) / 2;
            let arrow_y = card_y + (card_h - arrow_h) / 2;
            let mut amask = PropMask::default();
            amask.set(PropMask::XFRM | PropMask::GEOM | PropMask::FILL | PropMask::STROKE);
            children.push(RawSceneNode::leaf(RawShapeStyle {
                id: synth_id,
                name: format!("SmartArtArrow {}", idx + 1),
                prop_mask: amask,
                flags: ShapeFlags::default(),
                placeholder: None,
                xfrm: Some(Transform2D {
                    x: Emu(arrow_x),
                    y: Emu(arrow_y),
                    cx: Emu(arrow_w),
                    cy: Emu(arrow_h),
                    rot: Angle60k(0),
                    flip_h: false,
                    flip_v: false,
                }),
                geom: Some(crate::GeometrySource::Preset {
                    preset: PresetId::from_name_or_rect("rightArrow"),
                    adjustments: Vec::new(),
                }),
                fill: Some(FillStyle::solid_opaque(fill_color.apply_tint(55_000))),
                stroke: None,
                shadow: None,
                extra_effects: crate::ExtraShapeEffects::default(),
                style_font_color: None,
                style_font_family: None,
                body_props: None,
                lst_style: None,
                paragraphs: Vec::new(),
            }));
            synth_id += 1;
        }
    }

    let mut grp_flags = gf_flags;
    grp_flags.set(ShapeFlags::IS_GROUP, true);
    Some(RawGroupNode {
        id: gf_id,
        name: gf_name.to_string(),
        flags: grp_flags,
        xfrm: gf_xfrm,
        ch_off: (Emu(0), Emu(0)),
        ch_ext: (Emu(total_w), Emu(total_h)),
        group_fill: None,
        children,
    })
}
