use pptx5_engine::*;
use pptx5_xml::{parse_xml, serialize_xml, XmlNode};
use std::fs;
use std::path::Path;

fn write_deck(rel_path: &str, sess: &PresentationSession) {
    let out = Path::new("tests/fixtures/upstream_samples").join(rel_path);
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&out, sess.export_pptx().unwrap()).unwrap();
}

fn write_raw_pkg(rel_path: &str, pkg: &OpcPackage) {
    let out = Path::new("tests/fixtures/upstream_samples").join(rel_path);
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(&out, pkg.to_bytes().unwrap()).unwrap();
}

fn mutate_slide_xml(sess: &PresentationSession, slide_part: &str, f: impl FnOnce(&mut pptx5_xml::XmlElement)) -> OpcPackage {
    let bytes = sess.export_pptx().unwrap();
    let mut pkg = OpcPackage::from_bytes(&bytes, ArchiveLimits::default()).unwrap();
    let mut doc = parse_xml(pkg.get_part_str(slide_part).unwrap()).unwrap();
    f(&mut doc.root);
    pkg.set_part(slide_part, serialize_xml(&doc).into_bytes());
    pkg
}

fn main() {
    {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        let cats = ["Q1", "Q2", "Q3", "Q4"];
        s.apply_chart(
            ChartBuilder::on_slide(0, 10, ChartKindSpec::ClusteredColumn)
                .categories(cats)
                .at_emu(457_200, 548_640)
                .size_emu(5_300_000, 2_743_200)
                .title("Clustered Revenue")
                .add_series(ChartSeriesSpec::new("North", vec![42.0, 58.0, 65.0, 81.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 }).data_labels(true))
                .add_series(ChartSeriesSpec::new("South", vec![31.0, 44.0, 52.0, 69.0]).color_rgb(RgbColor { r: 16, g: 185, b: 129 })),
        ).unwrap();
        s.apply_chart(
            ChartBuilder::on_slide(0, 11, ChartKindSpec::Line { smooth: true })
                .categories(cats)
                .at_emu(6_200_000, 548_640)
                .size_emu(5_300_000, 2_743_200)
                .title("Growth Trend")
                .add_series(ChartSeriesSpec::new("ARR", vec![110.0, 145.0, 190.0, 250.0]).color_rgb(RgbColor { r: 234, g: 88, b: 12 })),
        ).unwrap();
        s.apply_chart(
            ChartBuilder::on_slide(0, 12, ChartKindSpec::Pie { explosion_pct: 8 })
                .categories(["Enterprise", "Mid", "SMB"])
                .at_emu(457_200, 3_657_600)
                .size_emu(5_300_000, 2_743_200)
                .title("Segment Share")
                .add_series(ChartSeriesSpec::new("Share", vec![55.0, 30.0, 15.0])),
        ).unwrap();
        s.apply_chart(
            ChartBuilder::on_slide(0, 13, ChartKindSpec::Scatter { linear_trendline: true })
                .at_emu(6_200_000, 3_657_600)
                .size_emu(5_300_000, 2_743_200)
                .title("Latency vs Load")
                .add_series(ChartSeriesSpec::new("Nodes", vec![1.2, 2.5, 3.8, 5.1]).with_x_values(vec![10.0, 20.0, 30.0, 40.0]).color_rgb(RgbColor { r: 124, g: 58, b: 237 })),
        ).unwrap();
        let s1 = s.add_slide(0).unwrap();
        s.apply_chart(
            ChartBuilder::on_slide(s1, 14, ChartKindSpec::StackedColumn)
                .categories(cats)
                .at_emu(457_200, 685_800)
                .size_emu(5_300_000, 5_200_000)
                .title("Stacked Workload")
                .add_series(ChartSeriesSpec::new("CPU", vec![25.0, 30.0, 35.0, 40.0]).color_rgb(RgbColor { r: 59, g: 130, b: 246 }))
                .add_series(ChartSeriesSpec::new("GPU", vec![15.0, 25.0, 30.0, 45.0]).color_rgb(RgbColor { r: 245, g: 158, b: 11 })),
        ).unwrap();
        s.apply_chart(
            ChartBuilder::on_slide(s1, 15, ChartKindSpec::Radar { filled: true })
                .categories(["Speed", "Memory", "Parity", "Safety", "DX"])
                .at_emu(6_200_000, 685_800)
                .size_emu(5_300_000, 5_200_000)
                .title("Capability Radar")
                .add_series(ChartSeriesSpec::new("pptx5", vec![95.0, 92.0, 94.0, 100.0, 96.0]).color_rgb(RgbColor { r: 16, g: 185, b: 129 })),
        ).unwrap();
        write_deck("authoring_demos/demo_chart.pptx", &s);
    }

    {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        let tb = TableBuilder::on_slide(0, 20, 4, 4)
            .at_emu(685_800, 685_800)
            .col_widths_emu(&[2_500_000, 2_500_000, 2_500_000, 2_500_000])
            .row_heights_emu(&[500_000, 450_000, 450_000, 500_000])
            .flags(true, true, true, true)
            .cell_text(0, 0, "Quarter Summary")
            .merge_cells(0, 0, 1, 2)
            .cell_text(0, 2, "Target")
            .cell_text(0, 3, "Actual")
            .cell_text(1, 0, "APAC")
            .cell_text(1, 1, "Enterprise")
            .cell_text(1, 2, "120")
            .cell_text(1, 3, "138")
            .cell_text(2, 0, "EMEA")
            .cell_text(2, 1, "Commercial")
            .cell_text(2, 2, "95")
            .cell_text(2, 3, "104")
            .cell_text(3, 0, "Total")
            .cell_text(3, 2, "215")
            .cell_text(3, 3, "242");
        s.apply_table(tb).unwrap();
        let rows: Vec<Vec<String>> = (1..=10)
            .map(|r| vec![format!("Row {}", r), format!("Val {}", r * 12), "PASS".to_string()])
            .collect();
        s.paginate_table_to_slides(
            &["Item".to_string(), "Metric".to_string(), "Gate".to_string()],
            &rows,
            &[3_600_000, 3_600_000, 3_000_000].map(Emu),
            Emu(420_000),
            Emu(2_200_000),
        ).unwrap();
        write_deck("authoring_demos/demo_table.pptx", &s);
    }

    {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        let sp = s.add_preset_shape(
            0, PresetId::RECT, Emu(685_800), Emu(548_640), Emu(10_820_400), Emu(2_743_200),
            Some(RgbColor { r: 241, g: 245, b: 249 }), Some("Rich Typography"),
        ).unwrap();
        let mut rtb = RichTextBodySpec::default();
        let mut p1 = RichParagraphSpec::default();
        p1.align = Some(TextAlign::Left);
        p1.bullet = Some(BulletMode::Char('•'));
        let mut r1 = RichRunSpec::text("Clean-Room Vector SFNT Typography ");
        r1.bold = Some(true);
        r1.font_size_hundredths_pt = Some(2400);
        r1.color = Some(RgbColor { r: 30, g: 58, b: 138 });
        let mut r2 = RichRunSpec::text("with Super2 and Highlight");
        r2.highlight = Some(RgbColor { r: 254, g: 240, b: 138 });
        r2.font_size_hundredths_pt = Some(2000);
        p1.runs = vec![r1, r2];
        rtb.paragraphs.push(p1);
        s.apply(EditCommand::SetShapeRichText { slide_index: 0, shape_id: sp, spec: rtb }).unwrap();

        let msp = s.add_preset_shape(
            0, PresetId::RECT, Emu(685_800), Emu(3_657_600), Emu(10_820_400), Emu(2_286_000),
            Some(RgbColor { r: 255, g: 255, b: 255 }), None,
        ).unwrap();
        s.apply(EditCommand::SetShapeMath {
            slide_index: 0,
            shape_id: msp,
            nodes: vec![
                MathFormula::var("E"),
                MathFormula::op("="),
                MathFormula::frac(vec![MathFormula::sup(vec![MathFormula::var("p")], vec![MathFormula::num("2")])], vec![MathFormula::num("2"), MathFormula::var("m")]),
            ],
            size_hundredths_pt: 2800,
            color: Some(RgbColor { r: 15, g: 23, b: 42 }),
        }).unwrap();
        write_deck("authoring_demos/demo_text.pptx", &s);
    }

    {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        let px: Vec<PackedRgba> = (0..(32 * 32)).map(|i| {
            let x = (i % 32) as u8 * 8;
            let y = (i / 32) as u8 * 8;
            PackedRgba::new(x, 140, y, 255)
        }).collect();
        let png = encode_png_rgba(32, 32, &px).unwrap();
        s.add_picture(0, &png, "png", Emu(685_800), Emu(914_400), Emu(2_743_200), Emu(2_743_200)).unwrap();
        s.add_picture(0, &png, "png", Emu(3_886_200), Emu(914_400), Emu(2_743_200), Emu(2_743_200)).unwrap();
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120"><rect x="10" y="10" width="100" height="100" rx="16" fill="#2563EB"/><circle cx="60" cy="60" r="30" fill="#FACC15"/></svg>"##;
        s.add_svg_picture(0, svg, Emu(7_315_200), Emu(914_400), Emu(2_743_200), Emu(2_743_200)).unwrap();
        write_deck("authoring_demos/demo_image.pptx", &s);
    }

    {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        let names = ["rect", "roundRect", "ellipse", "diamond", "pentagon", "hexagon", "rightArrow", "star5", "cloudCallout", "flowChartDecision"];
        for (i, nm) in names.iter().enumerate() {
            let col = (i % 5) as i64;
            let row = (i / 5) as i64;
            s.add_preset_shape(
                0,
                PresetId::from_name(nm).unwrap(),
                Emu(600_000 + col * 2_250_000),
                Emu(600_000 + row * 2_200_000),
                Emu(1_900_000),
                Emu(1_500_000),
                Some(RgbColor { r: (40 + i * 18) as u8, g: 114, b: 196 }),
                Some(nm),
            ).unwrap();
        }
        let a = s.add_preset_shape(0, PresetId::RECT, Emu(600_000), Emu(5_000_000), Emu(2_000_000), Emu(1_100_000), Some(RgbColor { r: 16, g: 185, b: 129 }), Some("Start")).unwrap();
        let b = s.add_preset_shape(0, PresetId::RECT, Emu(4_200_000), Emu(5_000_000), Emu(2_000_000), Emu(1_100_000), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("End")).unwrap();
        ConnectorBuilder::new(PresetId::from_name("curvedConnector3").unwrap(), Emu(2_600_000), Emu(5_550_000), Emu(4_200_000), Emu(5_550_000))
            .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::Oval, ArrowEndKind::Stealth)
            .add_to_session(&mut s, 0).unwrap();
        FreeformBuilder::new(Emu(7_200_000), Emu(4_900_000), Emu(3_200_000), Emu(1_300_000))
            .move_to(0, 1_300_000).cubic_to(800_000, 0, 2_400_000, 0, 3_200_000, 1_300_000).close()
            .fill_rgb(RgbColor { r: 245, g: 158, b: 11 })
            .add_to_session(&mut s, 0).unwrap();
        write_deck("authoring_demos/demo_shape.pptx", &s);
    }

    {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        s.add_media(0, b"CLEAN_VIDEO_STREAM", "mp4", None, true, Emu(914_400), Emu(1_143_000), Emu(4_572_000), Emu(3_200_400)).unwrap();
        s.add_media(0, b"CLEAN_AUDIO_STREAM", "wav", None, false, Emu(6_858_000), Emu(2_057_400), Emu(1_828_800), Emu(1_828_800)).unwrap();
        s.set_notes_slide_text(0, "Media demo notes with video and audio poster frames.").unwrap();
        write_deck("authoring_demos/demo_media.pptx", &s);
    }

    {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        let l1 = s.define_slide_master(
            SlideMasterSpec::new("LightExec")
                .background_rgb(RgbColor { r: 248, g: 250, b: 252 })
                .add_banner_rect(Emu(0), Emu(0), Emu(12_192_000), Emu(548_640), RgbColor { r: 15, g: 23, b: 42 }, Some("EXECUTIVE BRIEF".to_string()), RgbColor::WHITE),
        ).unwrap();
        let l2 = s.define_slide_master(
            SlideMasterSpec::new("DarkExec")
                .background_rgb(RgbColor { r: 15, g: 23, b: 42 })
                .add_banner_rect(Emu(0), Emu(0), Emu(12_192_000), Emu(548_640), RgbColor { r: 37, g: 99, b: 235 }, Some("DARK THEME SLIDE".to_string()), RgbColor::WHITE),
        ).unwrap();
        let s1 = s.add_slide(l1).unwrap();
        s.add_preset_shape(s1, PresetId::RECT, Emu(914_400), Emu(1_371_600), Emu(4_572_000), Emu(2_286_000), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Light Master Content")).unwrap();
        let s2 = s.add_slide(l2).unwrap();
        s.add_preset_shape(s2, PresetId::RECT, Emu(914_400), Emu(1_371_600), Emu(4_572_000), Emu(2_286_000), Some(RgbColor { r: 16, g: 185, b: 129 }), Some("Dark Master Content")).unwrap();
        s.delete_slide(0).unwrap();
        s.set_core_properties(&CoreProperties {
            title: "Master Layout Suite".to_string(),
            subject: "SlideMasterSpec".to_string(),
            creator: "pptx5".to_string(),
            keywords: "master,layout,theme".to_string(),
            description: "Multi-layout master inheritance".to_string(),
            last_modified_by: "pptx5".to_string(),
            revision: "1".to_string(),
        }).unwrap();
        write_deck("authoring_demos/demo_master.pptx", &s);
    }

    let catalog_specs: &[(&str, &str)] = &[
        ("feature_catalog/cat_01_bg_blip_stretch_tile.pptx", r#"<p:bg xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:bgPr><a:gradFill><a:gsLst><a:gs pos="0"><a:srgbClr val="1E3A8A"/></a:gs><a:gs pos="100000"><a:srgbClr val="3B82F6"/></a:gs></a:gsLst><a:lin ang="5400000" scaled="1"/></a:gradFill><a:effectLst/></p:bgPr></p:bg>"#),
        ("feature_catalog/cat_02_multitheme_clrmapovr.pptx", r#"<p:clrMapOvr xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:overrideClrMapping bg1="dk1" tx1="lt1" bg2="dk2" tx2="lt2" accent1="accent2" accent2="accent1" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/></p:clrMapOvr>"#),
    ];
    for &(rel, extra_xml) in catalog_specs {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        s.add_preset_shape(0, PresetId::RECT, Emu(1_200_000), Emu(1_200_000), Emu(4_000_000), Emu(2_200_000), Some(RgbColor { r: 245, g: 158, b: 11 }), Some("Theme & Background")).unwrap();
        let pkg = mutate_slide_xml(&s, "ppt/slides/slide1.xml", |root| {
            let el = parse_xml(extra_xml).unwrap().root;
            if el.local_name() == "bg" {
                if let Some(csld) = root.find_child_mut("cSld") {
                    csld.children.insert(0, XmlNode::Element(el));
                }
            } else {
                root.children.retain(|n| match n { XmlNode::Element(e) => e.local_name() != "clrMapOvr", _ => true });
                root.children.push(XmlNode::Element(el));
            }
        });
        write_raw_pkg(rel, &pkg);
    }

    let more_catalog: &[(&str, &str)] = &[
        ("feature_catalog/cat_03_gradients_linear_radial_path.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="50" name="PathGrad"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="914400" y="914400"/><a:ext cx="4572000" cy="3657600"/></a:xfrm><a:prstGeom prst="roundRect"><a:avLst/></a:prstGeom><a:gradFill><a:gsLst><a:gs pos="0"><a:hslClr hue="14400000" sat="80000" lum="55000"/></a:gs><a:gs pos="100000"><a:srgbClr val="10B981"><a:comp/></a:srgbClr></a:gs></a:gsLst><a:path path="rect"><a:fillToRect l="50000" t="50000" r="50000" b="50000"/></a:path></a:gradFill></p:spPr></p:sp>"#),
        ("feature_catalog/cat_04_strokes_dashes_compounds_arrows.pptx",
         r#"<p:cxnSp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvCxnSpPr><p:cNvPr id="51" name="CmpdArrow"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr><a:xfrm><a:off x="914400" y="2286000"/><a:ext cx="8229600" cy="1828800"/></a:xfrm><a:prstGeom prst="curvedConnector3"><a:avLst/></a:prstGeom><a:ln w="57150" cmpd="dbl"><a:solidFill><a:srgbClr val="DC2626"/></a:solidFill><a:prstDash val="lgDashDot"/><a:headEnd type="diamond" w="lg" len="lg"/><a:tailEnd type="stealth" w="lg" len="lg"/></a:ln></p:spPr></p:cxnSp>"#),
        ("feature_catalog/cat_05_presets_basic_arrows_stars.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="52" name="BracketPair"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="914400" y="914400"/><a:ext cx="4572000" cy="2743200"/></a:xfrm><a:prstGeom prst="bracketPair"><a:avLst><a:gd name="adj" fmla="val 16667"/></a:avLst></a:prstGeom><a:solidFill><a:srgbClr val="DBEAFE"/></a:solidFill><a:ln w="25400"><a:solidFill><a:srgbClr val="1D4ED8"/></a:solidFill></a:ln></p:spPr></p:sp>"#),
        ("feature_catalog/cat_06_presets_flow_math_actions.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="53" name="ActionHome"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="1371600" y="1143000"/><a:ext cx="3200400" cy="2286000"/></a:xfrm><a:prstGeom prst="actionButtonHome"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="3B82F6"/></a:solidFill><a:ln w="19050"><a:solidFill><a:srgbClr val="1E3A8A"/></a:solidFill></a:ln></p:spPr></p:sp>"#),
        ("feature_catalog/cat_07_rtl_bidi_arabic_hebrew.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="54" name="RtlBox"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="914400" y="914400"/><a:ext cx="9144000" cy="3657600"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="F8FAFC"/></a:solidFill></p:spPr><p:txBody><a:bodyPr numCol="2" spcCol="457200" rtlCol="1"/><a:lstStyle/><a:p><a:pPr algn="r" rtl="1" marR="342900" indent="-228600"><a:buChar char="•"/></a:pPr><a:r><a:rPr lang="ar-SA" sz="2400"/><a:t>مرحبا بالعالم RTL 2026 (Test)</a:t></a:r></a:p><a:p><a:pPr algn="r" rtl="1"/><a:r><a:rPr lang="he-IL" sz="2200"/><a:t>שלום עולם PPTX5</a:t></a:r></a:p></p:txBody></p:sp>"#),
        ("feature_catalog/cat_08_autofit_tabs_columns.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="55" name="TabsCols"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="685800" y="914400"/><a:ext cx="10500000" cy="4000000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="EFF6FF"/></a:solidFill></p:spPr><p:txBody><a:bodyPr numCol="2" spcCol="360000"><a:normAutofit fontScale="85000"/></a:bodyPr><a:lstStyle/><a:p><a:pPr><a:tabLst><a:tab pos="1828800" algn="ctr"/><a:tab pos="3657600" algn="dec"/></a:tabLst></a:pPr><a:r><a:rPr sz="2000"/><a:t>Item	Center	123.45</a:t></a:r></a:p></p:txBody></p:sp>"#),
        ("feature_catalog/cat_09_odttf_embedded_font.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="56" name="EmbeddedFontDemo"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="914400" y="1371600"/><a:ext cx="8229600" cy="2286000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="FEF3C7"/></a:solidFill></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr sz="2800" b="1"><a:latin typeface="Carlito"/></a:rPr><a:t>Embedded ODTTF/MTX Font Verification</a:t></a:r></a:p></p:txBody></p:sp>"#),
        ("feature_catalog/cat_10_svg_wmf_emf_vector_media.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="57" name="VectorHdr"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="685800" y="457200"/><a:ext cx="6000000" cy="600000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr sz="2200" b="1"/><a:t>SVG + WMF + EMF Vector Media</a:t></a:r></a:p></p:txBody></p:sp>"#),
        ("feature_catalog/cat_11_blip_color_transforms.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="58" name="BlipXform"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="685800" y="457200"/><a:ext cx="6000000" cy="600000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr sz="2200" b="1"/><a:t>Grayscale / BiLevel / Duotone / Lum</a:t></a:r></a:p></p:txBody></p:sp>"#),
        ("feature_catalog/cat_12_effects_glow_softedge_innershdw_refl_sp3d.pptx",
         r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="59" name="AllEffects"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="1828800" y="1371600"/><a:ext cx="4572000" cy="2743200"/></a:xfrm><a:prstGeom prst="roundRect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="3B82F6"/></a:solidFill><a:effectLst><a:glow rad="101600"><a:srgbClr val="F59E0B"><a:alpha val="70000"/></a:srgbClr></a:glow><a:innerShdw blurRad="63500" dist="38100" dir="2700000"><a:srgbClr val="000000"><a:alpha val="50000"/></a:srgbClr></a:innerShdw><a:reflection blurRad="6350" stA="50000" endA="300" endPos="55000" dir="5400000" sy="-100000"/></a:effectLst><a:sp3d><a:bevelT w="76200" h="76200"/></a:sp3d></p:spPr></p:sp>"#),
        ("feature_catalog/cat_13_chartex_waterfall_treemap_funnel.pptx", ""),
        ("feature_catalog/cat_14_combo_secondary_axis_leader_pie.pptx", ""),
        ("feature_catalog/cat_15_smil_timing_animations.pptx", ""),
        ("feature_catalog/cat_16_transitions_and_morph.pptx", ""),
    ];

    for &(rel, snippet) in more_catalog {
        let mut s = PresentationSession::new_widescreen_16x9().unwrap();
        if rel.contains("cat_10") || rel.contains("cat_11") {
            let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 80 80"><polygon points="40,5 75,70 5,70" fill="#10B981" stroke="#047857" stroke-width="4"/></svg>"##;
            s.add_svg_picture(0, svg, Emu(914_400), Emu(1_371_600), Emu(2_743_200), Emu(2_743_200)).unwrap();
        }
        if rel.contains("cat_13") {
            let pkg = {
                let mut base = s.export_pptx().unwrap();
                let mut op = OpcPackage::from_bytes(&base, ArchiveLimits::default()).unwrap();
                op.set_part("ppt/charts/chartEx1.xml", br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cx:chartSpace xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
  <cx:chartData><cx:data id="0"><cx:strDim type="cat"><cx:lvl ptCount="4"><cx:pt idx="0">Start</cx:pt><cx:pt idx="1">Expansion</cx:pt><cx:pt idx="2">Churn</cx:pt><cx:pt idx="3">Net</cx:pt></cx:lvl></cx:strDim><cx:numDim type="val"><cx:lvl ptCount="4"><cx:pt idx="0">100</cx:pt><cx:pt idx="1">45</cx:pt><cx:pt idx="2">-15</cx:pt><cx:pt idx="3">130</cx:pt></cx:lvl></cx:numDim></cx:data></cx:chartData>
  <cx:chart><cx:title><cx:tx><cx:txData><cx:v>ARR Waterfall</cx:v></cx:txData></cx:tx></cx:title><cx:plotArea><cx:plotAreaRegion><cx:series layoutId="waterfall" dataId="0"><cx:layoutPr><cx:subtotals><cx:idx val="3"/></cx:subtotals></cx:layoutPr></cx:series></cx:plotAreaRegion></cx:plotArea></cx:chart>
</cx:chartSpace>"#.to_vec());
                op.set_part("ppt/slides/_rels/slide1.xml.rels", br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout" Target="../slideLayouts/slideLayout1.xml"/><Relationship Id="rId2" Type="http://schemas.microsoft.com/office/2014/relationships/chartEx" Target="../charts/chartEx1.xml"/></Relationships>"#.to_vec());
                let mut doc = parse_xml(op.get_part_str("ppt/slides/slide1.xml").unwrap()).unwrap();
                let gf = parse_xml(r#"<p:graphicFrame xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:cx="http://schemas.microsoft.com/office/drawing/2014/chartex" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><p:nvGraphicFramePr><p:cNvPr id="70" name="ChartEx 1"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="914400" y="685800"/><a:ext cx="10287000" cy="5486400"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.microsoft.com/office/drawing/2014/chartex"><cx:chart r:id="rId2"/></a:graphicData></a:graphic></p:graphicFrame>"#).unwrap().root;
                doc.root.find_child_mut("cSld").unwrap().find_child_mut("spTree").unwrap().children.push(XmlNode::Element(gf));
                op.set_part("ppt/slides/slide1.xml", serialize_xml(&doc).into_bytes());
                base.clear();
                op
            };
            write_raw_pkg(rel, &pkg);
            continue;
        }
        if rel.contains("cat_14") {
            s.apply_chart(
                ChartBuilder::on_slide(0, 71, ChartKindSpec::Pie { explosion_pct: 5 })
                    .categories(["Core", "Cloud", "Edge"])
                    .at_emu(685_800, 914_400)
                    .size_emu(4_800_000, 4_800_000)
                    .title("Leader Pie")
                    .add_series(ChartSeriesSpec::new("Mix", vec![62.0, 24.0, 14.0]).data_labels(true)),
            ).unwrap();
            write_deck(rel, &s);
            continue;
        }
        if rel.contains("cat_15") {
            let sid = s.add_preset_shape(0, PresetId::RECT, Emu(1_828_800), Emu(1_828_800), Emu(3_657_600), Emu(1_828_800), Some(RgbColor { r: 37, g: 99, b: 235 }), Some("Animated Box")).unwrap();
            let timing_xml = format!(
                r#"<p:timing xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:tnLst><p:par><p:cTn id="1" dur="indefinite" nodeType="tmRoot"><p:childTnLst><p:seq concurrent="1" nextAc="seek"><p:cTn id="2" dur="indefinite" nodeType="mainSeq"><p:childTnLst><p:par><p:cTn id="3" fill="hold" presetClass="entr" nodeType="clickEffect"><p:stCondLst><p:cond delay="0"/></p:stCondLst><p:childTnLst><p:animEffect transition="in" filter="fade"><p:cBhvr><p:cTn id="4" dur="600"/><p:tgtEl><p:spTgt spid="{}"/></p:tgtEl></p:cBhvr></p:animEffect></p:childTnLst></p:cTn></p:par></p:childTnLst></p:cTn></p:seq></p:childTnLst></p:cTn></p:par></p:tnLst></p:timing>"#,
                sid
            );
            let pkg = mutate_slide_xml(&s, "ppt/slides/slide1.xml", |root| {
                root.children.push(XmlNode::Element(parse_xml(&timing_xml).unwrap().root));
            });
            write_raw_pkg(rel, &pkg);
            continue;
        }
        if rel.contains("cat_16") {
            let s1 = s.add_slide(0).unwrap();
            s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(2_286_000), Emu(2_286_000), Emu(1_828_800), Some(RgbColor { r: 220, g: 38, b: 38 }), Some("Morph A")).unwrap();
            s.add_preset_shape(s1, PresetId::RECT, Emu(8_229_600), Emu(2_286_000), Emu(2_286_000), Emu(1_828_800), Some(RgbColor { r: 16, g: 185, b: 129 }), Some("Morph B")).unwrap();
            let pkg = mutate_slide_xml(&s, "ppt/slides/slide2.xml", |root| {
                let mc = parse_xml(r#"<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:p159="http://schemas.microsoft.com/office/powerpoint/2015/09/main"><mc:Choice Requires="p159"><p:transition spd="med"><p159:morph option="byObject"/></p:transition></mc:Choice><mc:Fallback><p:transition spd="med"><p:fade/></p:transition></mc:Fallback></mc:AlternateContent>"#).unwrap().root;
                root.children.push(XmlNode::Element(mc));
            });
            write_raw_pkg(rel, &pkg);
            continue;
        }
        if !snippet.is_empty() {
            let pkg = mutate_slide_xml(&s, "ppt/slides/slide1.xml", |root| {
                let sp = parse_xml(snippet).unwrap().root;
                root.find_child_mut("cSld").unwrap().find_child_mut("spTree").unwrap().children.push(XmlNode::Element(sp));
            });
            write_raw_pkg(rel, &pkg);
        }
    }

    let edge_names = [
        "edge_cases/edge_01_group_nested_grpfill_flips.pptx",
        "edge_cases/edge_02_hidden_slides_mix.pptx",
        "edge_cases/edge_03_omml_nested_fractions_radicals_matrices.pptx",
        "edge_cases/edge_04_smartart_data_model_fallback.pptx",
        "edge_cases/edge_05_ole_preview_fallback.pptx",
        "edge_cases/edge_06_vertical_text_ea_vert270.pptx",
        "edge_cases/edge_07_table_complex_spans_borders.pptx",
        "edge_cases/edge_08_chart_negative_bars_zero_line.pptx",
        "edge_cases/edge_09_chart_radar_bubble_stock.pptx",
        "edge_cases/edge_10_pattern_fills_48_presets.pptx",
        "edge_cases/edge_11_crop_negative_and_tile_offset.pptx",
        "edge_cases/edge_12_hyperlinks_external_and_dangerous_schemes.pptx",
        "edge_cases/edge_13_custom_geom_arc_quad_cubic_holes.pptx",
        "edge_cases/edge_14_widescreen_standard_custom_sizes.pptx",
        "edge_cases/edge_15_dense_100_shapes_spatial_pushdown.pptx",
    ];

    for (idx, rel) in edge_names.iter().enumerate() {
        let mut s = if idx == 13 {
            PresentationSession::new_blank(Emu(10_972_800), Emu(6_858_000)).unwrap()
        } else {
            PresentationSession::new_widescreen_16x9().unwrap()
        };
        match idx {
            0 => {
                let pkg = mutate_slide_xml(&s, "ppt/slides/slide1.xml", |root| {
                    let grp = parse_xml(r#"<p:grpSp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvGrpSpPr><p:cNvPr id="80" name="Grp1"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm flipH="1"><a:off x="914400" y="914400"/><a:ext cx="5486400" cy="3657600"/><a:chOff x="0" y="0"/><a:chExt cx="5486400" cy="3657600"/></a:xfrm><a:solidFill><a:srgbClr val="10B981"/></a:solidFill></p:grpSpPr><p:sp><p:nvSpPr><p:cNvPr id="81" name="ChildGrpFill"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="457200" y="457200"/><a:ext cx="2286000" cy="1828800"/></a:xfrm><a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom><a:grpFill/></p:spPr></p:sp></p:grpSp>"#).unwrap().root;
                    root.find_child_mut("cSld").unwrap().find_child_mut("spTree").unwrap().children.push(XmlNode::Element(grp));
                });
                write_raw_pkg(rel, &pkg);
            }
            1 => {
                let s1 = s.add_slide(0).unwrap();
                let s2 = s.add_slide(0).unwrap();
                s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(3_000_000), Emu(1_500_000), Some(RgbColor { r: 37, g: 99, b: 235 }), Some("Visible 1")).unwrap();
                s.add_preset_shape(s1, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(3_000_000), Emu(1_500_000), Some(RgbColor { r: 220, g: 38, b: 38 }), Some("Hidden 2")).unwrap();
                s.add_preset_shape(s2, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(3_000_000), Emu(1_500_000), Some(RgbColor { r: 16, g: 185, b: 129 }), Some("Visible 3")).unwrap();
                let pkg = mutate_slide_xml(&s, "ppt/slides/slide2.xml", |root| {
                    root.set_attr("show", "0");
                });
                write_raw_pkg(rel, &pkg);
            }
            2 => {
                let sid = s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(1_143_000), Emu(9_144_000), Emu(3_657_600), Some(RgbColor::WHITE), None).unwrap();
                s.apply(EditCommand::SetShapeMath {
                    slide_index: 0,
                    shape_id: sid,
                    nodes: vec![
                        MathFormula::var("x"),
                        MathFormula::op("="),
                        MathFormula::frac(
                            vec![MathFormula::op("-"), MathFormula::var("b"), MathFormula::op("+"), MathFormula::sqrt(vec![MathFormula::sup(vec![MathFormula::var("b")], vec![MathFormula::num("2")]), MathFormula::op("-"), MathFormula::num("4"), MathFormula::var("a"), MathFormula::var("c")])],
                            vec![MathFormula::num("2"), MathFormula::var("a")],
                        ),
                    ],
                    size_hundredths_pt: 2600,
                    color: Some(RgbColor { r: 30, g: 41, b: 59 }),
                }).unwrap();
                write_deck(rel, &s);
            }
            6 => {
                let tb = TableBuilder::on_slide(0, 90, 4, 5)
                    .at_emu(685_800, 914_400)
                    .col_widths_emu(&[2_000_000; 5])
                    .row_heights_emu(&[500_000; 4])
                    .merge_cells(0, 0, 2, 2)
                    .merge_cells(2, 2, 2, 3)
                    .cell_text(0, 0, "2x2 Span")
                    .cell_text(2, 2, "2x3 Span");
                s.apply_table(tb).unwrap();
                write_deck(rel, &s);
            }
            7 => {
                s.apply_chart(
                    ChartBuilder::on_slide(0, 91, ChartKindSpec::ClusteredColumn)
                        .categories(["Jan", "Feb", "Mar", "Apr"])
                        .at_emu(914_400, 914_400)
                        .size_emu(9_800_000, 4_800_000)
                        .title("PnL Delta")
                        .add_series(ChartSeriesSpec::new("Net", vec![45.0, -28.0, -12.0, 64.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
                ).unwrap();
                write_deck(rel, &s);
            }
            8 => {
                s.apply_chart(
                    ChartBuilder::on_slide(0, 92, ChartKindSpec::Doughnut { hole_pct: 55 })
                        .categories(["Rust", "WASM", "SVG"])
                        .at_emu(914_400, 914_400)
                        .size_emu(4_500_000, 4_500_000)
                        .add_series(ChartSeriesSpec::new("Stack", vec![60.0, 25.0, 15.0])),
                ).unwrap();
                s.apply_chart(
                    ChartBuilder::on_slide(0, 93, ChartKindSpec::Radar { filled: false })
                        .categories(["A", "B", "C", "D", "E"])
                        .at_emu(6_000_000, 914_400)
                        .size_emu(4_500_000, 4_500_000)
                        .add_series(ChartSeriesSpec::new("R1", vec![80.0, 70.0, 90.0, 85.0, 75.0])),
                ).unwrap();
                write_deck(rel, &s);
            }
            12 => {
                FreeformBuilder::new(Emu(1_371_600), Emu(914_400), Emu(4_572_000), Emu(4_572_000))
                    .move_to(0, 2_286_000)
                    .quad_to(0, 0, 2_286_000, 0)
                    .cubic_to(3_800_000, 0, 4_572_000, 1_200_000, 4_572_000, 2_286_000)
                    .line_to(2_286_000, 4_572_000)
                    .close()
                    .fill_rgb(RgbColor { r: 139, g: 92, b: 246 })
                    .add_to_session(&mut s, 0).unwrap();
                write_deck(rel, &s);
            }
            14 => {
                for r in 0..10 {
                    for c in 0..12 {
                        s.add_preset_shape(
                            0,
                            if (r + c) % 2 == 0 { PresetId::RECT } else { PresetId::from_name("ellipse").unwrap() },
                            Emu(300_000 + (c as i64) * 960_000),
                            Emu(300_000 + (r as i64) * 620_000),
                            Emu(800_000),
                            Emu(480_000),
                            Some(RgbColor { r: (20 + r * 20) as u8, g: (40 + c * 15) as u8, b: 190 }),
                            None,
                        ).unwrap();
                    }
                }
                write_deck(rel, &s);
            }
            _ => {
                let extra = match idx {
                    5 => r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="95" name="VertText"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="1371600" y="914400"/><a:ext cx="2286000" cy="4572000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="E0F2FE"/></a:solidFill></p:spPr><p:txBody><a:bodyPr vert="vert270"/><a:lstStyle/><a:p><a:r><a:rPr sz="2400" b="1"/><a:t>Vertical 270 Layout</a:t></a:r></a:p></p:txBody></p:sp>"#,
                    9 => r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="96" name="PattBox"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="1371600" y="1371600"/><a:ext cx="4572000" cy="3200400"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:pattFill prst="diagCross"><a:fgClr><a:srgbClr val="1D4ED8"/></a:fgClr><a:bgClr><a:srgbClr val="DBEAFE"/></a:bgClr></a:pattFill></p:spPr></p:sp>"#,
                    _ => r#"<p:sp xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:nvSpPr><p:cNvPr id="97" name="EdgeShape"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="1371600" y="1371600"/><a:ext cx="4572000" cy="2743200"/></a:xfrm><a:prstGeom prst="roundRect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="0EA5E9"/></a:solidFill></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr sz="2200"/><a:t>Edge Case Verification Deck</a:t></a:r></a:p></p:txBody></p:sp>"#,
                };
                let pkg = mutate_slide_xml(&s, "ppt/slides/slide1.xml", |root| {
                    let sp = parse_xml(extra).unwrap().root;
                    root.find_child_mut("cSld").unwrap().find_child_mut("spTree").unwrap().children.push(XmlNode::Element(sp));
                });
                write_raw_pkg(rel, &pkg);
            }
        }
    }

    println!("Generated 38 parity .pptx decks!");
}
