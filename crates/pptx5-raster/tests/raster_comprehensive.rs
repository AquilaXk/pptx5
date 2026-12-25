//! Comprehensive behavioral integration tests for `pptx5-raster`:
//! - `SlideBackgroundShader`: solid, linear gradient, pattern, and tile UV remapping
//! - `blip_filters`: aspect-fitted subrects and full DrawingML blip filter chain
//! - `png_codec`: round-trip encoding/decoding + Fail-Closed truncation/CRC guards
//! - `image_codecs`: valid synthetic 24-bit BMP decoding + Fail-Closed malformed BMP/GIF/JPEG/TIFF
//! - `vector_media`: SVG rasterization, WMF/EMF magic detection, and Fail-Closed corrupt inputs
//! - `shape3d_shader`: Blinn-Phong lighting and 3D camera projector invariants
//! - `webgpu_batch`: flat NDC triangle batch compilation & WGSL shader invariants
//! - `color_management`: ICC header parsing, working-space sRGB conversion, Bayer 4x4 dithering,
//!   median-cut quantization, and `compare_raster_surfaces` parity metrics
//! - `canvas_svg_painter` & `effects_pipeline`: SDF shapes, conic gradient, resampling, blur, glow, reflection.

use pptx5_geom::{compile_preset_into_arena, PathArena, PresetId};
use pptx5_layout::CompiledSceneNode;
use pptx5_model::{
    AabbEmu, Affine2D, BlipFilter, Camera3DSpec, CropRectPct, Emu, FillStyle, GlowSpec,
    GradientKind, GradientStop, InnerShadowSpec, LightRigDirection, LightRigSpec, LightRigType,
    OverlayBlendMode, PackedRgba, PixelScissor, PresetCameraType, PresetMaterialType,
    ReflectionSpec, RgbColor, ShapeFlags, StrokeStyle, TextBodyProps, ThreeDProperties,
    TileFlipMode, Transform2D,
};
use pptx5_raster::vector_media::{is_emf_magic, is_likely_svg, is_wmf_magic};
use pptx5_raster::{
    apply_bayer4x4_dither, apply_blip_filter_chain, apply_glow_onto_surface,
    apply_inner_shadow_in_place, apply_reflection_onto_surface, blur_rgba_buffer_q16,
    build_camera_projector_for_shape, compare_raster_surfaces, compile_webgpu_batch,
    compute_aspect_fitted_subrect, compute_interior_distance_field, convert_working_space_to_srgb,
    decode_bmp_rgba, decode_emf_rgba, decode_gif_rgba, decode_image_rgba, decode_jpeg_rgba,
    decode_png_rgba, decode_svg_rgba, decode_svg_rgba_sized, decode_tiff_rgba, decode_wmf_rgba,
    draw_sdf_capsule_line, draw_sdf_ring_arc, draw_sdf_rounded_rect, encode_png_rgba,
    evaluate_blinn_phong_rgb, evaluate_gradient_t, fill_alpha_checkerboard,
    parse_icc_profile_header, quantize_surface_median_cut, remap_gradient_tile_uv,
    resample_rgba_image, sample_conic_gradient, sdf_capsule, sdf_rounded_rect, sdf_to_coverage_q8,
    DecodedImage, ImageResampleFilter, RasterSurface, RgbWorkingSpace, SlideBackgroundShader,
    WGSL_SLIDE_SHADER,
};
use std::collections::HashMap;

#[test]
fn background_shader_renders_solid_linear_gradient_and_pattern_fills() {
    let w = 64u32;
    let h = 36u32;
    let sw = Emu::from_px(w as f64);
    let sh = Emu::from_px(h as f64);
    let media: HashMap<String, DecodedImage> = HashMap::new();
    let full = PixelScissor::full(w, h);

    let solid = SlideBackgroundShader::solid(
        RgbColor {
            r: 24,
            g: 48,
            b: 96,
        },
        sw,
        sh,
    );
    assert_eq!(
        solid.flat_color_or_fallback(),
        RgbColor {
            r: 24,
            g: 48,
            b: 96
        }
    );
    let mut surf = RasterSurface::new(w, h, PackedRgba::WHITE);
    solid.shade_surface(&mut surf, full, &media, 96.0);
    assert_eq!(surf.pixels[0], PackedRgba::new(24, 48, 96, 255));
    assert_eq!(
        surf.pixels[(w * h - 1) as usize],
        PackedRgba::new(24, 48, 96, 255)
    );

    let grad = SlideBackgroundShader::new(
        FillStyle::Gradient {
            stops: vec![
                GradientStop {
                    pos_100k: 0,
                    color: RgbColor { r: 255, g: 0, b: 0 },
                    alpha: 255,
                },
                GradientStop {
                    pos_100k: 100_000,
                    color: RgbColor { r: 0, g: 0, b: 255 },
                    alpha: 255,
                },
            ],
            kind: GradientKind::Linear {
                angle_60k: 0,
                scaled: true,
            },
        },
        RgbColor::WHITE,
        sw,
        sh,
    );
    grad.shade_surface(&mut surf, full, &media, 96.0);
    let left_px = surf.pixels[(h / 2 * w + 1) as usize];
    let right_px = surf.pixels[(h / 2 * w + w - 2) as usize];
    assert!(left_px.r() > 220 && left_px.b() < 40);
    assert!(right_px.b() > 220 && right_px.r() < 40);

    let patt = SlideBackgroundShader::new(
        FillStyle::Pattern {
            preset: "pct50".to_string(),
            fg: RgbColor::BLACK,
            bg: RgbColor::WHITE,
            bitboard_8x8: pptx5_model::pattern_bitboard_8x8("pct50"),
        },
        RgbColor::WHITE,
        sw,
        sh,
    );
    patt.shade_surface(&mut surf, full, &media, 96.0);
    let blacks = surf
        .pixels
        .iter()
        .filter(|&&p| p == PackedRgba::BLACK)
        .count();
    let whites = surf
        .pixels
        .iter()
        .filter(|&&p| p == PackedRgba::WHITE)
        .count();
    assert!(blacks > 500 && whites > 500);

    let lin = GradientKind::Linear {
        angle_60k: 0,
        scaled: true,
    };
    assert!((evaluate_gradient_t(0.0, 0.5, 64.0, 36.0, lin) - 0.0).abs() < 1e-6);
    assert!((evaluate_gradient_t(1.0, 0.5, 64.0, 36.0, lin) - 1.0).abs() < 1e-6);
    let (u, v) = remap_gradient_tile_uv(1.25, 1.75, CropRectPct::default(), TileFlipMode::XY);
    assert!((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v));
}

#[test]
fn blip_filters_chain_and_aspect_fitted_subrect() {
    let img = DecodedImage {
        width: 8,
        height: 8,
        pixels: vec![PackedRgba::new(200, 100, 40, 255); 64],
    };
    let filters = [
        BlipFilter::Grayscale,
        BlipFilter::Luminance {
            bright_100k: 10_000,
            contrast_100k: 0,
        },
        BlipFilter::AlphaModFix { amt_100k: 50_000 },
        BlipFilter::FillOverlay {
            blend: OverlayBlendMode::Over,
            rgb: RgbColor {
                r: 0,
                g: 128,
                b: 255,
            },
            alpha: 128,
        },
    ];
    let step1 = apply_blip_filter_chain(&img, &filters[..3], 96.0 / 914_400.0);
    let after_alpha = step1.pixels[0];
    assert!(
        (after_alpha.a() as i32 - 128).abs() <= 2,
        "50% alphaModFix must halve alpha (got {})",
        after_alpha.a()
    );
    let step2 = apply_blip_filter_chain(&step1, &filters[3..], 96.0 / 914_400.0);
    let p = step2.pixels[0];
    assert!(p.b() > p.r(), "blue overlay shifts blue above red");

    let (sx, sy, sw, sh) =
        compute_aspect_fitted_subrect(100.0, 100.0, 200, 100, CropRectPct::default(), true);
    assert!((sw - 100.0).abs() < 1e-6);
    assert!((sh - 50.0).abs() < 1e-6);
    assert!((sx - 0.0).abs() < 1e-6 && (sy - 25.0).abs() < 1e-6);
}

#[test]
fn png_codec_roundtrip_and_fail_closed_corruption_detection() {
    let mut surf = RasterSurface::new(32, 24, PackedRgba::TRANSPARENT);
    for y in 0..24 {
        for x in 0..32 {
            surf.pixels[(y * 32 + x) as usize] = PackedRgba::new(
                (x * 8) as u8,
                (y * 10) as u8,
                ((x + y) * 4) as u8,
                if (x + y) % 2 == 0 { 255 } else { 180 },
            );
        }
    }
    let png = encode_png_rgba(surf.width, surf.height, &surf.pixels).expect("encode PNG");
    let decoded = decode_png_rgba(&png).expect("decode encoded PNG");
    assert_eq!((decoded.width, decoded.height), (32, 24));
    assert_eq!(decoded.pixels, surf.pixels);

    assert!(decode_png_rgba(&png[..12]).is_none());
    let mut bad_sig = png.clone();
    bad_sig[0] = 0x00;
    assert!(decode_png_rgba(&bad_sig).is_none());
    let mut bad_crc = png.clone();
    let mid = bad_crc.len() / 2;
    bad_crc[mid] ^= 0xFF;
    assert!(decode_png_rgba(&bad_crc).is_none());
}

#[test]
fn image_codecs_decode_synthetic_bmp_and_fail_closed_on_malformed_formats() {
    let mut bmp = vec![0u8; 54 + 16];
    bmp[0] = b'B';
    bmp[1] = b'M';
    let file_size = bmp.len() as u32;
    bmp[2..6].copy_from_slice(&file_size.to_le_bytes());
    bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
    bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
    bmp[18..22].copy_from_slice(&2i32.to_le_bytes());
    bmp[22..26].copy_from_slice(&2i32.to_le_bytes());
    bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
    bmp[28..30].copy_from_slice(&24u16.to_le_bytes());
    bmp[54..60].copy_from_slice(&[255, 0, 0, 0, 255, 0]);
    bmp[62..68].copy_from_slice(&[0, 0, 255, 255, 255, 255]);

    let decoded = decode_bmp_rgba(&bmp).expect("decode valid 24-bit BMP");
    assert_eq!((decoded.width, decoded.height), (2, 2));
    assert_eq!(decoded.pixels[0], PackedRgba::new(255, 0, 0, 255));
    assert_eq!(decoded.pixels[1], PackedRgba::WHITE);
    assert_eq!(decoded.pixels[2], PackedRgba::new(0, 0, 255, 255));
    assert_eq!(decoded.pixels[3], PackedRgba::new(0, 255, 0, 255));
    assert!(decode_image_rgba(&bmp).is_some());

    let garbage = b"not a valid image payload at all";
    assert!(decode_bmp_rgba(garbage).is_none());
    assert!(decode_gif_rgba(garbage).is_none());
    assert!(decode_jpeg_rgba(garbage).is_none());
    assert!(decode_tiff_rgba(garbage).is_none());
    assert!(decode_image_rgba(garbage).is_none());
}

#[test]
fn vector_media_svg_rasterization_and_wmf_emf_magic_fail_closed() {
    let svg = concat!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 60" width="100" height="60">"##,
        r##"<rect x="0" y="0" width="100" height="60" fill="#FFFFFF"/>"##,
        r##"<rect x="10" y="10" width="40" height="40" fill="#CC2222"/>"##,
        r##"<circle cx="75" cy="30" r="18" fill="#2244CC"/>"##,
        r##"</svg>"##
    )
    .as_bytes();
    assert!(is_likely_svg(svg));
    assert!(!is_wmf_magic(svg));
    assert!(!is_emf_magic(svg));

    let img = decode_svg_rgba(svg).expect("decode SVG");
    assert_eq!(img.width, 256);
    assert!((img.height as i32 - 154).abs() <= 1);
    let red_px = img.pixels[((img.height / 2) * img.width + (img.width / 4)) as usize];
    let blue_px = img.pixels[((img.height / 2) * img.width + (img.width * 3 / 4)) as usize];
    assert!(red_px.r() > 180 && red_px.b() < 60);
    assert!(blue_px.b() > 180 && blue_px.r() < 60);

    let sized = decode_svg_rgba_sized(svg, 128).expect("decode sized SVG");
    assert_eq!(sized.width, 128);
    assert!(sized.height < sized.width);

    assert!(decode_wmf_rgba(b"not wmf").is_none());
    assert!(decode_emf_rgba(b"not emf").is_none());
    let mut fake_emf = vec![0u8; 88];
    fake_emf[0..4].copy_from_slice(&1u32.to_le_bytes());
    fake_emf[40..44].copy_from_slice(b" EMF");
    assert!(is_emf_magic(&fake_emf));
    assert!(decode_emf_rgba(&fake_emf[..40]).is_none());
    assert!(decode_emf_rgba(&fake_emf).is_some());
}

#[test]
fn shape3d_shader_blinn_phong_and_camera_projector() {
    let rig = LightRigSpec {
        rig: LightRigType::ThreePt,
        dir: LightRigDirection::TopLeft,
        rot_override: None,
    }
    .evaluate();
    let mat = PresetMaterialType::Plastic.coefficients();
    let base = PackedRgba::new(60, 120, 210, 255);

    let front = evaluate_blinn_phong_rgb(base, [0.0, 0.0, 1.0], &rig, &mat, 0.0);
    let side = evaluate_blinn_phong_rgb(base, [0.95, 0.0, 0.31], &rig, &mat, 0.5);
    assert_ne!(
        front, side,
        "different surface normals must yield distinct shading"
    );
    assert_eq!(
        evaluate_blinn_phong_rgb(PackedRgba::TRANSPARENT, [0.0, 0.0, 1.0], &rig, &mat, 0.0),
        PackedRgba::TRANSPARENT
    );

    let props = ThreeDProperties {
        camera: Camera3DSpec {
            preset: PresetCameraType::PerspectiveFront,
            fov_60k: Some(2_700_000),
            zoom_100k: 100_000,
            rot_override: None,
        },
        ..Default::default()
    };
    let proj = build_camera_projector_for_shape(&props, 200.0, 120.0, 96.0 / 914_400.0);
    let (px, py, pz) = proj.project_local_point(0.0, 0.0, 0.0);
    assert!(px.is_finite() && py.is_finite() && pz.is_finite());
}

#[test]
fn webgpu_batch_compiles_scene_nodes_into_ndc_triangles_and_wgsl_shader() {
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    assert!(WGSL_SLIDE_SHADER.contains("@fragment"));

    let mut arena = PathArena::with_capacity(64, 512);
    let rect_ref = compile_preset_into_arena(PresetId::RECT, 2_743_200, 1_828_800, &[], &mut arena);
    let node = CompiledSceneNode {
        id: 1,
        z_order: 0,
        name: "Box".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(2_743_200), Emu(1_828_800)),
        local_xfrm: Transform2D::default(),
        world_affine: Affine2D::translation(914_400.0, 914_400.0),
        world_aabb: AabbEmu {
            min_x: 914_400,
            min_y: 914_400,
            max_x: 3_657_600,
            max_y: 2_743_200,
        },
        preset_name: "rect".to_string(),
        path_ref: Some(rect_ref),
        fill: FillStyle::solid_opaque(RgbColor {
            r: 40,
            g: 120,
            b: 220,
        }),
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(12_700))),
        shadow: None,
        extra_effects: Default::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };

    let batch = compile_webgpu_batch(
        (Emu(12_192_000), Emu(6_858_000)),
        RgbColor::WHITE,
        &[node],
        &arena,
        96.0,
    );
    assert!(batch.vertex_count() >= 4);
    assert!(batch.triangle_count() >= 2);
    assert!(batch.draw_call_count() >= 1);
    for chunk in batch.vertices_f32.chunks_exact(6) {
        assert!(chunk[0] >= -1.05 && chunk[0] <= 1.05);
        assert!(chunk[1] >= -1.05 && chunk[1] <= 1.05);
    }
}

#[test]
fn color_management_effects_and_sdf_painter_primitives() {
    let srgb = convert_working_space_to_srgb(
        RgbColor {
            r: 200,
            g: 120,
            b: 40,
        },
        RgbWorkingSpace::DisplayP3,
    );
    assert!(srgb.r >= 180);

    let mut icc = vec![0u8; 128];
    icc[0..4].copy_from_slice(&128u32.to_be_bytes());
    icc[16..20].copy_from_slice(b"RGB ");
    icc[36..40].copy_from_slice(b"acsp");
    let hdr = parse_icc_profile_header(&icc).expect("parse synthetic ICC header");
    assert_eq!(hdr.profile_size, 128);
    assert!(parse_icc_profile_header(b"short").is_none());

    let mut surf_a = RasterSurface::new(48, 48, PackedRgba::WHITE);
    let sc = PixelScissor::full(48, 48);
    fill_alpha_checkerboard(
        &mut surf_a,
        8,
        RgbColor::WHITE,
        RgbColor {
            r: 230,
            g: 230,
            b: 230,
        },
    );
    draw_sdf_rounded_rect(
        &mut surf_a,
        6.0,
        6.0,
        36.0,
        24.0,
        6.0,
        Some(PackedRgba::new(30, 100, 210, 255)),
        Some((PackedRgba::BLACK, 1.5)),
        sc,
    );
    draw_sdf_capsule_line(
        &mut surf_a,
        8.0,
        40.0,
        40.0,
        40.0,
        3.0,
        PackedRgba::new(200, 40, 40, 255),
        sc,
    );
    draw_sdf_ring_arc(
        &mut surf_a,
        24.0,
        24.0,
        10.0,
        14.0,
        0.0,
        std::f64::consts::PI,
        PackedRgba::new(20, 160, 80, 255),
        sc,
    );
    assert!(sdf_rounded_rect(0.0, 0.0, 0.0, 0.0, 10.0, 10.0, 2.0) < 0.0);
    assert!(sdf_capsule(5.0, 0.0, 0.0, 0.0, 10.0, 0.0, 2.0) < 0.0);
    assert_eq!(sdf_to_coverage_q8(-5.0, 1.0), 256);
    assert_eq!(sdf_to_coverage_q8(5.0, 1.0), 0);

    let conic = sample_conic_gradient(
        &[
            GradientStop {
                pos_100k: 0,
                color: RgbColor { r: 255, g: 0, b: 0 },
                alpha: 255,
            },
            GradientStop {
                pos_100k: 100_000,
                color: RgbColor { r: 0, g: 0, b: 255 },
                alpha: 255,
            },
        ],
        0.75,
        0.5,
        0.0,
    );
    assert_eq!(conic.a(), 255);

    let mut surf_b = RasterSurface::new(48, 48, PackedRgba::WHITE);
    surf_b.pixels.copy_from_slice(&surf_a.pixels);
    let exact = compare_raster_surfaces(&surf_a, &surf_b);
    assert!((exact.exact_0lsb_pct - 100.0).abs() < 1e-6);
    assert!((exact.mae - 0.0).abs() < 1e-6);

    apply_bayer4x4_dither(&mut surf_b, 4);
    let q = quantize_surface_median_cut(&surf_a, 16, true);
    assert!(q.palette.len() <= 16 && q.indices.len() == 48 * 48);

    let down = resample_rgba_image(
        &surf_a.pixels,
        48,
        48,
        24,
        24,
        ImageResampleFilter::Bilinear,
    );
    assert_eq!(down.len(), 24 * 24);

    let mut layer = vec![PackedRgba::TRANSPARENT; 32 * 32];
    let mut alpha_mask = vec![0u8; 32 * 32];
    for y in 8..24 {
        for x in 8..24 {
            layer[y * 32 + x] = PackedRgba::new(80, 120, 200, 255);
            alpha_mask[y * 32 + x] = 255;
        }
    }
    let dist = compute_interior_distance_field(&alpha_mask, 32, 32);
    assert!(dist[16 * 32 + 16] > dist[8 * 32 + 8]);

    let mut blurred = layer.clone();
    blur_rgba_buffer_q16(&mut blurred, 32, 32, 2.0);
    assert!(blurred[7 * 32 + 16].a() > 0);

    let inner_spec = InnerShadowSpec {
        color: RgbColor::BLACK,
        alpha: 180,
        blur_rad: Emu::from_px(3.0),
        dist: Emu::from_px(2.0),
        dir_60k: 2_700_000,
    };
    apply_inner_shadow_in_place(&mut layer, 32, 32, &inner_spec, 96.0 / 914_400.0);

    let mut canvas = RasterSurface::new(48, 48, PackedRgba::WHITE);
    let glow_spec = GlowSpec {
        color: RgbColor {
            r: 255,
            g: 180,
            b: 0,
        },
        alpha: 200,
        rad: Emu::from_px(4.0),
    };
    apply_glow_onto_surface(
        &mut canvas,
        &layer,
        (8, 8, 32, 32),
        &glow_spec,
        96.0 / 914_400.0,
        sc,
    );
    let refl_spec = ReflectionSpec {
        blur_rad: Emu::from_px(1.0),
        dist: Emu::from_px(2.0),
        start_alpha_100k: 60_000,
        end_alpha_100k: 0,
        end_pos_100k: 50_000,
    };
    apply_reflection_onto_surface(
        &mut canvas,
        &layer,
        (8, 8, 32, 32),
        &refl_spec,
        96.0 / 914_400.0,
        sc,
    );
    assert!(canvas.pixels.iter().any(|&p| p != PackedRgba::WHITE));
}
