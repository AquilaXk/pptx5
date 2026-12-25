use crate::{
    mime_for_media_path, CompiledSceneNode, CompiledTable, Emu, EngineError, FillStyle,
    GradientKind, PresentationSession, RgbColor, SceneQuery, ShapeFlags, TransitionPreset52,
};
use pptx5_geom::{PathArena, SubpathShade};
use pptx5_layout::is_rtl_codepoint;
use pptx5_model::{PackedRgba, RunPropMask, TextAlign};
use pptx5_opc::OpcPackage;
use std::collections::BTreeMap;

/// Configuration options for OASIS OpenDocument Presentation (`.odp`) export.
#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub struct OdpExportOptions {
    pub include_hidden_slides: bool,
    pub include_speaker_notes: bool,
    pub rasterize_charts_dpi: f64,
}

impl Default for OdpExportOptions {
    fn default() -> Self {
        Self {
            include_hidden_slides: true,
            include_speaker_notes: true,
            rasterize_charts_dpi: 144.0,
        }
    }
}

impl OdpExportOptions {
    /// Controls whether hidden slides are included in the exported `.odp` archive.
    pub fn with_include_hidden_slides(mut self, yes: bool) -> Self {
        self.include_hidden_slides = yes;
        self
    }

    /// Controls whether speaker notes are included in the exported `.odp` archive.
    pub fn with_include_speaker_notes(mut self, yes: bool) -> Self {
        self.include_speaker_notes = yes;
        self
    }

    /// Sets the DPI used when rasterizing complex chart fallbacks (clamped to `36..=600`).
    pub fn with_rasterize_charts_dpi(mut self, dpi: f64) -> Self {
        self.rasterize_charts_dpi = dpi.clamp(36.0, 600.0);
        self
    }
}

fn xml_esc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn emu_to_cm(v: i64) -> f64 {
    (v as f64) / 360_000.0
}

fn transition_52_to_odf_smil(preset: TransitionPreset52) -> Option<(&'static str, &'static str)> {
    match preset {
        TransitionPreset52::None => None,
        TransitionPreset52::Cut => Some(("barWipe", "leftToRight")),
        TransitionPreset52::Fade | TransitionPreset52::Morph(_) | TransitionPreset52::Prestige => {
            Some(("fade", "crossfade"))
        }
        TransitionPreset52::FadeThroughBlack | TransitionPreset52::Reveal => {
            Some(("fade", "fadeOverColor"))
        }
        TransitionPreset52::Push | TransitionPreset52::Pan | TransitionPreset52::Conveyor => {
            Some(("pushWipe", "fromRight"))
        }
        TransitionPreset52::Wipe => Some(("barWipe", "leftToRight")),
        TransitionPreset52::Split | TransitionPreset52::Doors | TransitionPreset52::Curtains => {
            Some(("barnDoorWipe", "vertical"))
        }
        TransitionPreset52::ShapeCircle | TransitionPreset52::Zoom | TransitionPreset52::Ripple => {
            Some(("irisWipe", "circle"))
        }
        TransitionPreset52::ShapeDiamond => Some(("irisWipe", "diamond")),
        TransitionPreset52::Wheel | TransitionPreset52::Wedge | TransitionPreset52::Ferris => {
            Some(("pinWheelWipe", "fourBlade"))
        }
        TransitionPreset52::Checker
        | TransitionPreset52::Honeycomb
        | TransitionPreset52::Glitter => Some(("checkerBoardWipe", "across")),
        TransitionPreset52::Dissolve | TransitionPreset52::Fracture | TransitionPreset52::Shred => {
            Some(("dissolve", "default"))
        }
        _ => Some(("fade", "crossfade")),
    }
}

fn append_node_paragraphs_odf(
    node: &CompiledSceneNode,
    auto_styles: &mut String,
    pages_xml: &mut String,
    style_seq: &mut usize,
) {
    for para in &node.paragraphs {
        let mut plain_check = String::new();
        for r in &para.runs {
            plain_check.push_str(&r.text);
        }
        let has_rtl = plain_check.chars().any(is_rtl_codepoint);

        *style_seq += 1;
        let p_style = format!("P{}", *style_seq);
        let align_fo = match para.p_style.align {
            TextAlign::Left => "start",
            TextAlign::Center => "center",
            TextAlign::Right => "end",
            TextAlign::Justify | TextAlign::Distributed => "justify",
        };
        let wm_attr = if has_rtl {
            " style:writing-mode=\"rl-tb\""
        } else {
            ""
        };
        auto_styles.push_str(&format!(
            "<style:style style:name=\"{}\" style:family=\"paragraph\"><style:paragraph-properties fo:text-align=\"{}\"{}/></style:style>",
            p_style, align_fo, wm_attr
        ));

        pages_xml.push_str(&format!("<text:p text:style-name=\"{}\">", p_style));
        for run in &para.runs {
            if run.text.is_empty() {
                continue;
            }
            *style_seq += 1;
            let t_style = format!("T{}", *style_seq);
            let mut t_props = String::new();
            if run.style.font_size_hundredths_pt > 0 {
                let sz_100 = run.style.font_size_hundredths_pt;
                t_props.push_str(&format!(
                    " fo:font-size=\"{:.1}pt\"",
                    (sz_100 as f64) / 100.0
                ));
            }
            if run.style.mask.has(RunPropMask::BOLD) && run.style.bold {
                t_props.push_str(" fo:font-weight=\"bold\"");
            }
            if run.style.mask.has(RunPropMask::ITALIC) && run.style.italic {
                t_props.push_str(" fo:font-style=\"italic\"");
            }
            if let Some(c) = run.style.color {
                t_props.push_str(&format!(" fo:color=\"{}\"", c.to_css_hex()));
            }
            if let Some(ref fam) = run.style.latin_font {
                if !fam.is_empty() {
                    t_props.push_str(&format!(" style:font-name=\"{}\"", xml_esc(fam)));
                }
            }
            auto_styles.push_str(&format!(
                "<style:style style:name=\"{}\" style:family=\"text\"><style:text-properties{}/></style:style>",
                t_style, t_props
            ));
            let span_markup = format!(
                "<text:span text:style-name=\"{}\">{}</text:span>",
                t_style,
                xml_esc(&run.text)
            );
            if let Some(ref url) = run.style.hyperlink_action {
                if !url.is_empty() {
                    pages_xml.push_str(&format!(
                        "<text:a xlink:type=\"simple\" xlink:href=\"{}\">{}</text:a>",
                        xml_esc(url),
                        span_markup
                    ));
                    continue;
                }
            }
            pages_xml.push_str(&span_markup);
        }
        pages_xml.push_str("</text:p>");
    }
}

fn emit_odf_table_frame(
    node: &CompiledSceneNode,
    tbl: &CompiledTable,
    auto_styles: &mut String,
    pages_xml: &mut String,
    style_seq: &mut usize,
) {
    let x_cm = emu_to_cm(node.world_aabb.min_x).max(0.0);
    let y_cm = emu_to_cm(node.world_aabb.min_y).max(0.0);
    let w_cm = emu_to_cm((node.world_aabb.max_x - node.world_aabb.min_x).max(36_000));
    let h_cm = emu_to_cm((node.world_aabb.max_y - node.world_aabb.min_y).max(36_000));

    pages_xml.push_str(&format!(
        "<draw:frame draw:name=\"{}\" svg:x=\"{:.4}cm\" svg:y=\"{:.4}cm\" svg:width=\"{:.4}cm\" svg:height=\"{:.4}cm\"><table:table table:name=\"Table_{}\">",
        xml_esc(&node.name),
        x_cm,
        y_cm,
        w_cm,
        h_cm,
        node.id
    ));

    for ci in 0..tbl.cols {
        let x0 = tbl.col_x_offsets.get(ci).copied().unwrap_or(0);
        let x1 = tbl
            .col_x_offsets
            .get(ci + 1)
            .copied()
            .unwrap_or(tbl.total_w_emu);
        *style_seq += 1;
        let col_style = format!("TCOL{}", *style_seq);
        auto_styles.push_str(&format!(
            "<style:style style:name=\"{}\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"{:.4}cm\"/></style:style>",
            col_style,
            emu_to_cm((x1 - x0).max(36_000))
        ));
        pages_xml.push_str(&format!(
            "<table:table-column table:style-name=\"{}\"/>",
            col_style
        ));
    }

    let mut cell_map: BTreeMap<(u16, u16), &crate::CompiledTableCell> = BTreeMap::new();
    let mut covered: BTreeMap<(u16, u16), bool> = BTreeMap::new();
    for cell in &tbl.cells {
        cell_map.insert((cell.row, cell.col), cell);
        let rs = cell.row_span.max(1);
        let cs = cell.grid_span.max(1);
        for dr in 0..rs {
            for dc in 0..cs {
                if dr > 0 || dc > 0 {
                    covered.insert((cell.row + dr, cell.col + dc), true);
                }
            }
        }
    }

    for ri in 0..tbl.rows {
        let y0 = tbl.row_y_offsets.get(ri).copied().unwrap_or(0);
        let y1 = tbl
            .row_y_offsets
            .get(ri + 1)
            .copied()
            .unwrap_or(tbl.total_h_emu);
        *style_seq += 1;
        let row_style = format!("TROW{}", *style_seq);
        auto_styles.push_str(&format!(
            "<style:style style:name=\"{}\" style:family=\"table-row\"><style:table-row-properties style:min-row-height=\"{:.4}cm\"/></style:style>",
            row_style,
            emu_to_cm((y1 - y0).max(36_000))
        ));
        pages_xml.push_str(&format!(
            "<table:table-row table:style-name=\"{}\">",
            row_style
        ));

        for ci in 0..tbl.cols {
            let key = (ri as u16, ci as u16);
            if covered.contains_key(&key) {
                pages_xml.push_str("<table:covered-table-cell/>");
                continue;
            }
            if let Some(cell) = cell_map.get(&key) {
                *style_seq += 1;
                let tc_style = format!("TCELL{}", *style_seq);
                let bg_attr = match cell.fill {
                    FillStyle::Solid { color, alpha } if alpha > 0 => {
                        format!(" fo:background-color=\"{}\"", color.to_css_hex())
                    }
                    _ => String::new(),
                };
                auto_styles.push_str(&format!(
                    "<style:style style:name=\"{}\" style:family=\"table-cell\"><style:table-cell-properties fo:border=\"0.5pt solid #CBD5E1\"{}/></style:style>",
                    tc_style, bg_attr
                ));
                let mut span_attrs = String::new();
                if cell.grid_span > 1 {
                    span_attrs.push_str(&format!(
                        " table:number-columns-spanned=\"{}\"",
                        cell.grid_span
                    ));
                }
                if cell.row_span > 1 {
                    span_attrs
                        .push_str(&format!(" table:number-rows-spanned=\"{}\"", cell.row_span));
                }
                pages_xml.push_str(&format!(
                    "<table:table-cell table:style-name=\"{}\"{}>",
                    tc_style, span_attrs
                ));
                if let Some(ref tl) = cell.text_layout {
                    let mut buf = String::new();
                    for sp in &tl.svg_spans {
                        if !buf.is_empty() {
                            buf.push(' ');
                        }
                        buf.push_str(&sp.text);
                    }
                    if !buf.is_empty() {
                        pages_xml.push_str(&format!("<text:p>{}</text:p>", xml_esc(&buf)));
                    }
                }
                pages_xml.push_str("</table:table-cell>");
            } else {
                pages_xml.push_str("<table:table-cell/>");
            }
        }
        pages_xml.push_str("</table:table-row>");
    }

    pages_xml.push_str("</table:table></draw:frame>");
}

fn emit_odf_vector_shape(
    node: &CompiledSceneNode,
    arena: &PathArena,
    office_grad_styles: &mut String,
    auto_styles: &mut String,
    pages_xml: &mut String,
    style_seq: &mut usize,
) {
    let x_cm = emu_to_cm(node.world_aabb.min_x).max(0.0);
    let y_cm = emu_to_cm(node.world_aabb.min_y).max(0.0);
    let w_emu = (node.world_aabb.max_x - node.world_aabb.min_x).max(3_600);
    let h_emu = (node.world_aabb.max_y - node.world_aabb.min_y).max(3_600);
    let w_cm = emu_to_cm(w_emu);
    let h_cm = emu_to_cm(h_emu);

    *style_seq += 1;
    let gr_name = format!("gr{}", *style_seq);
    let mut g_props = String::new();
    match node.fill {
        FillStyle::Solid { color, alpha } if alpha > 0 => {
            g_props.push_str(&format!(
                " draw:fill=\"solid\" draw:fill-color=\"{}\" draw:opacity=\"{:.0}%\"",
                color.to_css_hex(),
                ((alpha as f64) / 255.0) * 100.0
            ));
        }
        FillStyle::Gradient {
            ref stops,
            ref kind,
        } if !stops.is_empty() => {
            *style_seq += 1;
            let grad_name = format!("Grad_{}", *style_seq);
            let first_c = stops.first().map(|s| s.color).unwrap_or(RgbColor::WHITE);
            let last_c = stops.last().map(|s| s.color).unwrap_or(RgbColor::BLACK);
            let (odf_style, angle_tenths) = match *kind {
                GradientKind::Linear { angle_60k, .. }
                | GradientKind::TiledLinear { angle_60k, .. } => {
                    let deg = ((angle_60k as f64) / 60_000.0).round() as i32;
                    ("linear", ((90 - deg).rem_euclid(360)) * 10)
                }
                _ => ("ellipsoid", 0),
            };
            office_grad_styles.push_str(&format!(
                "<draw:gradient draw:name=\"{}\" draw:style=\"{}\" draw:start-color=\"{}\" draw:end-color=\"{}\" draw:angle=\"{}\"/>",
                grad_name,
                odf_style,
                first_c.to_css_hex(),
                last_c.to_css_hex(),
                angle_tenths
            ));
            g_props.push_str(&format!(
                " draw:fill=\"gradient\" draw:fill-gradient-name=\"{}\"",
                grad_name
            ));
        }
        _ => {
            g_props.push_str(" draw:fill=\"none\"");
        }
    }

    match node.stroke {
        Some(ref st) if st.alpha > 0 && st.width.0 > 0 => {
            g_props.push_str(&format!(
                " draw:stroke=\"solid\" svg:stroke-color=\"{}\" svg:stroke-width=\"{:.4}cm\"",
                st.color.to_css_hex(),
                emu_to_cm(st.width.0)
            ));
        }
        _ => {
            g_props.push_str(" draw:stroke=\"none\"");
        }
    }
    auto_styles.push_str(&format!(
        "<style:style style:name=\"{}\" style:family=\"graphic\"><style:graphic-properties{}/></style:style>",
        gr_name, g_props
    ));

    if let Some(pref) = node.path_ref {
        let lw = node.local_size.0 .0.max(1);
        let lh = node.local_size.1 .0.max(1);
        let vb_scale = 10_000.0 / (lw.max(lh) as f64);
        let vb_w = ((lw as f64) * vb_scale).round().max(1.0) as i64;
        let vb_h = ((lh as f64) * vb_scale).round().max(1.0) as i64;
        let mut combined_d = String::new();
        for &span in arena.subpaths_of(pref) {
            if span.flags.shade() == SubpathShade::None && node.stroke.is_none() {
                continue;
            }
            let sub_d = arena.format_subpath_svg(span, vb_scale);
            if !sub_d.is_empty() {
                if !combined_d.is_empty() {
                    combined_d.push(' ');
                }
                combined_d.push_str(&sub_d);
            }
        }
        if !combined_d.is_empty() && node.preset_name != "rect" {
            pages_xml.push_str(&format!(
                "<draw:path draw:name=\"{}\" draw:style-name=\"{}\" svg:x=\"{:.4}cm\" svg:y=\"{:.4}cm\" svg:width=\"{:.4}cm\" svg:height=\"{:.4}cm\" svg:viewBox=\"0 0 {} {}\" svg:d=\"{}\">",
                xml_esc(&node.name),
                gr_name,
                x_cm,
                y_cm,
                w_cm,
                h_cm,
                vb_w,
                vb_h,
                combined_d
            ));
            append_node_paragraphs_odf(node, auto_styles, pages_xml, style_seq);
            pages_xml.push_str("</draw:path>");
            return;
        }
    }

    pages_xml.push_str(&format!(
        "<draw:frame draw:name=\"{}\" draw:style-name=\"{}\" svg:x=\"{:.4}cm\" svg:y=\"{:.4}cm\" svg:width=\"{:.4}cm\" svg:height=\"{:.4}cm\"><draw:text-box>",
        xml_esc(&node.name),
        gr_name,
        x_cm,
        y_cm,
        w_cm,
        h_cm
    ));
    append_node_paragraphs_odf(node, auto_styles, pages_xml, style_seq);
    pages_xml.push_str("</draw:text-box></draw:frame>");
}

impl PresentationSession {
    pub fn export_odp_bytes(&self) -> Result<Vec<u8>, EngineError> {
        self.export_odp_with_options(OdpExportOptions::default())
    }

    pub fn export_odp_with_options(&self, opts: OdpExportOptions) -> Result<Vec<u8>, EngineError> {
        let mut odp = OpcPackage::new_empty();
        odp.set_part_stored(
            "mimetype",
            b"application/vnd.oasis.opendocument.presentation".to_vec(),
        );

        let (sw, sh) = self.slide_dimensions();
        let w_cm = emu_to_cm(sw.0);
        let h_cm = emu_to_cm(sh.0);
        let props = self.core_properties();

        let meta_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:meta=\"urn:oasis:names:tc:opendocument:xmlns:meta:1.0\" office:version=\"1.2\"><office:meta><dc:title>{}</dc:title><dc:subject>{}</dc:subject><dc:creator>{}</dc:creator><dc:description>{}</dc:description><meta:keyword>{}</meta:keyword><meta:generator>pptx5</meta:generator></office:meta></office:document-meta>",
            xml_esc(&props.title),
            xml_esc(&props.subject),
            xml_esc(&props.creator),
            xml_esc(&props.description),
            xml_esc(&props.keywords),
        );
        odp.set_part("meta.xml", meta_xml.into_bytes());

        let mut office_grad_styles = String::new();
        let mut auto_styles = String::new();
        let mut pages_xml = String::new();
        let mut manifest_pics = String::new();
        let mut style_seq = 1usize;
        let mut pic_seq = 1usize;

        for s_idx in 0..self.slide_count() {
            if !opts.include_hidden_slides && self.is_slide_hidden(s_idx) {
                continue;
            }
            let ctx = self.get_cached_slide_context(s_idx)?;
            let out = self.execute_render_query(s_idx, &SceneQuery::full_render())?;
            let tr_52 = self.slide_transition_52(s_idx).unwrap_or_default();

            let dp_style = format!("dp{}", s_idx + 1);
            let mut dp_props = format!(
                " draw:fill=\"solid\" draw:fill-color=\"{}\"",
                ctx.background.to_css_hex()
            );
            if let Some((sm_type, sm_sub)) = transition_52_to_odf_smil(tr_52.preset) {
                dp_props.push_str(&format!(
                    " smil:type=\"{}\" smil:subtype=\"{}\" presentation:transition-speed=\"medium\"",
                    sm_type, sm_sub
                ));
            }
            auto_styles.push_str(&format!(
                "<style:style style:name=\"{}\" style:family=\"drawing-page\"><style:drawing-page-properties{}/></style:style>",
                dp_style, dp_props
            ));

            pages_xml.push_str(&format!(
                "<draw:page draw:name=\"Slide_{}\" draw:style-name=\"{}\" draw:master-page-name=\"Default\">",
                s_idx + 1,
                dp_style
            ));

            for node in &out.nodes {
                if node.flags.has(ShapeFlags::IS_TEMPLATE_BG) {
                    continue;
                }
                if let Some(ref tbl) = node.table {
                    emit_odf_table_frame(
                        node,
                        tbl,
                        &mut auto_styles,
                        &mut pages_xml,
                        &mut style_seq,
                    );
                    continue;
                }
                if node.chart.is_some() {
                    let x_cm = emu_to_cm(node.world_aabb.min_x).max(0.0);
                    let y_cm = emu_to_cm(node.world_aabb.min_y).max(0.0);
                    let cx_cm =
                        emu_to_cm((node.world_aabb.max_x - node.world_aabb.min_x).max(36_000));
                    let cy_cm =
                        emu_to_cm((node.world_aabb.max_y - node.world_aabb.min_y).max(36_000));
                    let single_svg = crate::svg_writer::render_compiled_scene_to_svg(
                        (
                            Emu((node.world_aabb.max_x - node.world_aabb.min_x).max(36_000)),
                            Emu((node.world_aabb.max_y - node.world_aabb.min_y).max(36_000)),
                        ),
                        RgbColor::WHITE,
                        std::slice::from_ref(node),
                        &out.arena,
                        &std::collections::HashMap::new(),
                    );
                    let chart_svg_path = format!("Pictures/chart_{}_{}.svg", s_idx + 1, pic_seq);
                    pic_seq += 1;
                    odp.set_part(&chart_svg_path, single_svg.into_bytes());
                    manifest_pics.push_str(&format!(
                        "<manifest:file-entry manifest:full-path=\"{}\" manifest:media-type=\"image/svg+xml\"/>",
                        chart_svg_path
                    ));
                    pages_xml.push_str(&format!(
                        "<draw:frame draw:name=\"{}\" svg:x=\"{:.4}cm\" svg:y=\"{:.4}cm\" svg:width=\"{:.4}cm\" svg:height=\"{:.4}cm\"><draw:image xlink:href=\"{}\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/></draw:frame>",
                        xml_esc(&node.name),
                        x_cm,
                        y_cm,
                        cx_cm,
                        cy_cm,
                        chart_svg_path
                    ));
                    let _ = PackedRgba::WHITE;
                    continue;
                }

                if let FillStyle::Blip(ref b) = node.fill {
                    if let Some((_, target_path)) = ctx.slide_rels.get(&b.rel_id) {
                        if let Some(img_bytes) = self.package.get_part(target_path) {
                            let x_cm = emu_to_cm(node.world_aabb.min_x).max(0.0);
                            let y_cm = emu_to_cm(node.world_aabb.min_y).max(0.0);
                            let cx_cm = emu_to_cm(
                                (node.world_aabb.max_x - node.world_aabb.min_x).max(3_600),
                            );
                            let cy_cm = emu_to_cm(
                                (node.world_aabb.max_y - node.world_aabb.min_y).max(3_600),
                            );
                            let ext = target_path.rsplit('.').next().unwrap_or("png");
                            let odp_pic_path = format!("Pictures/image{}.{}", pic_seq, ext);
                            pic_seq += 1;
                            let mime = mime_for_media_path(target_path);
                            odp.set_part(&odp_pic_path, img_bytes.to_vec());
                            manifest_pics.push_str(&format!(
                                "<manifest:file-entry manifest:full-path=\"{}\" manifest:media-type=\"{}\"/>",
                                odp_pic_path, mime
                            ));
                            pages_xml.push_str(&format!(
                                "<draw:frame draw:name=\"{}\" svg:x=\"{:.4}cm\" svg:y=\"{:.4}cm\" svg:width=\"{:.4}cm\" svg:height=\"{:.4}cm\"><draw:image xlink:href=\"{}\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/></draw:frame>",
                                xml_esc(&node.name),
                                x_cm,
                                y_cm,
                                cx_cm,
                                cy_cm,
                                odp_pic_path
                            ));
                            continue;
                        }
                    }
                }

                emit_odf_vector_shape(
                    node,
                    &out.arena,
                    &mut office_grad_styles,
                    &mut auto_styles,
                    &mut pages_xml,
                    &mut style_seq,
                );
            }

            if opts.include_speaker_notes {
                if let Some(notes_txt) = self.notes_slide_text(s_idx) {
                    if !notes_txt.trim().is_empty() {
                        pages_xml.push_str("<presentation:notes><draw:frame presentation:class=\"notes\" svg:x=\"2.0cm\" svg:y=\"14.0cm\" svg:width=\"17.0cm\" svg:height=\"11.0cm\"><draw:text-box>");
                        for line in notes_txt.lines() {
                            pages_xml.push_str(&format!("<text:p>{}</text:p>", xml_esc(line)));
                        }
                        pages_xml.push_str("</draw:text-box></draw:frame></presentation:notes>");
                    }
                }
            }

            pages_xml.push_str("</draw:page>");
        }

        let styles_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-styles xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" office:version=\"1.2\"><office:styles>{}</office:styles><office:automatic-styles><style:page-layout style:name=\"PM1\"><style:page-layout-properties fo:page-width=\"{:.4}cm\" fo:page-height=\"{:.4}cm\" style:print-orientation=\"landscape\"/></style:page-layout><style:style style:name=\"MPBG\" style:family=\"drawing-page\"/></office:automatic-styles><office:master-styles><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\" draw:style-name=\"MPBG\"/></office:master-styles></office:document-styles>",
            office_grad_styles, w_cm, h_cm
        );
        odp.set_part("styles.xml", styles_xml.into_bytes());

        let content_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" xmlns:presentation=\"urn:oasis:names:tc:opendocument:xmlns:presentation:1.0\" xmlns:smil=\"urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" office:version=\"1.2\"><office:automatic-styles>{}</office:automatic-styles><office:body><office:presentation>{}</office:presentation></office:body></office:document-content>",
            auto_styles, pages_xml
        );
        odp.set_part("content.xml", content_xml.into_bytes());

        let manifest_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"application/vnd.oasis.opendocument.presentation\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"meta.xml\" manifest:media-type=\"text/xml\"/>{}</manifest:manifest>",
            manifest_pics
        );
        odp.set_part("META-INF/manifest.xml", manifest_xml.into_bytes());

        Ok(odp.to_bytes()?)
    }
}
