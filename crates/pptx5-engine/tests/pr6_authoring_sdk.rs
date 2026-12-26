use pptx5_engine::{
    encode_png_rgba, read_xlsx_sheet1_cells, sha1_digest_20, ArchiveLimits, ArrowEndKind,
    ChartBuilder, ChartKindSpec, ChartSeriesSpec, ChartValuePatchBuilder, ConnectorBuilder,
    CoreProperties, Emu, FreeformBuilder, PackedRgba, PresentationSession, PresetId, RgbColor,
    SlideMasterSpec,
};

#[test]
fn pr6_greenfield_authoring_master_lifecycle_freeform_connector_media_and_xlsx_sync() {
    let mut sess = PresentationSession::new_widescreen_16x9().expect("widescreen bootstrap");
    assert_eq!(sess.slide_count(), 1);
    assert_eq!(sess.slide_dimensions(), (Emu(12_192_000), Emu(6_858_000)));

    let master_layout_idx = sess
        .define_slide_master(
            SlideMasterSpec::new("CorporateMaster")
                .background_rgb(RgbColor {
                    r: 248,
                    g: 250,
                    b: 252,
                })
                .add_banner_rect(
                    [Emu(0), Emu(0), Emu(12_192_000), Emu(548_640)],
                    RgbColor {
                        r: 30,
                        g: 64,
                        b: 175,
                    },
                    Some("PPTX5 AUTHORING SDK".to_string()),
                    RgbColor::WHITE,
                ),
        )
        .expect("define_slide_master");

    let s1 = sess.add_slide(master_layout_idx).expect("add_slide");
    assert_eq!(s1, 1);
    assert_eq!(sess.slide_count(), 2);

    let box_a = sess
        .add_preset_shape(
            s1,
            PresetId::from_name("roundRect").unwrap(),
            Emu(685_800),
            Emu(1_051_560),
            Emu(2_286_000),
            Emu(1_051_560),
            Some(RgbColor {
                r: 59,
                g: 130,
                b: 246,
            }),
            Some("Parser"),
        )
        .expect("box_a");
    let box_b = sess
        .add_preset_shape(
            s1,
            PresetId::from_name("roundRect").unwrap(),
            Emu(4_114_800),
            Emu(1_051_560),
            Emu(2_286_000),
            Emu(1_051_560),
            Some(RgbColor {
                r: 16,
                g: 185,
                b: 129,
            }),
            Some("Rasterizer"),
        )
        .expect("box_b");

    let cxn_id = ConnectorBuilder::new(
        PresetId::from_name("bentConnector3").unwrap(),
        Emu(2_971_800),
        Emu(1_577_340),
        Emu(4_114_800),
        Emu(1_577_340),
    )
    .connect_start(box_a, 3)
    .connect_end(box_b, 1)
    .arrows(ArrowEndKind::Oval, ArrowEndKind::Triangle)
    .add_to_session(&mut sess, s1)
    .expect("connector");
    assert!(cxn_id > box_b);

    let ff_id = FreeformBuilder::new(
        Emu(7_086_600),
        Emu(1_051_560),
        Emu(1_828_800),
        Emu(1_051_560),
    )
    .move_to(0, 1_051_560)
    .line_to(914_400, 0)
    .line_to(1_828_800, 1_051_560)
    .close()
    .fill_rgb(RgbColor {
        r: 245,
        g: 158,
        b: 11,
    })
    .text("CustGeom")
    .add_to_session(&mut sess, s1)
    .expect("freeform");
    assert!(ff_id > cxn_id);

    let png_pixels = vec![PackedRgba::new(220, 38, 38, 255); 8 * 8];
    let png_bytes = encode_png_rgba(8, 8, &png_pixels).expect("encode png");
    let pic1 = sess
        .add_picture(
            s1,
            &png_bytes,
            "png",
            Emu(685_800),
            Emu(2_514_600),
            Emu(914_400),
            Emu(914_400),
        )
        .expect("pic1");
    let pic2 = sess
        .add_picture(
            s1,
            &png_bytes,
            "png",
            Emu(1_828_800),
            Emu(2_514_600),
            Emu(914_400),
            Emu(914_400),
        )
        .expect("pic2");
    assert_ne!(pic1, pic2);
    let media_png_parts: Vec<&String> = sess
        .package()
        .part_names()
        .iter()
        .filter(|p| p.starts_with("ppt/media/") && p.ends_with(".png"))
        .collect();
    assert_eq!(media_png_parts.len(), 1);
    assert_eq!(sha1_digest_20(b"abc")[0..4], [0xA9, 0x99, 0x3E, 0x36]);

    let svg_src = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="26" fill="#6366F1"/></svg>"##;
    let svg_pic = sess
        .add_svg_picture(
            s1,
            svg_src,
            Emu(3_000_000),
            Emu(2_514_600),
            Emu(914_400),
            Emu(914_400),
        )
        .expect("add_svg_picture");
    assert!(svg_pic > pic2);

    let vid_id = sess
        .add_media(
            s1,
            b"FAKE_MP4_STREAM",
            "mp4",
            None,
            true,
            Emu(4_200_000),
            Emu(2_514_600),
            Emu(1_371_600),
            Emu(914_400),
        )
        .expect("add_media");
    assert!(vid_id > svg_pic);

    sess.apply_chart(
        ChartBuilder::on_slide(s1, 900, ChartKindSpec::ClusteredColumn)
            .categories(["Q1", "Q2", "Q3"])
            .at_emu(6_000_000, 2_400_000)
            .size_emu(5_200_000, 3_600_000)
            .title("Synced Revenue")
            .add_series(
                ChartSeriesSpec::new("ARR", vec![120.0, 180.0, 240.0]).color_rgb(RgbColor {
                    r: 37,
                    g: 99,
                    b: 235,
                }),
            ),
    )
    .expect("apply_chart");

    let xlsx_before = sess
        .package()
        .get_part("ppt/embeddings/embeddedWorkbook1.xlsx")
        .expect("embedded xlsx created");
    let cells_before = read_xlsx_sheet1_cells(&xlsx_before).expect("parse sheet1");
    assert!(cells_before.iter().any(|(r, v)| r == "B3" && v == "180"));

    sess.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(s1, 900, 0, 1, 315.5))
        .expect("patch chart + xlsx");

    let xlsx_after = sess
        .package()
        .get_part("ppt/embeddings/embeddedWorkbook1.xlsx")
        .expect("embedded xlsx updated");
    let cells_after = read_xlsx_sheet1_cells(&xlsx_after).expect("parse updated sheet1");
    assert!(cells_after.iter().any(|(r, v)| r == "B3" && v == "315.5"));

    assert!(sess.undo());
    let xlsx_undone = sess
        .package()
        .get_part("ppt/embeddings/embeddedWorkbook1.xlsx")
        .expect("embedded xlsx undone");
    let cells_undone = read_xlsx_sheet1_cells(&xlsx_undone).expect("parse undone sheet1");
    assert!(cells_undone.iter().any(|(r, v)| r == "B3" && v == "180"));
    assert!(sess.redo());

    sess.set_core_properties(&CoreProperties {
        title: "Pure-Rust Parity Suite".to_string(),
        subject: "ECMA-376".to_string(),
        creator: "pptx5".to_string(),
        keywords: "rust,wasm,ooxml".to_string(),
        description: "Full DOM authoring round-trip".to_string(),
        last_modified_by: "pptx5".to_string(),
        revision: "7".to_string(),
    })
    .expect("set_core_properties");
    assert_eq!(sess.core_properties().title, "Pure-Rust Parity Suite");

    sess.set_notes_slide_text(s1, "Speaker notes line 1\nSpeaker notes line 2")
        .expect("set_notes_slide_text");
    assert_eq!(
        sess.notes_slide_text(s1).as_deref(),
        Some("Speaker notes line 1\nSpeaker notes line 2")
    );

    sess.set_shape_slide_jump(s1, box_a, 0)
        .expect("set_shape_slide_jump");

    let rows: Vec<Vec<String>> = (1..=9)
        .map(|i| vec![format!("Item {}", i), format!("{}", i * 10)])
        .collect();
    let paged = sess
        .paginate_table_to_slides(
            &["Metric".to_string(), "Score".to_string()],
            &rows,
            &[Emu(3_000_000), Emu(2_000_000)],
            Emu(400_000),
            Emu(1_700_000),
        )
        .expect("paginate_table_to_slides");
    assert_eq!(paged.len(), 3);

    let dup_idx = sess.duplicate_slide(s1).expect("duplicate_slide");
    assert!(dup_idx >= 5);
    sess.delete_shape(dup_idx, ff_id).expect("delete_shape");
    sess.delete_slide(0).expect("delete_slide");

    let count = sess.slide_count();
    let mut order: Vec<usize> = (0..count).collect();
    order.swap(0, 1);
    sess.reorder_slides(&order).expect("reorder_slides");

    let exported = sess.export_pptx().expect("export_pptx");
    let reopened =
        PresentationSession::open(&exported, ArchiveLimits::default()).expect("reopen authored");
    assert_eq!(reopened.slide_count(), count);
    let surface = reopened
        .render_slide_raster(1, 96.0)
        .expect("rasterize authored slide");
    assert_eq!((surface.width, surface.height), (1280, 720));

    let mut clean_deck = PresentationSession::new_widescreen_16x9().expect("clean deck");
    let ml = clean_deck
        .define_slide_master(
            SlideMasterSpec::new("ParityMaster")
                .background_rgb(RgbColor {
                    r: 245,
                    g: 247,
                    b: 250,
                })
                .add_banner_rect(
                    [Emu(0), Emu(0), Emu(12_192_000), Emu(685_800)],
                    RgbColor {
                        r: 30,
                        g: 58,
                        b: 138,
                    },
                    None,
                    RgbColor::WHITE,
                ),
        )
        .unwrap();
    let cs = clean_deck.add_slide(ml).unwrap();
    clean_deck.delete_slide(0).unwrap();
    let _ = cs;
    let s0 = 0usize;
    let sa = clean_deck
        .add_preset_shape(
            s0,
            PresetId::RECT,
            Emu(914_400),
            Emu(1_257_300),
            Emu(2_743_200),
            Emu(1_371_600),
            Some(RgbColor {
                r: 37,
                g: 99,
                b: 235,
            }),
            None,
        )
        .unwrap();
    let sb = clean_deck
        .add_preset_shape(
            s0,
            PresetId::from_name("ellipse").unwrap(),
            Emu(4_800_600),
            Emu(1_257_300),
            Emu(2_743_200),
            Emu(1_371_600),
            Some(RgbColor {
                r: 16,
                g: 185,
                b: 129,
            }),
            None,
        )
        .unwrap();
    ConnectorBuilder::new(
        PresetId::from_name("straightConnector1").unwrap(),
        Emu(3_657_600),
        Emu(1_943_100),
        Emu(4_800_600),
        Emu(1_943_100),
    )
    .connect_start(sa, 3)
    .connect_end(sb, 1)
    .add_to_session(&mut clean_deck, s0)
    .unwrap();
    FreeformBuilder::new(
        Emu(8_458_200),
        Emu(1_257_300),
        Emu(2_286_000),
        Emu(1_371_600),
    )
    .move_to(0, 1_371_600)
    .line_to(1_143_000, 0)
    .line_to(2_286_000, 1_371_600)
    .close()
    .fill_rgb(RgbColor {
        r: 245,
        g: 158,
        b: 11,
    })
    .add_to_session(&mut clean_deck, s0)
    .unwrap();
    clean_deck
        .apply_chart(
            ChartBuilder::on_slide(s0, 500, ChartKindSpec::ClusteredColumn)
                .categories(["Q1", "Q2", "Q3"])
                .at_emu(914_400, 3_100_000)
                .size_emu(9_830_000, 3_200_000)
                .add_series(
                    ChartSeriesSpec::new("S1", vec![40.0, 80.0, 60.0]).color_rgb(RgbColor {
                        r: 59,
                        g: 130,
                        b: 246,
                    }),
                ),
        )
        .unwrap();
    let tmp_dir = std::env::temp_dir();
    let pptx_out = tmp_dir.join("pr6_greenfield.pptx");
    let png_out = tmp_dir.join("pr6_ours.png");
    std::fs::write(&pptx_out, clean_deck.export_pptx().unwrap()).unwrap();
    std::fs::write(&png_out, clean_deck.render_slide_png(0, 96.0).unwrap()).unwrap();
    let _ = std::fs::remove_file(&pptx_out);
    let _ = std::fs::remove_file(&png_out);
}

#[test]
fn chart_workbook_uses_neutral_name_and_legacy_names_are_still_followed() {
    use pptx5_engine::OpcPackage;

    let mut sess = PresentationSession::new_widescreen_16x9().expect("deck");
    sess.apply_chart(
        ChartBuilder::on_slide(0, 700, ChartKindSpec::ClusteredColumn)
            .categories(["A", "B"])
            .add_series(ChartSeriesSpec::new("S", vec![1.0, 2.0])),
    )
    .expect("chart");
    let names = sess.package().part_names().to_vec();
    assert!(names
        .iter()
        .any(|n| n == "ppt/embeddings/embeddedWorkbook1.xlsx"));
    assert!(names.iter().all(|n| !n.contains("Excel")), "{names:?}");

    // Rename the embedding the way other writers name it and re-point the relationship.
    let exported = sess.export_pptx().expect("export");
    let mut pkg = OpcPackage::from_bytes(&exported, ArchiveLimits::default()).expect("pkg");
    let legacy = "ppt/embeddings/Legacy_Sheet_Name7.xlsx";
    let xlsx = pkg
        .get_part("ppt/embeddings/embeddedWorkbook1.xlsx")
        .expect("xlsx")
        .into_owned();
    pkg.remove_part("ppt/embeddings/embeddedWorkbook1.xlsx");
    pkg.set_part(legacy, xlsx);
    let rels = pkg
        .get_part_str("ppt/charts/_rels/chart1.xml.rels")
        .expect("chart rels")
        .replace("embeddedWorkbook1.xlsx", "Legacy_Sheet_Name7.xlsx");
    pkg.set_part("ppt/charts/_rels/chart1.xml.rels", rels.into_bytes());
    let renamed = pkg.to_bytes().expect("renamed");

    let mut reopened = PresentationSession::open(&renamed, ArchiveLimits::default()).expect("open");
    reopened
        .apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 700, 0, 1, 42.0))
        .expect("patch");
    let cells = read_xlsx_sheet1_cells(reopened.package().get_part(legacy).expect("legacy part"))
        .expect("cells");
    assert!(
        cells.iter().any(|(r, v)| r == "B3" && v == "42"),
        "{cells:?}"
    );
    assert!(reopened
        .package()
        .get_part("ppt/embeddings/embeddedWorkbook1.xlsx")
        .is_none());
}
