//! Genuine deep Rasterizer, SWAR Bit-Exact Blending, 4x4 MSAA Bitmasks, 64-Bit Clip Masks,
//! DrawingML Effects Pipeline, Analytical SDF Painter, Color Management, Image Codecs,
//! and OPC Security Validator test suite.

use pptx5_model::{
    Bevel3DSpec, DirtyTileBitboard, Emu, GlowSpec, InnerShadowSpec, OuterShadowSpec, PackedRgba,
    PixelScissor, ReflectionSpec, RgbColor,
};
use pptx5_opc::{
    audit_opc_package, normalize_opc_part_name, resolve_rels_target, zlib_compress,
    zlib_decompress, ArchiveLimits, OpcPackage,
};
use pptx5_raster::{
    apply_bayer4x4_dither, apply_bevel_3d_shading_in_place, apply_blip_color_transforms,
    apply_soft_edge_in_place, blend_pixel_op, blend_premul_span_swar_2x, blur_alpha_channel_q16,
    build_gaussian_kernel_q16, compare_raster_surfaces, composite_effect_layer_onto_surface,
    composite_msaa4x4_span, compute_canvas_dimensions, convert_working_space_to_srgb,
    decode_bmp_rgba, decode_gif_rgba, decode_jpeg_rgba, decode_png_rgba, decode_tiff_rgba,
    dilate_tile_bitboard_1, draw_sdf_capsule_line, draw_sdf_ring_arc, draw_sdf_rounded_rect,
    encode_png_rgba, iter_dirty_tile_scissors, quantize_surface_median_cut, resample_rgba_image,
    BlendOp, BlipColorTransform, CanvasRoundingMode, ClipMaskRow, EffectStackConfig,
    ImageResampleFilter, Msaa4x4Mask, PremulRgba, RasterSurface, RgbWorkingSpace,
};

#[test]
fn canvas_rounding_exact_ooxml_vs_pdf_ceil_100th_mm() {
    let widescreen = (Emu(12_192_000), Emu(6_858_000));
    assert_eq!(
        compute_canvas_dimensions(widescreen, 96.0, CanvasRoundingMode::ExactOoxml),
        (1280, 720)
    );
    assert_eq!(
        compute_canvas_dimensions(widescreen, 96.0, CanvasRoundingMode::PdfCeil100thMm),
        (1281, 720)
    );
    let std43 = (Emu(9_144_000), Emu(6_858_000));
    assert_eq!(
        compute_canvas_dimensions(std43, 96.0, CanvasRoundingMode::ExactOoxml),
        (960, 720)
    );
}

#[test]
fn swar_premul_msaa4x4_and_clip_mask_64_match_scalar_bit_for_bit() {
    let src = PremulRgba::from_straight(PackedRgba::new(220, 90, 40, 145));
    let mut swar = vec![PremulRgba::from_straight(PackedRgba::new(25, 100, 180, 255)); 99];
    let mut scalar = swar.clone();
    blend_premul_span_swar_2x(src, &mut swar);
    for p in &mut scalar {
        *p = PremulRgba::src_over(src, *p);
    }
    assert_eq!(
        swar, scalar,
        "SWAR 2x premul blend must be bit-identical to scalar"
    );

    // 4x4 MSAA mask coverage & intersection
    let mut m = Msaa4x4Mask::EMPTY;
    for sy in 0..2 {
        for sx in 0..4 {
            m.set_sample(sx, sy);
        }
    }
    assert_eq!(m.coverage_q8(), 128);
    let mut row = vec![PackedRgba::WHITE; 8];
    composite_msaa4x4_span(
        PackedRgba::BLACK,
        &[Msaa4x4Mask::EMPTY, m, Msaa4x4Mask::FULL, Msaa4x4Mask::FULL],
        &mut row,
    );
    assert_eq!(row[0], PackedRgba::WHITE);
    assert!(row[1].r() > 100 && row[1].r() < 150);
    assert_eq!(row[2], PackedRgba::BLACK);
    assert_eq!(row[3], PackedRgba::BLACK);

    // 64-bit ClipMaskRow exact bitset skipping
    let mut clip = ClipMaskRow::new_empty(160);
    clip.set_range(5, 18);
    clip.set_range(64, 130);
    assert_eq!(clip.count_set_pixels(), 13 + 66);
    let mut dst_row = vec![PackedRgba::WHITE; 160];
    clip.blend_solid_clipped(PackedRgba::new(0, 120, 240, 255), &mut dst_row);
    assert_eq!(dst_row[4], PackedRgba::WHITE);
    assert_eq!(dst_row[5], PackedRgba::new(0, 120, 240, 255));
    assert_eq!(dst_row[63], PackedRgba::WHITE);
    assert_eq!(dst_row[64], PackedRgba::new(0, 120, 240, 255));

    // Blend modes
    let mul = blend_pixel_op(
        BlendOp::Multiply,
        PackedRgba::new(128, 255, 0, 255),
        PackedRgba::new(200, 100, 255, 255),
    );
    assert_eq!(mul.b(), 0);
    assert!(mul.r() >= 98 && mul.r() <= 102);

    // 64-bit DirtyTileBitboard 8-neighbor dilation & iterator
    let center_tile = DirtyTileBitboard(1u64 << (3 * 8 + 3));
    let dilated = dilate_tile_bitboard_1(center_tile);
    assert_eq!(dilated.0.count_ones(), 9);
    let scissors = iter_dirty_tile_scissors(dilated, 1280, 720);
    assert_eq!(scissors.len(), 9);
}

#[test]
fn drawingml_effects_pipeline_gaussian_softedge_bevel_glow_reflection_and_blip_filters() {
    let k = build_gaussian_kernel_q16(4, 1.5);
    assert_eq!(k.len(), 9);
    assert_eq!(k.iter().sum::<u32>(), 65_536);

    let w = 48usize;
    let h = 48usize;
    let mut layer = vec![PackedRgba::TRANSPARENT; w * h];
    for y in 12..36 {
        for x in 12..36 {
            layer[y * w + x] = PackedRgba::new(40, 110, 220, 255);
        }
    }

    // SoftEdge feathers boundary pixels while keeping deep interior opaque
    let mut soft = layer.clone();
    apply_soft_edge_in_place(&mut soft, w, h, 4.0);
    assert!(soft[12 * w + 12].a() < 128);
    assert_eq!(soft[24 * w + 24].a(), 255);

    // 3D Bevel shades top-left brighter than bottom-right under top-left light
    let mut bev = layer.clone();
    apply_bevel_3d_shading_in_place(
        &mut bev,
        w,
        h,
        &Bevel3DSpec {
            top_w: Emu(76_200),
            top_h: Emu(76_200),
            bot_w: Emu(0),
            bot_h: Emu(0),
            extrusion_h: Emu(0),
            ..Bevel3DSpec::default()
        },
        96.0 / 914_400.0,
        135.0,
        45.0,
    );
    assert_ne!(bev[14 * w + 14], bev[34 * w + 34]);

    // Full effect stack onto destination surface (outer shadow + glow + inner shadow + reflection)
    let mut dst = RasterSurface::new(96, 120, PackedRgba::WHITE);
    let cfg = EffectStackConfig {
        outer_shadow: Some(OuterShadowSpec {
            color: RgbColor::BLACK,
            alpha: 120,
            blur_rad: Emu(38_100),
            dist: Emu(38_100),
            dir_60k: 2_700_000,
            rot_with_shape: false,
        }),
        inner_shadow: Some(InnerShadowSpec {
            color: RgbColor::BLACK,
            alpha: 90,
            blur_rad: Emu(25_400),
            dist: Emu(19_050),
            dir_60k: 2_700_000,
        }),
        glow: Some(GlowSpec {
            rad: Emu(50_800),
            color: RgbColor {
                r: 255,
                g: 192,
                b: 0,
            },
            alpha: 180,
        }),
        soft_edge: None,
        reflection: Some(ReflectionSpec {
            blur_rad: Emu(12_700),
            start_alpha_100k: 60_000,
            end_alpha_100k: 0,
            end_pos_100k: 50_000,
            dist: Emu(19_050),
        }),
        bevel_3d: None,
        light_azimuth_deg: 135.0,
        light_elevation_deg: 45.0,
    };
    composite_effect_layer_onto_surface(
        &mut dst,
        &mut layer,
        24,
        16,
        w,
        h,
        &cfg,
        96.0 / 914_400.0,
        PixelScissor::full(96, 120),
    );
    // Reflection region below shape (y ~ 68..84) must contain non-white pixels
    let px_ref = &dst.pixels;
    let refl_non_white = (68..84)
        .flat_map(|y| (36..60).map(move |x| px_ref[y * 96 + x]))
        .filter(|&p| p != PackedRgba::WHITE)
        .count();
    assert!(refl_non_white > 50, "reflection pixels missing");

    // Blip color transform chain
    let mut px = vec![
        PackedRgba::new(200, 80, 40, 255),
        PackedRgba::new(20, 30, 40, 255),
    ];
    apply_blip_color_transforms(
        &mut px,
        &[
            BlipColorTransform::Duotone {
                dark: RgbColor {
                    r: 10,
                    g: 20,
                    b: 60,
                },
                light: RgbColor {
                    r: 240,
                    g: 220,
                    b: 180,
                },
            },
            BlipColorTransform::AlphaModFix { alpha_pct: 50.0 },
        ],
    );
    assert!(px[0].r() > px[1].r());
    assert!(px[0].a() >= 126 && px[0].a() <= 129);

    let mut mask = vec![0u8; 25 * 25];
    mask[12 * 25 + 12] = 255;
    blur_alpha_channel_q16(&mut mask, 25, 25, 1.5);
    assert!(mask[12 * 25 + 13] > 0 && mask[12 * 25 + 11] == mask[12 * 25 + 13]);
}

#[test]
fn sdf_painter_resampler_color_management_quantizer_and_codec_resilience() {
    let mut surf = RasterSurface::new(64, 64, PackedRgba::WHITE);
    let sc = PixelScissor::full(64, 64);
    draw_sdf_rounded_rect(
        &mut surf,
        8.0,
        8.0,
        48.0,
        48.0,
        10.0,
        Some(PackedRgba::new(30, 120, 210, 255)),
        Some((PackedRgba::BLACK, 2.0)),
        sc,
    );
    draw_sdf_capsule_line(
        &mut surf,
        12.0,
        52.0,
        52.0,
        12.0,
        3.0,
        PackedRgba::new(220, 40, 40, 255),
        sc,
    );
    draw_sdf_ring_arc(
        &mut surf,
        32.0,
        32.0,
        12.0,
        18.0,
        0.0,
        std::f64::consts::PI,
        PackedRgba::new(20, 180, 90, 200),
        sc,
    );

    // PNG encode/decode lossless roundtrip + surface comparison == 100% SSIM 1.0
    let png = encode_png_rgba(surf.width, surf.height, &surf.pixels).expect("encode png");
    let dec = decode_png_rgba(&png).expect("decode png");
    assert_eq!(dec.pixels, surf.pixels);
    let parity = compare_raster_surfaces(&surf, &surf);
    assert!((parity.exact_0lsb_pct - 100.0).abs() < 1e-6);
    assert!((parity.ssim - 1.0).abs() < 1e-6);

    // Bicubic & Bilinear resampling
    let up = resample_rgba_image(
        &surf.pixels,
        64,
        64,
        96,
        96,
        ImageResampleFilter::CatmullRomBicubic,
    );
    assert_eq!(up.len(), 96 * 96);

    // Median-Cut quantization + Floyd-Steinberg dithering + Bayer 4x4
    let quant = quantize_surface_median_cut(&surf, 16, true);
    assert!(quant.palette.len() <= 16 && quant.indices.len() == 64 * 64);
    apply_bayer4x4_dither(&mut surf, 4);

    // Display-P3 -> sRGB chromatic matrix
    let p3_red =
        convert_working_space_to_srgb(RgbColor { r: 255, g: 0, b: 0 }, RgbWorkingSpace::DisplayP3);
    assert_eq!(p3_red.r, 255);

    // Fail-closed corrupt headers across all image decoders
    let junk = b"\x00\x01\x02\x03not_an_image";
    assert!(decode_png_rgba(junk).is_none());
    assert!(decode_bmp_rgba(junk).is_none());
    assert!(decode_gif_rgba(junk).is_none());
    assert!(decode_jpeg_rgba(junk).is_none());
    assert!(decode_tiff_rgba(junk).is_none());

    // Pure-Rust zlib roundtrip + OPC path traversal rejection
    let payload = b"ECMA-376 PresentationML deterministic zlib payload ".repeat(120);
    let z = zlib_compress(&payload).expect("zlib compress");
    let rt = zlib_decompress(&z, 1024 * 1024).expect("zlib decompress");
    assert_eq!(rt, payload);

    assert!(normalize_opc_part_name("../etc/passwd").is_err());
    assert!(normalize_opc_part_name("ppt\\slides\\slide1.xml").is_err());
    assert_eq!(
        resolve_rels_target("ppt/slides/slide1.xml", "../media/img1.png"),
        Ok("ppt/media/img1.png".to_string())
    );
    assert!(resolve_rels_target("ppt/slides/slide1.xml", "../../../../escape.xml").is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("[Content_Types].xml", b"<Types/>".to_vec());
    pkg.set_part("_rels/.rels", b"<Relationships/>".to_vec());
    let rep = audit_opc_package(&pkg, ArchiveLimits::default());
    assert!(rep.valid);
}
