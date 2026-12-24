use pptx5_geom::{compile_preset_into_arena, PathArena, PresetId};
use pptx5_model::{
    AabbEmu, Affine2D, Angle60k, Emu, ExtraShapeEffects, FillStyle, GradientKind, GradientStop,
    OuterShadowSpec, PackedRgba, PixelScissor, RgbColor, ShapeFlags, StrokeStyle,
    TextBodyProps, Transform2D,
};
use pptx5_opc::{crc32_checksum, zlib_compress, zlib_decompress, ArchiveLimits, OpcPackage};
use pptx5_query::CompiledSceneNode;
use pptx5_raster::{
    compile_webgpu_batch, decode_bmp_rgba, decode_emf_rgba, decode_gif_rgba, decode_image_rgba,
    decode_jpeg_rgba, decode_png_rgba, decode_svg_rgba, decode_tiff_rgba, decode_wmf_rgba,
    encode_png_rgba, rasterize_compiled_scene, WGSL_SLIDE_SHADER,
};
use std::collections::HashMap;

fn build_min_bmp_24(w: u32, h: u32, r: u8, g: u8, b: u8) -> Vec<u8> {
    let row_stride = ((w * 3 + 3) / 4) * 4;
    let img_sz = row_stride * h;
    let file_sz = 54 + img_sz;
    let mut out = Vec::with_capacity(file_sz as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_sz.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&img_sz.to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    for _ in 0..h {
        let mut row = vec![0u8; row_stride as usize];
        for x in 0..(w as usize) {
            row[x * 3] = b;
            row[x * 3 + 1] = g;
            row[x * 3 + 2] = r;
        }
        out.extend_from_slice(&row);
    }
    out
}

#[test]
fn image_codec_png_and_bmp_roundtrip_00() {
    let px = vec![PackedRgba::new(0, 17, 41, 255); 6];
    let png = encode_png_rgba(3, 2, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (3, 2));
    assert_eq!(d_png.pixels[0], PackedRgba::new(0, 17, 41, 255));
    let bmp = build_min_bmp_24(3, 2, 0, 17, 41);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (3, 2));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(0, 17, 41, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_01() {
    let px = vec![PackedRgba::new(29, 70, 130, 255); 12];
    let png = encode_png_rgba(4, 3, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (4, 3));
    assert_eq!(d_png.pixels[0], PackedRgba::new(29, 70, 130, 255));
    let bmp = build_min_bmp_24(4, 3, 29, 70, 130);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (4, 3));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(29, 70, 130, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_02() {
    let px = vec![PackedRgba::new(58, 123, 219, 255); 20];
    let png = encode_png_rgba(5, 4, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (5, 4));
    assert_eq!(d_png.pixels[0], PackedRgba::new(58, 123, 219, 255));
    let bmp = build_min_bmp_24(5, 4, 58, 123, 219);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (5, 4));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(58, 123, 219, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_03() {
    let px = vec![PackedRgba::new(87, 176, 52, 255); 30];
    let png = encode_png_rgba(6, 5, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (6, 5));
    assert_eq!(d_png.pixels[0], PackedRgba::new(87, 176, 52, 255));
    let bmp = build_min_bmp_24(6, 5, 87, 176, 52);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (6, 5));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(87, 176, 52, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_04() {
    let px = vec![PackedRgba::new(116, 229, 141, 255); 42];
    let png = encode_png_rgba(7, 6, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (7, 6));
    assert_eq!(d_png.pixels[0], PackedRgba::new(116, 229, 141, 255));
    let bmp = build_min_bmp_24(7, 6, 116, 229, 141);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (7, 6));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(116, 229, 141, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_05() {
    let px = vec![PackedRgba::new(145, 26, 230, 255); 56];
    let png = encode_png_rgba(8, 7, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (8, 7));
    assert_eq!(d_png.pixels[0], PackedRgba::new(145, 26, 230, 255));
    let bmp = build_min_bmp_24(8, 7, 145, 26, 230);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (8, 7));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(145, 26, 230, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_06() {
    let px = vec![PackedRgba::new(174, 79, 63, 255); 72];
    let png = encode_png_rgba(9, 8, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (9, 8));
    assert_eq!(d_png.pixels[0], PackedRgba::new(174, 79, 63, 255));
    let bmp = build_min_bmp_24(9, 8, 174, 79, 63);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (9, 8));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(174, 79, 63, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_07() {
    let px = vec![PackedRgba::new(203, 132, 152, 255); 20];
    let png = encode_png_rgba(10, 2, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (10, 2));
    assert_eq!(d_png.pixels[0], PackedRgba::new(203, 132, 152, 255));
    let bmp = build_min_bmp_24(10, 2, 203, 132, 152);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (10, 2));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(203, 132, 152, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_08() {
    let px = vec![PackedRgba::new(232, 185, 241, 255); 33];
    let png = encode_png_rgba(11, 3, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (11, 3));
    assert_eq!(d_png.pixels[0], PackedRgba::new(232, 185, 241, 255));
    let bmp = build_min_bmp_24(11, 3, 232, 185, 241);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (11, 3));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(232, 185, 241, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_09() {
    let px = vec![PackedRgba::new(5, 238, 74, 255); 12];
    let png = encode_png_rgba(3, 4, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (3, 4));
    assert_eq!(d_png.pixels[0], PackedRgba::new(5, 238, 74, 255));
    let bmp = build_min_bmp_24(3, 4, 5, 238, 74);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (3, 4));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(5, 238, 74, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_10() {
    let px = vec![PackedRgba::new(34, 35, 163, 255); 20];
    let png = encode_png_rgba(4, 5, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (4, 5));
    assert_eq!(d_png.pixels[0], PackedRgba::new(34, 35, 163, 255));
    let bmp = build_min_bmp_24(4, 5, 34, 35, 163);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (4, 5));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(34, 35, 163, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_11() {
    let px = vec![PackedRgba::new(63, 88, 252, 255); 30];
    let png = encode_png_rgba(5, 6, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (5, 6));
    assert_eq!(d_png.pixels[0], PackedRgba::new(63, 88, 252, 255));
    let bmp = build_min_bmp_24(5, 6, 63, 88, 252);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (5, 6));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(63, 88, 252, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_12() {
    let px = vec![PackedRgba::new(92, 141, 85, 255); 42];
    let png = encode_png_rgba(6, 7, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (6, 7));
    assert_eq!(d_png.pixels[0], PackedRgba::new(92, 141, 85, 255));
    let bmp = build_min_bmp_24(6, 7, 92, 141, 85);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (6, 7));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(92, 141, 85, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_13() {
    let px = vec![PackedRgba::new(121, 194, 174, 255); 56];
    let png = encode_png_rgba(7, 8, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (7, 8));
    assert_eq!(d_png.pixels[0], PackedRgba::new(121, 194, 174, 255));
    let bmp = build_min_bmp_24(7, 8, 121, 194, 174);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (7, 8));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(121, 194, 174, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_14() {
    let px = vec![PackedRgba::new(150, 247, 7, 255); 16];
    let png = encode_png_rgba(8, 2, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (8, 2));
    assert_eq!(d_png.pixels[0], PackedRgba::new(150, 247, 7, 255));
    let bmp = build_min_bmp_24(8, 2, 150, 247, 7);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (8, 2));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(150, 247, 7, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_15() {
    let px = vec![PackedRgba::new(179, 44, 96, 255); 27];
    let png = encode_png_rgba(9, 3, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (9, 3));
    assert_eq!(d_png.pixels[0], PackedRgba::new(179, 44, 96, 255));
    let bmp = build_min_bmp_24(9, 3, 179, 44, 96);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (9, 3));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(179, 44, 96, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_16() {
    let px = vec![PackedRgba::new(208, 97, 185, 255); 40];
    let png = encode_png_rgba(10, 4, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (10, 4));
    assert_eq!(d_png.pixels[0], PackedRgba::new(208, 97, 185, 255));
    let bmp = build_min_bmp_24(10, 4, 208, 97, 185);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (10, 4));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(208, 97, 185, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_17() {
    let px = vec![PackedRgba::new(237, 150, 18, 255); 55];
    let png = encode_png_rgba(11, 5, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (11, 5));
    assert_eq!(d_png.pixels[0], PackedRgba::new(237, 150, 18, 255));
    let bmp = build_min_bmp_24(11, 5, 237, 150, 18);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (11, 5));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(237, 150, 18, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_18() {
    let px = vec![PackedRgba::new(10, 203, 107, 255); 18];
    let png = encode_png_rgba(3, 6, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (3, 6));
    assert_eq!(d_png.pixels[0], PackedRgba::new(10, 203, 107, 255));
    let bmp = build_min_bmp_24(3, 6, 10, 203, 107);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (3, 6));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(10, 203, 107, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_19() {
    let px = vec![PackedRgba::new(39, 0, 196, 255); 28];
    let png = encode_png_rgba(4, 7, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (4, 7));
    assert_eq!(d_png.pixels[0], PackedRgba::new(39, 0, 196, 255));
    let bmp = build_min_bmp_24(4, 7, 39, 0, 196);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (4, 7));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(39, 0, 196, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_20() {
    let px = vec![PackedRgba::new(68, 53, 29, 255); 40];
    let png = encode_png_rgba(5, 8, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (5, 8));
    assert_eq!(d_png.pixels[0], PackedRgba::new(68, 53, 29, 255));
    let bmp = build_min_bmp_24(5, 8, 68, 53, 29);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (5, 8));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(68, 53, 29, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_21() {
    let px = vec![PackedRgba::new(97, 106, 118, 255); 12];
    let png = encode_png_rgba(6, 2, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (6, 2));
    assert_eq!(d_png.pixels[0], PackedRgba::new(97, 106, 118, 255));
    let bmp = build_min_bmp_24(6, 2, 97, 106, 118);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (6, 2));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(97, 106, 118, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_22() {
    let px = vec![PackedRgba::new(126, 159, 207, 255); 21];
    let png = encode_png_rgba(7, 3, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (7, 3));
    assert_eq!(d_png.pixels[0], PackedRgba::new(126, 159, 207, 255));
    let bmp = build_min_bmp_24(7, 3, 126, 159, 207);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (7, 3));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(126, 159, 207, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_23() {
    let px = vec![PackedRgba::new(155, 212, 40, 255); 32];
    let png = encode_png_rgba(8, 4, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (8, 4));
    assert_eq!(d_png.pixels[0], PackedRgba::new(155, 212, 40, 255));
    let bmp = build_min_bmp_24(8, 4, 155, 212, 40);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (8, 4));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(155, 212, 40, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_24() {
    let px = vec![PackedRgba::new(184, 9, 129, 255); 45];
    let png = encode_png_rgba(9, 5, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (9, 5));
    assert_eq!(d_png.pixels[0], PackedRgba::new(184, 9, 129, 255));
    let bmp = build_min_bmp_24(9, 5, 184, 9, 129);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (9, 5));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(184, 9, 129, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_25() {
    let px = vec![PackedRgba::new(213, 62, 218, 255); 60];
    let png = encode_png_rgba(10, 6, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (10, 6));
    assert_eq!(d_png.pixels[0], PackedRgba::new(213, 62, 218, 255));
    let bmp = build_min_bmp_24(10, 6, 213, 62, 218);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (10, 6));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(213, 62, 218, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_26() {
    let px = vec![PackedRgba::new(242, 115, 51, 255); 77];
    let png = encode_png_rgba(11, 7, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (11, 7));
    assert_eq!(d_png.pixels[0], PackedRgba::new(242, 115, 51, 255));
    let bmp = build_min_bmp_24(11, 7, 242, 115, 51);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (11, 7));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(242, 115, 51, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_27() {
    let px = vec![PackedRgba::new(15, 168, 140, 255); 24];
    let png = encode_png_rgba(3, 8, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (3, 8));
    assert_eq!(d_png.pixels[0], PackedRgba::new(15, 168, 140, 255));
    let bmp = build_min_bmp_24(3, 8, 15, 168, 140);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (3, 8));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(15, 168, 140, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_28() {
    let px = vec![PackedRgba::new(44, 221, 229, 255); 8];
    let png = encode_png_rgba(4, 2, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (4, 2));
    assert_eq!(d_png.pixels[0], PackedRgba::new(44, 221, 229, 255));
    let bmp = build_min_bmp_24(4, 2, 44, 221, 229);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (4, 2));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(44, 221, 229, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn image_codec_png_and_bmp_roundtrip_29() {
    let px = vec![PackedRgba::new(73, 18, 62, 255); 15];
    let png = encode_png_rgba(5, 3, &px).unwrap();
    let d_png = decode_png_rgba(&png).unwrap();
    assert_eq!((d_png.width, d_png.height), (5, 3));
    assert_eq!(d_png.pixels[0], PackedRgba::new(73, 18, 62, 255));
    let bmp = build_min_bmp_24(5, 3, 73, 18, 62);
    let d_bmp = decode_bmp_rgba(&bmp).unwrap();
    assert_eq!((d_bmp.width, d_bmp.height), (5, 3));
    assert_eq!(d_bmp.pixels[0], PackedRgba::new(73, 18, 62, 255));
    assert!(decode_image_rgba(&bmp).is_some());
}

#[test]
fn vector_svg_blip_rasterizer_00() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 48 48"><rect x="4" y="4" width="40" height="30" rx="6" fill="#2563EB"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_01() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><circle cx="24" cy="24" r="18" fill="#10B981" stroke="#047857" stroke-width="3"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_02() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 48 48"><ellipse cx="24" cy="24" rx="20" ry="12" fill="#F59E0B"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_03() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 48 48"><polygon points="24,4 44,44 4,44" fill="#DC2626"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_04() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 48 48"><path d="M 4 24 L 24 4 L 44 24 L 24 44 Z" fill="#7C3AED"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_05() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><path d="M 6 36 Q 24 4 42 36 Z" fill="#0EA5E9"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_06() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 48 48"><rect x="4" y="4" width="40" height="30" rx="6" fill="#2563EB"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_07() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 48 48"><circle cx="24" cy="24" r="18" fill="#10B981" stroke="#047857" stroke-width="3"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_08() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 48 48"><ellipse cx="24" cy="24" rx="20" ry="12" fill="#F59E0B"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_09() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><polygon points="24,4 44,44 4,44" fill="#DC2626"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_10() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 48 48"><path d="M 4 24 L 24 4 L 44 24 L 24 44 Z" fill="#7C3AED"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_11() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 48 48"><path d="M 6 36 Q 24 4 42 36 Z" fill="#0EA5E9"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_12() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 48 48"><rect x="4" y="4" width="40" height="30" rx="6" fill="#2563EB"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_13() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><circle cx="24" cy="24" r="18" fill="#10B981" stroke="#047857" stroke-width="3"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_14() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 48 48"><ellipse cx="24" cy="24" rx="20" ry="12" fill="#F59E0B"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_15() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 48 48"><polygon points="24,4 44,44 4,44" fill="#DC2626"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_16() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 48 48"><path d="M 4 24 L 24 4 L 44 24 L 24 44 Z" fill="#7C3AED"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_17() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><path d="M 6 36 Q 24 4 42 36 Z" fill="#0EA5E9"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_18() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 48 48"><rect x="4" y="4" width="40" height="30" rx="6" fill="#2563EB"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_19() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 48 48"><circle cx="24" cy="24" r="18" fill="#10B981" stroke="#047857" stroke-width="3"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_20() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 48 48"><ellipse cx="24" cy="24" rx="20" ry="12" fill="#F59E0B"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_21() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><polygon points="24,4 44,44 4,44" fill="#DC2626"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_22() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 48 48"><path d="M 4 24 L 24 4 L 44 24 L 24 44 Z" fill="#7C3AED"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_23() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 48 48"><path d="M 6 36 Q 24 4 42 36 Z" fill="#0EA5E9"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_24() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 48 48"><rect x="4" y="4" width="40" height="30" rx="6" fill="#2563EB"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_25() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><circle cx="24" cy="24" r="18" fill="#10B981" stroke="#047857" stroke-width="3"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_26() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 48 48"><ellipse cx="24" cy="24" rx="20" ry="12" fill="#F59E0B"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_27() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80" viewBox="0 0 48 48"><polygon points="24,4 44,44 4,44" fill="#DC2626"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_28() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 48 48"><path d="M 4 24 L 24 4 L 44 24 L 24 44 Z" fill="#7C3AED"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn vector_svg_blip_rasterizer_29() {
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><path d="M 6 36 Q 24 4 42 36 Z" fill="#0EA5E9"/></svg>"##;
    let dec = decode_svg_rgba(svg).expect("svg decode");
    assert!(dec.width > 0 && dec.height > 0);
    assert!(dec.pixels.iter().any(|p| p.a() > 0));
}

#[test]
fn codec_corrupt_header_resilience_00() {
    let mut junk = vec![0u8; 8];
    junk[0] = 3u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_01() {
    let mut junk = vec![31u8; 11];
    junk[0] = 20u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_02() {
    let mut junk = vec![62u8; 14];
    junk[0] = 37u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_03() {
    let mut junk = vec![93u8; 17];
    junk[0] = 54u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_04() {
    let mut junk = vec![124u8; 20];
    junk[0] = 71u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_05() {
    let mut junk = vec![155u8; 23];
    junk[0] = 88u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_06() {
    let mut junk = vec![186u8; 26];
    junk[0] = 105u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_07() {
    let mut junk = vec![217u8; 29];
    junk[0] = 122u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_08() {
    let mut junk = vec![248u8; 32];
    junk[0] = 139u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_09() {
    let mut junk = vec![23u8; 35];
    junk[0] = 156u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_10() {
    let mut junk = vec![54u8; 38];
    junk[0] = 173u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_11() {
    let mut junk = vec![85u8; 41];
    junk[0] = 190u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_12() {
    let mut junk = vec![116u8; 44];
    junk[0] = 207u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_13() {
    let mut junk = vec![147u8; 47];
    junk[0] = 224u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_14() {
    let mut junk = vec![178u8; 50];
    junk[0] = 241u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_15() {
    let mut junk = vec![209u8; 53];
    junk[0] = 2u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_16() {
    let mut junk = vec![240u8; 56];
    junk[0] = 19u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_17() {
    let mut junk = vec![15u8; 59];
    junk[0] = 36u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_18() {
    let mut junk = vec![46u8; 62];
    junk[0] = 53u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_19() {
    let mut junk = vec![77u8; 65];
    junk[0] = 70u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_20() {
    let mut junk = vec![108u8; 68];
    junk[0] = 87u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_21() {
    let mut junk = vec![139u8; 71];
    junk[0] = 104u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_22() {
    let mut junk = vec![170u8; 74];
    junk[0] = 121u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_23() {
    let mut junk = vec![201u8; 77];
    junk[0] = 138u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_24() {
    let mut junk = vec![232u8; 80];
    junk[0] = 155u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_25() {
    let mut junk = vec![7u8; 83];
    junk[0] = 172u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_26() {
    let mut junk = vec![38u8; 86];
    junk[0] = 189u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_27() {
    let mut junk = vec![69u8; 89];
    junk[0] = 206u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_28() {
    let mut junk = vec![100u8; 92];
    junk[0] = 223u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn codec_corrupt_header_resilience_29() {
    let mut junk = vec![131u8; 95];
    junk[0] = 240u8;
    let _ = decode_png_rgba(&junk);
    let _ = decode_bmp_rgba(&junk);
    let _ = decode_gif_rgba(&junk);
    let _ = decode_jpeg_rgba(&junk);
    let _ = decode_tiff_rgba(&junk);
    let _ = decode_wmf_rgba(&junk);
    let _ = decode_emf_rgba(&junk);
    let _ = decode_image_rgba(&junk);
}

#[test]
fn msaa_scanline_and_webgpu_batch_00_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 10,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 40, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_01_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 11,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 900000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_02_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 12,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 78, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_03_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 13,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 97, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_04_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 14,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 116, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_05_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 15,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 4500000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_06_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 16,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 154, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_07_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 17,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 173, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_08_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 18,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 192, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_09_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 19,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 8100000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_10_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 20,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 230, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_11_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 21,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 249, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_12_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 22,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 12, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_13_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 23,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 11700000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_14_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 24,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 50, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_15_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 25,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 69, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_16_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 26,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 88, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_17_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 27,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 15300000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_18_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 28,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 126, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_19_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 29,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 145, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_20_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 30,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 164, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_21_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 31,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 18900000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_22_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 32,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 202, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_23_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 33,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 221, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_24_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 34,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 240, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_25_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 35,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 900000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_26_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 36,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 22, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_27_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 37,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 41, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_28_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 38,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 60, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_29_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 39,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 4500000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_30_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 40,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 98, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_31_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 41,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 117, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_32_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 42,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 136, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_33_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 43,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 8100000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_34_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 44,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 174, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_35_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 45,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 193, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_36_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 46,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 212, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_37_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 47,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 11700000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_38_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 48,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 250, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_39_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 49,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 13, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_40_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 50,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 32, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_41_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 51,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 15300000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_42_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 52,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 70, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_43_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 53,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 89, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_44_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 54,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 108, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_45_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 55,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 18900000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_46_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 56,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 146, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_47_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 57,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 165, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_48_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 58,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 184, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_49_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 59,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 900000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_50_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 60,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 222, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_51_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 61,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 241, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_52_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 62,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 4, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_53_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 63,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 4500000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_54_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 64,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 42, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_55_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 65,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 61, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_56_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 66,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 80, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_57_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 67,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 8100000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_58_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 68,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 118, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_59_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 69,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 137, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_60_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 70,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 156, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_61_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 71,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 11700000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_62_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 72,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 194, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_63_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 73,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 213, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_64_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 74,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 232, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_65_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 75,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 15300000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_66_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 76,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 14, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_67_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 77,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 33, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_68_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 78,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 52, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_69_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 79,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 18900000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_70_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 80,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 90, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_71_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 81,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 109, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_72_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 82,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 128, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_73_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 83,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 900000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_74_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 84,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 166, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_75_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 85,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 185, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_76_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 86,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 204, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_77_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 87,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 4500000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_78_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 88,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 242, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_79_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 89,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 5, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_80_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 90,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 24, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_81_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 91,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 8100000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_82_round_rect() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("roundRect").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(900000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 92,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "roundRect".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 62, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_83_ellipse() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("ellipse").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1350000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 93,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "ellipse".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 81, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_84_diamond() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("diamond").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(1800000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 94,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "diamond".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 100, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if true {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_85_star5() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("star5").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2250000),
        flip_h: true,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 95,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "star5".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 11700000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_86_right_arrow() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("rightArrow").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(2700000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 96,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "rightArrow".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 138, g: 114, b: 205 }, alpha: 140 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_87_hexagon() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("hexagon").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(3150000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 97,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "hexagon".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 157, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_88_triangle() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("triangle").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(0),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 98,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "triangle".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Solid { color: RgbColor { r: 176, g: 114, b: 205 }, alpha: 255 },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn msaa_scanline_and_webgpu_batch_89_heart() {
    let mut arena = PathArena::with_capacity(32, 128);
    let pid = PresetId::from_name("heart").unwrap();
    let pref = compile_preset_into_arena(pid, 1_828_800, 1_371_600, &[], &mut arena);
    let xfrm = Transform2D {
        x: Emu(457_200),
        y: Emu(457_200),
        cx: Emu(1_828_800),
        cy: Emu(1_371_600),
        rot: Angle60k(450000),
        flip_h: false,
        flip_v: false,
    };
    let node = CompiledSceneNode {
        id: 99,
        z_order: 0,
        name: "S".to_string(),
        flags: ShapeFlags::default(),
        local_size: (Emu(1_828_800), Emu(1_371_600)),
        local_xfrm: xfrm,
        world_affine: Affine2D::from_shape_xfrm(&xfrm),
        world_aabb: AabbEmu { min_x: 457_200, min_y: 457_200, max_x: 2_286_000, max_y: 1_828_800 },
        preset_name: "heart".to_string(),
        path_ref: Some(pref),
        fill: FillStyle::Gradient { stops: vec![GradientStop { pos_100k: 0, color: RgbColor { r: 37, g: 99, b: 235 }, alpha: 255 }, GradientStop { pos_100k: 100_000, color: RgbColor { r: 16, g: 185, b: 129 }, alpha: 255 }], kind: GradientKind::Linear { angle_60k: 15300000, scaled: true } },
        stroke: Some(StrokeStyle::solid(RgbColor::BLACK, Emu(19_050))),
        shadow: if false {
            Some(OuterShadowSpec { color: RgbColor::BLACK, alpha: 90, blur_rad: Emu(38_100), dist: Emu(25_400), dir_60k: 2_700_000, rot_with_shape: true })
        } else {
            None
        },
        extra_effects: ExtraShapeEffects::default(),
        fill_space_override: None,
        body_props: TextBodyProps::default(),
        paragraphs: Vec::new(),
        text_layout: None,
        table: None,
        chart: None,
    };
    let media = HashMap::new();
    let surf = rasterize_compiled_scene((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node.clone()], &arena, &media, 36.0);
    assert!(surf.pixels.iter().any(|&p| p != PackedRgba::WHITE));
    let batch = compile_webgpu_batch((Emu(3_657_600), Emu(2_743_200)), RgbColor::WHITE, &[node], &arena, 0.35);
    assert!(!batch.vertices_f32.is_empty());
    assert_eq!(batch.indices_u32.len() % 3, 0);
    assert!(WGSL_SLIDE_SHADER.contains("@vertex"));
    let _ = PixelScissor::full(surf.width, surf.height);
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_00() {
    let payload: Vec<u8> = (0..64).map(|k| ((k * 3 + 0) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_01() {
    let payload: Vec<u8> = (0..93).map(|k| ((k * 4 + 1) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_02() {
    let payload: Vec<u8> = (0..122).map(|k| ((k * 5 + 2) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_03() {
    let payload: Vec<u8> = (0..151).map(|k| ((k * 6 + 3) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_04() {
    let payload: Vec<u8> = (0..180).map(|k| ((k * 7 + 4) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_05() {
    let payload: Vec<u8> = (0..209).map(|k| ((k * 8 + 5) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_06() {
    let payload: Vec<u8> = (0..238).map(|k| ((k * 9 + 6) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_07() {
    let payload: Vec<u8> = (0..267).map(|k| ((k * 10 + 7) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_08() {
    let payload: Vec<u8> = (0..296).map(|k| ((k * 11 + 8) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_09() {
    let payload: Vec<u8> = (0..325).map(|k| ((k * 12 + 9) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_10() {
    let payload: Vec<u8> = (0..354).map(|k| ((k * 13 + 10) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_11() {
    let payload: Vec<u8> = (0..383).map(|k| ((k * 3 + 11) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_12() {
    let payload: Vec<u8> = (0..412).map(|k| ((k * 4 + 12) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_13() {
    let payload: Vec<u8> = (0..441).map(|k| ((k * 5 + 13) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_14() {
    let payload: Vec<u8> = (0..470).map(|k| ((k * 6 + 14) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_15() {
    let payload: Vec<u8> = (0..499).map(|k| ((k * 7 + 15) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_16() {
    let payload: Vec<u8> = (0..528).map(|k| ((k * 8 + 16) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_17() {
    let payload: Vec<u8> = (0..557).map(|k| ((k * 9 + 17) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_18() {
    let payload: Vec<u8> = (0..586).map(|k| ((k * 10 + 18) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_19() {
    let payload: Vec<u8> = (0..615).map(|k| ((k * 11 + 19) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_20() {
    let payload: Vec<u8> = (0..644).map(|k| ((k * 12 + 20) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_21() {
    let payload: Vec<u8> = (0..673).map(|k| ((k * 13 + 21) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_22() {
    let payload: Vec<u8> = (0..702).map(|k| ((k * 3 + 22) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_23() {
    let payload: Vec<u8> = (0..731).map(|k| ((k * 4 + 23) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_24() {
    let payload: Vec<u8> = (0..760).map(|k| ((k * 5 + 24) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_25() {
    let payload: Vec<u8> = (0..789).map(|k| ((k * 6 + 25) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_26() {
    let payload: Vec<u8> = (0..818).map(|k| ((k * 7 + 26) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_27() {
    let payload: Vec<u8> = (0..847).map(|k| ((k * 8 + 27) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_28() {
    let payload: Vec<u8> = (0..876).map(|k| ((k * 9 + 28) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_29() {
    let payload: Vec<u8> = (0..905).map(|k| ((k * 10 + 29) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_30() {
    let payload: Vec<u8> = (0..934).map(|k| ((k * 11 + 30) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_31() {
    let payload: Vec<u8> = (0..963).map(|k| ((k * 12 + 31) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_32() {
    let payload: Vec<u8> = (0..992).map(|k| ((k * 13 + 32) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_33() {
    let payload: Vec<u8> = (0..1021).map(|k| ((k * 3 + 33) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_34() {
    let payload: Vec<u8> = (0..1050).map(|k| ((k * 4 + 34) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_35() {
    let payload: Vec<u8> = (0..1079).map(|k| ((k * 5 + 35) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_36() {
    let payload: Vec<u8> = (0..1108).map(|k| ((k * 6 + 36) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_37() {
    let payload: Vec<u8> = (0..1137).map(|k| ((k * 7 + 37) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_38() {
    let payload: Vec<u8> = (0..1166).map(|k| ((k * 8 + 38) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_39() {
    let payload: Vec<u8> = (0..1195).map(|k| ((k * 9 + 39) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_40() {
    let payload: Vec<u8> = (0..1224).map(|k| ((k * 10 + 40) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_41() {
    let payload: Vec<u8> = (0..1253).map(|k| ((k * 11 + 41) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_42() {
    let payload: Vec<u8> = (0..1282).map(|k| ((k * 12 + 42) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_43() {
    let payload: Vec<u8> = (0..1311).map(|k| ((k * 13 + 43) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_44() {
    let payload: Vec<u8> = (0..1340).map(|k| ((k * 3 + 44) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_45() {
    let payload: Vec<u8> = (0..1369).map(|k| ((k * 4 + 45) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_46() {
    let payload: Vec<u8> = (0..1398).map(|k| ((k * 5 + 46) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_47() {
    let payload: Vec<u8> = (0..1427).map(|k| ((k * 6 + 47) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_48() {
    let payload: Vec<u8> = (0..1456).map(|k| ((k * 7 + 48) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_49() {
    let payload: Vec<u8> = (0..1485).map(|k| ((k * 8 + 49) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_50() {
    let payload: Vec<u8> = (0..1514).map(|k| ((k * 9 + 50) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_51() {
    let payload: Vec<u8> = (0..1543).map(|k| ((k * 10 + 51) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_52() {
    let payload: Vec<u8> = (0..1572).map(|k| ((k * 11 + 52) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_53() {
    let payload: Vec<u8> = (0..1601).map(|k| ((k * 12 + 53) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_54() {
    let payload: Vec<u8> = (0..1630).map(|k| ((k * 13 + 54) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_55() {
    let payload: Vec<u8> = (0..1659).map(|k| ((k * 3 + 55) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_56() {
    let payload: Vec<u8> = (0..1688).map(|k| ((k * 4 + 56) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_57() {
    let payload: Vec<u8> = (0..1717).map(|k| ((k * 5 + 57) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_58() {
    let payload: Vec<u8> = (0..1746).map(|k| ((k * 6 + 58) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}

#[test]
fn opc_zip_and_pure_zlib_roundtrip_59() {
    let payload: Vec<u8> = (0..1775).map(|k| ((k * 7 + 59) & 0xFF) as u8).collect();
    let crc = crc32_checksum(&payload);
    assert_eq!(crc, crc32_checksum(&payload));
    let z = zlib_compress(&payload).expect("zlib compress");
    let unz = zlib_decompress(&z, payload.len() + 64).expect("zlib decompress");
    assert_eq!(unz, payload);
    assert!(zlib_decompress(&z, payload.len().saturating_sub(1)).is_err());

    let mut pkg = OpcPackage::new_empty();
    pkg.set_part("ppt/slides/slide1.xml", payload.clone());
    let zip_bytes = pkg.to_bytes().expect("zip encode");
    let reopened = OpcPackage::from_bytes(&zip_bytes, ArchiveLimits::default()).expect("zip decode");
    assert_eq!(reopened.get_part("ppt/slides/slide1.xml").as_deref(), Some(payload.as_slice()));
}
