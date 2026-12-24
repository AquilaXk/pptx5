use pptx5_engine::{
    encode_png_rgba, read_xlsx_sheet1_cells, sha1_digest_20, ArchiveLimits, ArrowEndKind,
    ChartBuilder, ChartKindSpec, ChartSeriesSpec, ChartValuePatchBuilder, ConnectorBuilder,
    CoreProperties, DashPreset, EditCommand, Emu, FreeformBuilder, IncrementalSlideEditor,
    PackedRgba, PhysicalAccessPath, PresentationSession, PresetId, Projection, RgbColor,
    SceneQuery, ShapePatchBuilder, SlideMasterSpec, TableBuilder, TableCellPatchBuilder,
};

#[test]
fn authoring_shape_lifecycle_patch_and_undo_000() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("accentBorderCallout1").unwrap(),
        Emu(457200),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 30, g: 114, b: 196 }),
        Some("Node_0"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_0"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_001() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("accentCallout1").unwrap(),
        Emu(548640),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 34, g: 114, b: 196 }),
        Some("Node_1"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_1"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_002() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("actionButtonBackPrevious").unwrap(),
        Emu(640080),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 38, g: 114, b: 196 }),
        Some("Node_2"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_2"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_003() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("actionButtonDocument").unwrap(),
        Emu(731520),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 42, g: 114, b: 196 }),
        Some("Node_3"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_3"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_004() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("actionButtonHelp").unwrap(),
        Emu(822960),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 46, g: 114, b: 196 }),
        Some("Node_4"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_4"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_005() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("actionButtonMovie").unwrap(),
        Emu(457200),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 50, g: 114, b: 196 }),
        Some("Node_5"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_5"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_006() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("arc").unwrap(),
        Emu(548640),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 54, g: 114, b: 196 }),
        Some("Node_6"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_6"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_007() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("bentConnector3").unwrap(),
        Emu(640080),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 58, g: 114, b: 196 }),
        Some("Node_7"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_7"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_008() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("bentUpArrow").unwrap(),
        Emu(731520),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 62, g: 114, b: 196 }),
        Some("Node_8"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_8"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_009() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("borderCallout1").unwrap(),
        Emu(822960),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 66, g: 114, b: 196 }),
        Some("Node_9"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_9"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_010() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("bracePair").unwrap(),
        Emu(457200),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 70, g: 114, b: 196 }),
        Some("Node_10"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_10"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_011() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("callout2").unwrap(),
        Emu(548640),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 74, g: 114, b: 196 }),
        Some("Node_11"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_11"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_012() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("chartPlus").unwrap(),
        Emu(640080),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 78, g: 114, b: 196 }),
        Some("Node_12"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_12"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_013() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("chevron").unwrap(),
        Emu(731520),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 82, g: 114, b: 196 }),
        Some("Node_13"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_13"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_014() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("cloud").unwrap(),
        Emu(822960),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 86, g: 114, b: 196 }),
        Some("Node_14"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_14"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_015() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("cornerTabs").unwrap(),
        Emu(457200),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 90, g: 114, b: 196 }),
        Some("Node_15"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_15"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_016() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("curvedConnector3").unwrap(),
        Emu(548640),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 94, g: 114, b: 196 }),
        Some("Node_16"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_16"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_017() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("curvedDownArrow").unwrap(),
        Emu(640080),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 98, g: 114, b: 196 }),
        Some("Node_17"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_17"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_018() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("curvedUpArrow").unwrap(),
        Emu(731520),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 102, g: 114, b: 196 }),
        Some("Node_18"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_18"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_019() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("diamond").unwrap(),
        Emu(822960),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 106, g: 114, b: 196 }),
        Some("Node_19"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_19"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_020() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("doubleWave").unwrap(),
        Emu(457200),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 110, g: 114, b: 196 }),
        Some("Node_20"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_20"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_021() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("ellipse").unwrap(),
        Emu(548640),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 114, g: 114, b: 196 }),
        Some("Node_21"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_21"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_022() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartAlternateProcess").unwrap(),
        Emu(640080),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 118, g: 114, b: 196 }),
        Some("Node_22"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_22"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_023() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartDecision").unwrap(),
        Emu(731520),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 122, g: 114, b: 196 }),
        Some("Node_23"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_23"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_024() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartDocument").unwrap(),
        Emu(822960),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 126, g: 114, b: 196 }),
        Some("Node_24"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_24"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_025() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartInternalStorage").unwrap(),
        Emu(457200),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 130, g: 114, b: 196 }),
        Some("Node_25"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_25"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_026() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartMagneticTape").unwrap(),
        Emu(548640),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 134, g: 114, b: 196 }),
        Some("Node_26"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_26"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_027() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartMerge").unwrap(),
        Emu(640080),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 138, g: 114, b: 196 }),
        Some("Node_27"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_27"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_028() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartOffpageConnector").unwrap(),
        Emu(731520),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 142, g: 114, b: 196 }),
        Some("Node_28"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_28"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_029() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartPredefinedProcess").unwrap(),
        Emu(822960),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 146, g: 114, b: 196 }),
        Some("Node_29"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_29"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_030() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartPunchedCard").unwrap(),
        Emu(457200),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 150, g: 114, b: 196 }),
        Some("Node_30"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_30"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_031() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("flowChartSummingJunction").unwrap(),
        Emu(548640),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 154, g: 114, b: 196 }),
        Some("Node_31"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_31"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_032() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("frame").unwrap(),
        Emu(640080),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 158, g: 114, b: 196 }),
        Some("Node_32"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_32"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_033() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("gear9").unwrap(),
        Emu(731520),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 162, g: 114, b: 196 }),
        Some("Node_33"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_33"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_034() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("heptagon").unwrap(),
        Emu(822960),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 166, g: 114, b: 196 }),
        Some("Node_34"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_34"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_035() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("horizontalScroll").unwrap(),
        Emu(457200),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 170, g: 114, b: 196 }),
        Some("Node_35"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_35"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_036() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("leftArrow").unwrap(),
        Emu(548640),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 174, g: 114, b: 196 }),
        Some("Node_36"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_36"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_037() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("leftBracket").unwrap(),
        Emu(640080),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 178, g: 114, b: 196 }),
        Some("Node_37"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_37"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_038() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("leftRightArrowCallout").unwrap(),
        Emu(731520),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 182, g: 114, b: 196 }),
        Some("Node_38"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_38"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_039() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("leftRightUpArrow").unwrap(),
        Emu(822960),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 186, g: 114, b: 196 }),
        Some("Node_39"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_39"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_040() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("line").unwrap(),
        Emu(457200),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 190, g: 114, b: 196 }),
        Some("Node_40"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_40"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_041() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("mathEqual").unwrap(),
        Emu(548640),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 194, g: 114, b: 196 }),
        Some("Node_41"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_41"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_042() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("mathNotEqual").unwrap(),
        Emu(640080),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 198, g: 114, b: 196 }),
        Some("Node_42"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_42"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_043() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("noSmoking").unwrap(),
        Emu(731520),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 202, g: 114, b: 196 }),
        Some("Node_43"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_43"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_044() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("octagon").unwrap(),
        Emu(822960),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 206, g: 114, b: 196 }),
        Some("Node_44"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_44"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_045() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("pie").unwrap(),
        Emu(457200),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 210, g: 114, b: 196 }),
        Some("Node_45"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_45"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_046() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("plaqueTabs").unwrap(),
        Emu(548640),
        Emu(640080),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 214, g: 114, b: 196 }),
        Some("Node_46"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_46"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_047() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("quadArrowCallout").unwrap(),
        Emu(640080),
        Emu(731520),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 218, g: 114, b: 196 }),
        Some("Node_47"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_47"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_048() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("ribbon2").unwrap(),
        Emu(731520),
        Emu(457200),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 222, g: 114, b: 196 }),
        Some("Node_48"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_48"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_shape_lifecycle_patch_and_undo_049() {
    let mut s = PresentationSession::new_standard_4x3().unwrap();
    let sid = s.add_preset_shape(
        0,
        PresetId::from_name("rightBrace").unwrap(),
        Emu(822960),
        Emu(548640),
        Emu(1_828_800),
        Emu(1_143_000),
        Some(RgbColor { r: 226, g: 114, b: 196 }),
        Some("Node_49"),
    ).unwrap();
    s.apply_patch(
        ShapePatchBuilder::on_slide(0, sid)
            .move_emu(914_400, 914_400)
            .resize_emu(2_286_000, 1_371_600)
            .fill_rgb(RgbColor { r: 16, g: 185, b: 129 })
            .stroke_pt("000000", 1.5, DashPreset::Dash)
            .text("Patched_49"),
    ).unwrap();
    let q_out = s.execute_query(0, &SceneQuery::full_render().only_shape(sid)).unwrap();
    assert_eq!(q_out.nodes.len(), 1);
    assert_eq!(q_out.nodes[0].local_xfrm.x, Emu(914_400));
    assert_eq!(q_out.nodes[0].local_xfrm.cx, Emu(2_286_000));
    assert!(s.undo());
    assert!(s.redo());
    s.delete_shape(0, sid).unwrap();
    assert!(s.undo());
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_000() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 500, ChartKindSpec::ClusteredColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_0")
            .add_series(ChartSeriesSpec::new("S", vec![20.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 500, 0, 1, 95.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "95.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_001() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 501, ChartKindSpec::HorizontalBar)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_1")
            .add_series(ChartSeriesSpec::new("S", vec![21.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 501, 0, 1, 96.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "96.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_002() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 502, ChartKindSpec::StackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_2")
            .add_series(ChartSeriesSpec::new("S", vec![22.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 502, 0, 1, 97.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "97.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_003() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 503, ChartKindSpec::PercentStackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_3")
            .add_series(ChartSeriesSpec::new("S", vec![23.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 503, 0, 1, 98.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "98.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_004() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 504, ChartKindSpec::Line { smooth: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_4")
            .add_series(ChartSeriesSpec::new("S", vec![24.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 504, 0, 1, 99.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "99.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_005() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 505, ChartKindSpec::Line { smooth: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_5")
            .add_series(ChartSeriesSpec::new("S", vec![25.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 505, 0, 1, 100.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "100.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_006() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 506, ChartKindSpec::Area { stacked: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_6")
            .add_series(ChartSeriesSpec::new("S", vec![26.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 506, 0, 1, 101.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "101.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_007() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 507, ChartKindSpec::Pie { explosion_pct: 6 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_7")
            .add_series(ChartSeriesSpec::new("S", vec![27.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 507, 0, 1, 102.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "102.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_008() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 508, ChartKindSpec::Doughnut { hole_pct: 50 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_8")
            .add_series(ChartSeriesSpec::new("S", vec![28.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 508, 0, 1, 103.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "103.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_009() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 509, ChartKindSpec::Radar { filled: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_9")
            .add_series(ChartSeriesSpec::new("S", vec![29.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 509, 0, 1, 104.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "104.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_010() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 510, ChartKindSpec::ClusteredColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_10")
            .add_series(ChartSeriesSpec::new("S", vec![30.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 510, 0, 1, 105.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "105.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_011() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 511, ChartKindSpec::HorizontalBar)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_11")
            .add_series(ChartSeriesSpec::new("S", vec![31.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 511, 0, 1, 106.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "106.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_012() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 512, ChartKindSpec::StackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_12")
            .add_series(ChartSeriesSpec::new("S", vec![32.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 512, 0, 1, 107.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "107.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_013() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 513, ChartKindSpec::PercentStackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_13")
            .add_series(ChartSeriesSpec::new("S", vec![33.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 513, 0, 1, 108.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "108.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_014() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 514, ChartKindSpec::Line { smooth: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_14")
            .add_series(ChartSeriesSpec::new("S", vec![34.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 514, 0, 1, 109.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "109.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_015() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 515, ChartKindSpec::Line { smooth: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_15")
            .add_series(ChartSeriesSpec::new("S", vec![35.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 515, 0, 1, 110.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "110.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_016() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 516, ChartKindSpec::Area { stacked: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_16")
            .add_series(ChartSeriesSpec::new("S", vec![36.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 516, 0, 1, 111.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "111.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_017() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 517, ChartKindSpec::Pie { explosion_pct: 6 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_17")
            .add_series(ChartSeriesSpec::new("S", vec![37.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 517, 0, 1, 112.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "112.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_018() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 518, ChartKindSpec::Doughnut { hole_pct: 50 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_18")
            .add_series(ChartSeriesSpec::new("S", vec![38.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 518, 0, 1, 113.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "113.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_019() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 519, ChartKindSpec::Radar { filled: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_19")
            .add_series(ChartSeriesSpec::new("S", vec![39.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 519, 0, 1, 114.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "114.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_020() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 520, ChartKindSpec::ClusteredColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_20")
            .add_series(ChartSeriesSpec::new("S", vec![40.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 520, 0, 1, 115.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "115.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_021() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 521, ChartKindSpec::HorizontalBar)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_21")
            .add_series(ChartSeriesSpec::new("S", vec![41.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 521, 0, 1, 116.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "116.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_022() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 522, ChartKindSpec::StackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_22")
            .add_series(ChartSeriesSpec::new("S", vec![42.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 522, 0, 1, 117.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "117.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_023() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 523, ChartKindSpec::PercentStackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_23")
            .add_series(ChartSeriesSpec::new("S", vec![43.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 523, 0, 1, 118.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "118.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_024() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 524, ChartKindSpec::Line { smooth: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_24")
            .add_series(ChartSeriesSpec::new("S", vec![44.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 524, 0, 1, 119.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "119.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_025() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 525, ChartKindSpec::Line { smooth: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_25")
            .add_series(ChartSeriesSpec::new("S", vec![45.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 525, 0, 1, 120.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "120.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_026() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 526, ChartKindSpec::Area { stacked: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_26")
            .add_series(ChartSeriesSpec::new("S", vec![46.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 526, 0, 1, 121.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "121.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_027() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 527, ChartKindSpec::Pie { explosion_pct: 6 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_27")
            .add_series(ChartSeriesSpec::new("S", vec![47.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 527, 0, 1, 122.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "122.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_028() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 528, ChartKindSpec::Doughnut { hole_pct: 50 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_28")
            .add_series(ChartSeriesSpec::new("S", vec![48.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 528, 0, 1, 123.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "123.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_029() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 529, ChartKindSpec::Radar { filled: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_29")
            .add_series(ChartSeriesSpec::new("S", vec![49.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 529, 0, 1, 124.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "124.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_030() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 530, ChartKindSpec::ClusteredColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_30")
            .add_series(ChartSeriesSpec::new("S", vec![50.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 530, 0, 1, 125.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "125.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_031() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 531, ChartKindSpec::HorizontalBar)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_31")
            .add_series(ChartSeriesSpec::new("S", vec![51.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 531, 0, 1, 126.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "126.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_032() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 532, ChartKindSpec::StackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_32")
            .add_series(ChartSeriesSpec::new("S", vec![52.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 532, 0, 1, 127.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "127.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_033() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 533, ChartKindSpec::PercentStackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_33")
            .add_series(ChartSeriesSpec::new("S", vec![53.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 533, 0, 1, 128.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "128.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_034() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 534, ChartKindSpec::Line { smooth: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_34")
            .add_series(ChartSeriesSpec::new("S", vec![54.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 534, 0, 1, 129.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "129.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_035() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 535, ChartKindSpec::Line { smooth: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_35")
            .add_series(ChartSeriesSpec::new("S", vec![55.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 535, 0, 1, 130.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "130.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_036() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 536, ChartKindSpec::Area { stacked: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_36")
            .add_series(ChartSeriesSpec::new("S", vec![56.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 536, 0, 1, 131.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "131.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_037() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 537, ChartKindSpec::Pie { explosion_pct: 6 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_37")
            .add_series(ChartSeriesSpec::new("S", vec![57.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 537, 0, 1, 132.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "132.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_038() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 538, ChartKindSpec::Doughnut { hole_pct: 50 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_38")
            .add_series(ChartSeriesSpec::new("S", vec![58.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 538, 0, 1, 133.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "133.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_039() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 539, ChartKindSpec::Radar { filled: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_39")
            .add_series(ChartSeriesSpec::new("S", vec![59.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 539, 0, 1, 134.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "134.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_040() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 540, ChartKindSpec::ClusteredColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_40")
            .add_series(ChartSeriesSpec::new("S", vec![60.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 540, 0, 1, 135.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "135.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_041() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 541, ChartKindSpec::HorizontalBar)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_41")
            .add_series(ChartSeriesSpec::new("S", vec![61.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 541, 0, 1, 136.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "136.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_042() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 542, ChartKindSpec::StackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_42")
            .add_series(ChartSeriesSpec::new("S", vec![62.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 542, 0, 1, 137.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "137.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_043() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 543, ChartKindSpec::PercentStackedColumn)
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_43")
            .add_series(ChartSeriesSpec::new("S", vec![63.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 543, 0, 1, 138.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "138.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_044() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 544, ChartKindSpec::Line { smooth: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_44")
            .add_series(ChartSeriesSpec::new("S", vec![64.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 544, 0, 1, 139.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "139.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_045() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 545, ChartKindSpec::Line { smooth: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_45")
            .add_series(ChartSeriesSpec::new("S", vec![65.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 545, 0, 1, 140.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "140.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_046() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 546, ChartKindSpec::Area { stacked: false })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_46")
            .add_series(ChartSeriesSpec::new("S", vec![66.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 546, 0, 1, 141.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "141.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_047() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 547, ChartKindSpec::Pie { explosion_pct: 6 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_47")
            .add_series(ChartSeriesSpec::new("S", vec![67.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 547, 0, 1, 142.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "142.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_048() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 548, ChartKindSpec::Doughnut { hole_pct: 50 })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_48")
            .add_series(ChartSeriesSpec::new("S", vec![68.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 548, 0, 1, 143.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "143.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_chart_and_embedded_xlsx_sync_049() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.apply_chart(
        ChartBuilder::on_slide(0, 549, ChartKindSpec::Radar { filled: true })
            .categories(["C1", "C2", "C3"])
            .at_emu(914_400, 914_400)
            .size_emu(6_400_000, 4_000_000)
            .title("Chart_49")
            .add_series(ChartSeriesSpec::new("S", vec![69.0, 40.0, 60.0]).color_rgb(RgbColor { r: 37, g: 99, b: 235 })),
    ).unwrap();
    s.apply_chart_value_patch(ChartValuePatchBuilder::on_slide(0, 549, 0, 1, 144.5)).unwrap();
    let xlsx = s.package().get_part("ppt/embeddings/Microsoft_Excel_Worksheet1.xlsx").unwrap();
    let cells = read_xlsx_sheet1_cells(xlsx).unwrap();
    assert!(cells.iter().any(|(r, v)| r == "B3" && v == "144.5"));
    let svg = s.render_slide_svg(0).unwrap();
    assert!(svg.contains("<svg"));
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_000() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_0").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 700, 2, 2)
        .cell_text(0, 0, "Hdr_0")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 700, 1, 1).text("Updated_0"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(0, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_0".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_0");
    s.set_notes_slide_text(s1, "Note_0").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_0"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_001() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_1").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 701, 3, 3)
        .cell_text(0, 0, "Hdr_1")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 701, 1, 1).text("Updated_1"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(17, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_1".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_1");
    s.set_notes_slide_text(s1, "Note_1").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_1"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_002() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_2").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 702, 4, 4)
        .cell_text(0, 0, "Hdr_2")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 702, 1, 1).text("Updated_2"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(34, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_2".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_2");
    s.set_notes_slide_text(s1, "Note_2").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_2"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_003() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_3").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 703, 5, 2)
        .cell_text(0, 0, "Hdr_3")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 703, 1, 1).text("Updated_3"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(51, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_3".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_3");
    s.set_notes_slide_text(s1, "Note_3").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_3"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_004() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_4").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 704, 2, 3)
        .cell_text(0, 0, "Hdr_4")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 704, 1, 1).text("Updated_4"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(68, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_4".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_4");
    s.set_notes_slide_text(s1, "Note_4").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_4"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_005() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_5").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 705, 3, 4)
        .cell_text(0, 0, "Hdr_5")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 705, 1, 1).text("Updated_5"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(85, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_5".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_5");
    s.set_notes_slide_text(s1, "Note_5").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_5"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_006() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_6").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 706, 4, 2)
        .cell_text(0, 0, "Hdr_6")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 706, 1, 1).text("Updated_6"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(102, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_6".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_6");
    s.set_notes_slide_text(s1, "Note_6").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_6"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_007() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_7").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 707, 5, 3)
        .cell_text(0, 0, "Hdr_7")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 707, 1, 1).text("Updated_7"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(119, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_7".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_7");
    s.set_notes_slide_text(s1, "Note_7").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_7"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_008() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_8").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 708, 2, 4)
        .cell_text(0, 0, "Hdr_8")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 708, 1, 1).text("Updated_8"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(136, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_8".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_8");
    s.set_notes_slide_text(s1, "Note_8").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_8"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_009() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_9").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 709, 3, 2)
        .cell_text(0, 0, "Hdr_9")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 709, 1, 1).text("Updated_9"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(153, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_9".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_9");
    s.set_notes_slide_text(s1, "Note_9").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_9"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_010() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_10").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 710, 4, 3)
        .cell_text(0, 0, "Hdr_10")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 710, 1, 1).text("Updated_10"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(170, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_10".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_10");
    s.set_notes_slide_text(s1, "Note_10").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_10"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_011() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_11").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 711, 5, 4)
        .cell_text(0, 0, "Hdr_11")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 711, 1, 1).text("Updated_11"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(187, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_11".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_11");
    s.set_notes_slide_text(s1, "Note_11").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_11"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_012() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_12").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 712, 2, 2)
        .cell_text(0, 0, "Hdr_12")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 712, 1, 1).text("Updated_12"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(204, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_12".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_12");
    s.set_notes_slide_text(s1, "Note_12").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_12"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_013() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_13").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 713, 3, 3)
        .cell_text(0, 0, "Hdr_13")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 713, 1, 1).text("Updated_13"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(221, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_13".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_13");
    s.set_notes_slide_text(s1, "Note_13").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_13"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_014() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_14").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 714, 4, 4)
        .cell_text(0, 0, "Hdr_14")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 714, 1, 1).text("Updated_14"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(238, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_14".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_14");
    s.set_notes_slide_text(s1, "Note_14").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_14"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_015() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_15").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 715, 5, 2)
        .cell_text(0, 0, "Hdr_15")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 715, 1, 1).text("Updated_15"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(255, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_15".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_15");
    s.set_notes_slide_text(s1, "Note_15").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_15"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_016() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_16").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 716, 2, 3)
        .cell_text(0, 0, "Hdr_16")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 716, 1, 1).text("Updated_16"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(16, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_16".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_16");
    s.set_notes_slide_text(s1, "Note_16").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_16"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_017() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_17").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 717, 3, 4)
        .cell_text(0, 0, "Hdr_17")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 717, 1, 1).text("Updated_17"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(33, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_17".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_17");
    s.set_notes_slide_text(s1, "Note_17").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_17"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_018() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_18").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 718, 4, 2)
        .cell_text(0, 0, "Hdr_18")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 718, 1, 1).text("Updated_18"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(50, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_18".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_18");
    s.set_notes_slide_text(s1, "Note_18").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_18"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_019() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_19").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 719, 5, 3)
        .cell_text(0, 0, "Hdr_19")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 719, 1, 1).text("Updated_19"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(67, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_19".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_19");
    s.set_notes_slide_text(s1, "Note_19").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_19"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_020() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_20").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 720, 2, 4)
        .cell_text(0, 0, "Hdr_20")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 720, 1, 1).text("Updated_20"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(84, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_20".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_20");
    s.set_notes_slide_text(s1, "Note_20").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_20"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_021() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_21").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 721, 3, 2)
        .cell_text(0, 0, "Hdr_21")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 721, 1, 1).text("Updated_21"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(101, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_21".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_21");
    s.set_notes_slide_text(s1, "Note_21").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_21"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_022() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_22").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 722, 4, 3)
        .cell_text(0, 0, "Hdr_22")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 722, 1, 1).text("Updated_22"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(118, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_22".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_22");
    s.set_notes_slide_text(s1, "Note_22").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_22"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_023() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_23").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 723, 5, 4)
        .cell_text(0, 0, "Hdr_23")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 723, 1, 1).text("Updated_23"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(135, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_23".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_23");
    s.set_notes_slide_text(s1, "Note_23").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_23"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_024() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_24").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 724, 2, 2)
        .cell_text(0, 0, "Hdr_24")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 724, 1, 1).text("Updated_24"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(152, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_24".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_24");
    s.set_notes_slide_text(s1, "Note_24").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_24"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_025() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_25").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 725, 3, 3)
        .cell_text(0, 0, "Hdr_25")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 725, 1, 1).text("Updated_25"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(169, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_25".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_25");
    s.set_notes_slide_text(s1, "Note_25").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_25"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_026() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_26").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 726, 4, 4)
        .cell_text(0, 0, "Hdr_26")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 726, 1, 1).text("Updated_26"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(186, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_26".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_26");
    s.set_notes_slide_text(s1, "Note_26").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_26"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_027() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_27").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 727, 5, 2)
        .cell_text(0, 0, "Hdr_27")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 727, 1, 1).text("Updated_27"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(203, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_27".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_27");
    s.set_notes_slide_text(s1, "Note_27").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_27"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_028() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_28").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 728, 2, 3)
        .cell_text(0, 0, "Hdr_28")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 728, 1, 1).text("Updated_28"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(220, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_28".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_28");
    s.set_notes_slide_text(s1, "Note_28").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_28"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_029() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_29").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 729, 3, 4)
        .cell_text(0, 0, "Hdr_29")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 729, 1, 1).text("Updated_29"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(237, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_29".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_29");
    s.set_notes_slide_text(s1, "Note_29").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_29"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_030() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_30").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 730, 4, 2)
        .cell_text(0, 0, "Hdr_30")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 730, 1, 1).text("Updated_30"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(254, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_30".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_30");
    s.set_notes_slide_text(s1, "Note_30").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_30"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_031() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_31").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 731, 5, 3)
        .cell_text(0, 0, "Hdr_31")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 731, 1, 1).text("Updated_31"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(15, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_31".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_31");
    s.set_notes_slide_text(s1, "Note_31").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_31"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_032() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_32").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 732, 2, 4)
        .cell_text(0, 0, "Hdr_32")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 732, 1, 1).text("Updated_32"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(32, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_32".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_32");
    s.set_notes_slide_text(s1, "Note_32").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_32"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_033() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_33").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 733, 3, 2)
        .cell_text(0, 0, "Hdr_33")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 733, 1, 1).text("Updated_33"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(49, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_33".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_33");
    s.set_notes_slide_text(s1, "Note_33").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_33"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_034() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_34").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 734, 4, 3)
        .cell_text(0, 0, "Hdr_34")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 734, 1, 1).text("Updated_34"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(66, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_34".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_34");
    s.set_notes_slide_text(s1, "Note_34").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_34"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_035() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_35").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 735, 5, 4)
        .cell_text(0, 0, "Hdr_35")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 735, 1, 1).text("Updated_35"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(83, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_35".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_35");
    s.set_notes_slide_text(s1, "Note_35").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_35"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_036() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_36").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 736, 2, 2)
        .cell_text(0, 0, "Hdr_36")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 736, 1, 1).text("Updated_36"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(100, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_36".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_36");
    s.set_notes_slide_text(s1, "Note_36").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_36"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_037() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_37").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 737, 3, 3)
        .cell_text(0, 0, "Hdr_37")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 737, 1, 1).text("Updated_37"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(117, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_37".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_37");
    s.set_notes_slide_text(s1, "Note_37").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_37"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_038() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_38").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 738, 4, 4)
        .cell_text(0, 0, "Hdr_38")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 738, 1, 1).text("Updated_38"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(134, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_38".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_38");
    s.set_notes_slide_text(s1, "Note_38").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_38"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_039() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_39").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 739, 5, 2)
        .cell_text(0, 0, "Hdr_39")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 739, 1, 1).text("Updated_39"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(151, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_39".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_39");
    s.set_notes_slide_text(s1, "Note_39").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_39"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_040() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_40").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 740, 2, 3)
        .cell_text(0, 0, "Hdr_40")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 740, 1, 1).text("Updated_40"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(168, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_40".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_40");
    s.set_notes_slide_text(s1, "Note_40").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_40"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_041() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_41").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 741, 3, 4)
        .cell_text(0, 0, "Hdr_41")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 741, 1, 1).text("Updated_41"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(185, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_41".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_41");
    s.set_notes_slide_text(s1, "Note_41").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_41"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_042() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_42").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 742, 4, 2)
        .cell_text(0, 0, "Hdr_42")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 742, 1, 1).text("Updated_42"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(202, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_42".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_42");
    s.set_notes_slide_text(s1, "Note_42").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_42"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_043() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_43").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 743, 5, 3)
        .cell_text(0, 0, "Hdr_43")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 743, 1, 1).text("Updated_43"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(219, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_43".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_43");
    s.set_notes_slide_text(s1, "Note_43").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_43"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_044() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_44").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 744, 2, 4)
        .cell_text(0, 0, "Hdr_44")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 744, 1, 1).text("Updated_44"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(236, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_44".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_44");
    s.set_notes_slide_text(s1, "Note_44").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_44"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_045() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_45").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 745, 3, 2)
        .cell_text(0, 0, "Hdr_45")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 745, 1, 1).text("Updated_45"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(253, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_45".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_45");
    s.set_notes_slide_text(s1, "Note_45").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_45"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_046() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_46").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 746, 4, 3)
        .cell_text(0, 0, "Hdr_46")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 746, 1, 1).text("Updated_46"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(14, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_46".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_46");
    s.set_notes_slide_text(s1, "Note_46").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_46"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_047() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_47").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 747, 5, 4)
        .cell_text(0, 0, "Hdr_47")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 747, 1, 1).text("Updated_47"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(31, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_47".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_47");
    s.set_notes_slide_text(s1, "Note_47").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_47"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_048() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_48").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 748, 2, 2)
        .cell_text(0, 0, "Hdr_48")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 748, 1, 1).text("Updated_48"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(48, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_48".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_48");
    s.set_notes_slide_text(s1, "Note_48").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_48"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn authoring_slides_tables_connectors_freeforms_and_media_049() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let l_idx = s.define_slide_master(
        SlideMasterSpec::new("M_49").background_rgb(RgbColor { r: 248, g: 250, b: 252 }),
    ).unwrap();
    let s1 = s.add_slide(l_idx).unwrap();
    let tb = TableBuilder::on_slide(s1, 749, 3, 3)
        .cell_text(0, 0, "Hdr_49")
        .cell_fill_hex(0, 0, "1D4ED8");
    s.apply_table(tb).unwrap();
    s.apply_table_cell_patch(
        TableCellPatchBuilder::on_slide(s1, 749, 1, 1).text("Updated_49"),
    ).unwrap();
    let a = s.add_preset_shape(s1, PresetId::RECT, Emu(457_200), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    let b = s.add_preset_shape(s1, PresetId::RECT, Emu(2_800_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000), Some(RgbColor::BLACK), None).unwrap();
    ConnectorBuilder::new(PresetId::from_name("straightConnector1").unwrap(), Emu(1_657_200), Emu(4_950_000), Emu(2_800_000), Emu(4_950_000))
        .connect_start(a, 3).connect_end(b, 1).arrows(ArrowEndKind::None, ArrowEndKind::Triangle)
        .add_to_session(&mut s, s1).unwrap();
    FreeformBuilder::new(Emu(5_000_000), Emu(4_500_000), Emu(1_200_000), Emu(900_000))
        .move_to(0, 900_000).line_to(600_000, 0).line_to(1_200_000, 900_000).close()
        .fill_rgb(RgbColor { r: 234, g: 88, b: 12 })
        .add_to_session(&mut s, s1).unwrap();
    let px = vec![PackedRgba::new(65, 90, 200, 255); 16];
    let png = encode_png_rgba(4, 4, &px).unwrap();
    s.add_picture(s1, &png, "png", Emu(7_000_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    s.add_picture(s1, &png, "png", Emu(8_200_000), Emu(4_500_000), Emu(900_000), Emu(900_000)).unwrap();
    let mut cp = CoreProperties::default();
    cp.title = "T_49".to_string();
    s.set_core_properties(&cp).unwrap();
    assert_eq!(s.core_properties().title, "T_49");
    s.set_notes_slide_text(s1, "Note_49").unwrap();
    assert_eq!(s.notes_slide_text(s1).as_deref(), Some("Note_49"));
    s.set_shape_slide_jump(s1, a, 0).unwrap();
    let _ = sha1_digest_20(&png);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_000() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 0 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_001() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 1 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_002() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 2 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_003() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 3 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_004() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 4 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_005() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 5 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_006() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 6 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_007() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 7 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_008() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 0 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_009() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 1 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_010() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 2 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_011() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 3 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_012() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 4 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_013() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 5 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_014() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 6 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_015() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 7 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_016() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 0 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_017() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 1 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_018() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 2 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_019() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 3 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_020() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 4 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_021() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 5 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_022() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 6 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_023() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 7 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_024() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 0 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_025() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 1 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_026() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 2 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_027() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 3 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_028() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 4 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_029() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 5 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_030() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 6 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_031() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 7 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_032() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 0 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_033() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 1 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_034() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 2 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_035() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 3 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_036() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 4 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_037() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 5 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_038() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 6 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_039() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 7 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_040() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 0 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_041() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 1 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_042() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 2 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_043() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 3 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_044() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 4 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_045() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 5 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_046() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 6 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_047() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 7 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_048() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 0 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_049() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 1 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_050() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 2 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_051() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 3 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_052() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 4 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_053() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 5 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_054() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 6 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_055() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 7 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::BOUNDS_ONLY)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if true {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_056() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 0 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::WIREFRAME)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_057() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 1 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::HIT_TEST)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_058() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 2 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::SHAPES_NO_TEXT)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn query_optimizer_pushdown_and_incremental_editor_059() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    let mut target_id = 0u32;
    for k in 0..8 {
        let id = s.add_preset_shape(
            0,
            PresetId::RECT,
            Emu(400_000 + (k as i64) * 1_350_000),
            Emu(900_000),
            Emu(1_100_000),
            Emu(1_100_000),
            Some(RgbColor { r: 37, g: (80 + k * 15) as u8, b: 235 }),
            Some("Q"),
        ).unwrap();
        if k == 3 {
            target_id = id;
        }
    }
    let direct = s.execute_query(0, &SceneQuery::full_render().only_shape(target_id)).unwrap();
    assert_eq!(direct.explain.access_path, PhysicalAccessPath::DirectIdSeek);
    assert_eq!(direct.nodes.len(), 1);

    let proj_out = s.execute_query(0, &SceneQuery::full_render().with_projection(Projection::FULL_RENDER)).unwrap();
    assert_eq!(proj_out.nodes.len(), 8);
    if false {
        assert!(proj_out.explain.geom_skipped_by_projection >= 8);
    }

    let mut ed = IncrementalSlideEditor::new(&s, 0, 36.0).unwrap();
    let stats = ed.apply_incremental(
        &mut s,
        &[EditCommand::MoveShape {
            slide_index: 0,
            shape_id: target_id,
            x: Emu(500_000),
            y: Emu(2_400_000),
        }],
    ).unwrap();
    assert!(stats.dirty_tiles > 0 && stats.dirty_tiles < 64);
    let full = s.render_slide_raster(0, 36.0).unwrap();
    assert_eq!(ed.rgba_bytes().len(), (full.width * full.height * 4) as usize);
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_000() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_0")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_0"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819323198485u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_001() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_1")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_1"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819323303214u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_002() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_2")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_2"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819323407943u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_003() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_3")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_3"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819323512672u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_004() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_4")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_4"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819323617401u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_005() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_5")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_5"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819323722130u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_006() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_6")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_6"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819323826859u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_007() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_7")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_7"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819323931588u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_008() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_8")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_8"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324036317u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_009() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_9")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_9"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324141046u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_010() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_10")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_10"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324245775u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_011() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_11")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_11"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324350504u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_012() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_12")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_12"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324455233u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_013() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_13")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_13"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324559962u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_014() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_14")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_14"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324664691u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_015() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_15")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_15"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324769420u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_016() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_16")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_16"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324874149u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_017() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_17")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_17"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819324978878u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_018() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_18")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_18"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325083607u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_019() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_19")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_19"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325188336u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_020() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_20")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_20"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325293065u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_021() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_21")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_21"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325397794u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_022() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_22")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_22"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325502523u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_023() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_23")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_23"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325607252u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_024() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_24")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_24"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325711981u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_025() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_25")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_25"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325816710u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_026() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_26")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_26"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819325921439u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_027() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_27")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_27"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326026168u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_028() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_28")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_28"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326130897u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_029() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_29")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_29"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326235626u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_030() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_30")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_30"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326340355u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_031() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_31")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_31"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326445084u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_032() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_32")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_32"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326549813u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_033() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_33")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_33"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326654542u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_034() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_34")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_34"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326759271u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_035() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_35")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_35"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326864000u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_036() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_36")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_36"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819326968729u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_037() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_37")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_37"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327073458u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_038() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_38")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_38"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327178187u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_039() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_39")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_39"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327282916u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_040() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_40")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_40"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327387645u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_041() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_41")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_41"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327492374u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_042() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_42")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_42"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327597103u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_043() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_43")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_43"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327701832u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_044() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_44")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_44"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327806561u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_045() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_45")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_45"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819327911290u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_046() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_46")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_46"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328016019u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_047() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_47")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_47"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328120748u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_048() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_48")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_48"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328225477u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_049() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_49")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_49"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328330206u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_050() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_50")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_50"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328434935u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_051() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_51")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_51"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328539664u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_052() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_52")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_52"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328644393u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_053() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_53")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_53"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328749122u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_054() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_54")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_54"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328853851u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_055() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_55")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_55"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819328958580u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_056() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_56")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_56"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819329063309u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_057() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_57")).unwrap();
    if 0 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_57"));
    } else if 0 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819329168038u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_058() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_58")).unwrap();
    if 1 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_58"));
    } else if 1 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819329272767u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}

#[test]
fn exporter_roundtrip_and_malformed_fuzz_safety_059() {
    let mut s = PresentationSession::new_widescreen_16x9().unwrap();
    s.add_preset_shape(0, PresetId::RECT, Emu(914_400), Emu(914_400), Emu(2_743_200), Emu(1_828_800), Some(RgbColor { r: 59, g: 130, b: 246 }), Some("Export_59")).unwrap();
    if 2 == 0 {
        let html = s.export_standalone_html_player().unwrap();
        assert!(html.contains("<svg") && html.contains("Export_59"));
    } else if 2 == 1 {
        let odp = s.export_odp_bytes().unwrap();
        assert!(odp.len() > 400);
    }
    let mut raw = s.export_pptx().unwrap();
    let mut rng: u64 = 11400714819329377496u64;
    for _ in 0..4 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let pos = (rng as usize) % raw.len();
        raw[pos] ^= ((rng >> 32) & 0xFF) as u8;
    }
    if let Ok(fuzzed) = PresentationSession::open(&raw, ArchiveLimits::default()) {
        for idx in 0..fuzzed.slide_count() {
            let _ = fuzzed.render_slide_svg(idx);
        }
    }
}
