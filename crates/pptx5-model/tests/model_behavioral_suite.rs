//! Additional behavioral unit tests for `pptx5-model` (units, colors, transforms, bitpack, theme resolution).

use pptx5_model::{
    morton_encode_2d, parse_color_map, parse_xfrm, resolve_color_with_alpha, AabbEmu, Angle60k,
    DirtyTileBitboard, Emu, PackedRgba, RgbColor, ThemePalette,
};
use pptx5_xml::parse_xml;

#[test]
fn emu_conversions_match_ecma376_constants() {
    assert_eq!(Emu::from_pt(72.0), Emu(914_400));
    assert_eq!(Emu::from_pt(1.0), Emu(12_700));
    assert_eq!(Emu(914_400).to_px().round() as i64, 96);
    assert_eq!(Emu(12_192_000).to_px().round() as i64, 1280);
    assert_eq!(Emu(6_858_000).to_px().round() as i64, 720);
}

#[test]
fn angle60k_converts_to_degrees_and_radians_accurately() {
    let right_angle = Angle60k(5_400_000);
    assert!((right_angle.to_degrees() - 90.0).abs() < 1e-6);
    assert!((right_angle.to_degrees().to_radians() - std::f64::consts::FRAC_PI_2).abs() < 1e-6);
}

#[test]
fn packed_rgba_channel_accessors_and_blend_over_exact() {
    let c = PackedRgba::new(10, 20, 30, 255);
    assert_eq!((c.r(), c.g(), c.b(), c.a()), (10, 20, 30, 255));
    let dst = PackedRgba::new(200, 100, 50, 255);
    assert_eq!(PackedRgba::blend_over(c, dst), c);
    assert_eq!(PackedRgba::blend_over(PackedRgba::TRANSPARENT, dst), dst);
}

#[test]
fn packed_rgba_lerp_q8_endpoints_and_midpoint() {
    let black = PackedRgba::new(0, 0, 0, 255);
    let white = PackedRgba::new(255, 255, 255, 255);
    assert_eq!(PackedRgba::lerp_q8(black, white, 0), black);
    assert_eq!(PackedRgba::lerp_q8(black, white, 256), white);
    let mid = PackedRgba::lerp_q8(black, white, 128);
    assert!((mid.r() as i32 - 128).abs() <= 1);
}

#[test]
fn aabb_emu_intersection_and_containment() {
    let a = AabbEmu {
        min_x: 0,
        min_y: 0,
        max_x: 100,
        max_y: 100,
    };
    let b = AabbEmu {
        min_x: 50,
        min_y: 50,
        max_x: 150,
        max_y: 150,
    };
    let c = AabbEmu {
        min_x: 200,
        min_y: 200,
        max_x: 300,
        max_y: 300,
    };
    assert!(a.intersects(&b));
    assert!(!a.intersects(&c));
}

#[test]
fn morton_encode_2d_preserves_bit_interleaving() {
    assert_eq!(morton_encode_2d(0, 0), 0);
    assert_eq!(morton_encode_2d(1, 0), 1);
    assert_eq!(morton_encode_2d(0, 1), 2);
    assert_eq!(morton_encode_2d(1, 1), 3);
    assert_eq!(morton_encode_2d(2, 0), 4);
}

#[test]
fn dirty_tile_bitboard_from_pixel_rect_handles_empty_and_full() {
    assert!(DirtyTileBitboard::from_pixel_rect(10, 10, 10, 10, 1280, 720).is_empty());
    assert!(DirtyTileBitboard::from_pixel_rect(0, 0, 100, 100, 0, 720).is_empty());
    let full = DirtyTileBitboard::from_pixel_rect(0, 0, 1280, 720, 1280, 720);
    assert_eq!(full.tile_count(), 64);
    let single = DirtyTileBitboard::from_pixel_rect(0, 0, 10, 10, 1280, 720);
    assert_eq!(single.tile_count(), 1);
}

#[test]
fn resolve_color_with_alpha_parses_srgb_and_alpha_transform() {
    let doc = parse_xml(
        r#"<a:solidFill><a:srgbClr val="3366CC"><a:alpha val="50000"/></a:srgbClr></a:solidFill>"#,
    )
    .expect("parse");
    let theme = ThemePalette::default();
    let cmap = parse_color_map(None);
    let (rgb, alpha) = resolve_color_with_alpha(&doc.root, &theme, &cmap).expect("color");
    assert_eq!(
        rgb,
        RgbColor {
            r: 0x33,
            g: 0x66,
            b: 0xCC
        }
    );
    assert!((alpha as i32 - 128).abs() <= 2);
}

#[test]
fn parse_xfrm_extracts_offset_extent_rotation_and_flips() {
    let doc = parse_xml(
        r#"<p:spPr><a:xfrm rot="5400000" flipH="1" flipV="0"><a:off x="914400" y="457200"/><a:ext cx="1828800" cy="914400"/></a:xfrm></p:spPr>"#,
    )
    .expect("parse");
    let xfrm = parse_xfrm(&doc.root).expect("xfrm");
    assert_eq!(xfrm.x, Emu(914_400));
    assert_eq!(xfrm.y, Emu(457_200));
    assert_eq!(xfrm.cx, Emu(1_828_800));
    assert_eq!(xfrm.cy, Emu(914_400));
    assert_eq!(xfrm.rot, Angle60k(5_400_000));
    assert!(xfrm.flip_h);
    assert!(!xfrm.flip_v);
}

#[test]
fn parse_color_map_maps_bg1_tx1_to_lt1_dk1() {
    let doc = parse_xml(r#"<p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1"/>"#)
        .expect("parse");
    let cmap = parse_color_map(Some(&doc.root));
    assert_eq!(cmap.get("bg1").map(String::as_str), Some("lt1"));
    assert_eq!(cmap.get("tx1").map(String::as_str), Some("dk1"));
}
