use std::fs;
use std::io::BufReader;
use std::path::Path;

use image::codecs::{
    jpeg::JpegEncoder, png::PngDecoder, png::PngEncoder, webp::WebPDecoder, webp::WebPEncoder,
};
use image::{
    DynamicImage, GrayAlphaImage, ImageDecoder, ImageEncoder, ImageFormat, LumaA, Rgb, RgbImage,
    Rgba, RgbaImage,
};
use rice_engine::{ConvertOptions, Error, FileType, convert};
use tempfile::tempdir;

fn write_jpeg(path: &Path) {
    RgbImage::from_pixel(16, 8, Rgb([200, 40, 40]))
        .save_with_format(path, ImageFormat::Jpeg)
        .unwrap();
}

fn overwrite() -> ConvertOptions {
    ConvertOptions {
        overwrite: true,
        ..Default::default()
    }
}

/// The smallest thing that looks like a profile: a header naming its colour space.
fn profile(colour_space: &[u8; 4]) -> Vec<u8> {
    let mut profile = vec![0; 128];
    profile[16..20].copy_from_slice(colour_space);
    profile
}

#[test]
fn converts_jpeg_to_png_with_the_same_pixels() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.jpg"), dir.path().join("a.png"));
    write_jpeg(&input);

    convert(&input, &output, &ConvertOptions::default()).unwrap();

    assert_eq!(
        image::guess_format(&fs::read(&output).unwrap()).unwrap(),
        ImageFormat::Png
    );
    assert_eq!(
        image::open(&input).unwrap().to_rgb8(),
        image::open(&output).unwrap().to_rgb8()
    );
}

#[test]
fn applies_exif_rotation() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.jpg"), dir.path().join("a.png"));
    write_jpeg(&input);

    // An Exif segment holding only Orientation = 6 (rotate 90 degrees).
    let mut exif = b"\xFF\xE1\x00\x22Exif\0\0II\x2A\0\x08\0\0\0\x01\0".to_vec();
    exif.extend(b"\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0");
    let mut jpeg = fs::read(&input).unwrap();
    jpeg.splice(2..2, exif);
    fs::write(&input, jpeg).unwrap();

    convert(&input, &output, &ConvertOptions::default()).unwrap();

    assert_eq!(image::image_dimensions(&output).unwrap(), (8, 16));
}

#[test]
fn keeps_the_colour_profile() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.jpg"), dir.path().join("a.png"));
    let profile = profile(b"RGB ");
    let mut encoder = JpegEncoder::new(fs::File::create(&input).unwrap());
    encoder.set_icc_profile(profile.clone()).unwrap();
    RgbImage::new(4, 4).write_with_encoder(encoder).unwrap();

    convert(&input, &output, &ConvertOptions::default()).unwrap();

    let png = BufReader::new(fs::File::open(&output).unwrap());
    let saved = PngDecoder::new(png).unwrap().icc_profile().unwrap();
    assert_eq!(saved, Some(profile));
}

#[test]
fn trusts_contents_over_the_extension() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.pdf"), dir.path().join("a.png"));
    write_jpeg(&input);

    convert(&input, &output, &ConvertOptions::default()).unwrap();

    assert!(output.exists());
}

#[test]
fn keeps_an_existing_output_unless_told_to_overwrite() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.jpg"), dir.path().join("a.png"));
    write_jpeg(&input);
    fs::write(&output, b"precious").unwrap();

    let error = convert(&input, &output, &ConvertOptions::default()).unwrap_err();
    assert!(matches!(error, Error::OutputExists { .. }));
    assert_eq!(fs::read(&output).unwrap(), b"precious");

    convert(&input, &output, &overwrite()).unwrap();
    assert!(image::open(&output).is_ok());
}

#[test]
fn a_corrupt_jpeg_leaves_nothing_behind() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.jpg"), dir.path().join("a.png"));
    fs::write(&input, [0xFF, 0xD8, 0xFF, 0xE0]).unwrap();

    let error = convert(&input, &output, &ConvertOptions::default()).unwrap_err();

    assert!(matches!(error, Error::Decode { .. }));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn rejects_unknown_and_unsupported_types() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("a.jpg");

    fs::write(&input, b"hello rice").unwrap();
    let error = convert(
        &input,
        &dir.path().join("a.png"),
        &ConvertOptions::default(),
    )
    .unwrap_err();
    assert!(matches!(error, Error::UnknownType { .. }));

    fs::write(&input, b"%PDF-1.7").unwrap();
    let error = convert(
        &input,
        &dir.path().join("a.png"),
        &ConvertOptions::default(),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        Error::Unsupported {
            from: FileType::Pdf,
            to: FileType::Png
        }
    ));
}

#[test]
fn a_missing_input_is_a_read_error() {
    let dir = tempdir().unwrap();

    let error = convert(
        &dir.path().join("no.jpg"),
        &dir.path().join("no.png"),
        &ConvertOptions::default(),
    )
    .unwrap_err();

    assert!(matches!(error, Error::Read { .. }));
}

#[test]
fn drops_a_profile_for_another_colour_space() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.jpg"), dir.path().join("a.png"));
    let mut encoder = JpegEncoder::new(fs::File::create(&input).unwrap());
    encoder.set_icc_profile(profile(b"CMYK")).unwrap();
    RgbImage::new(4, 4).write_with_encoder(encoder).unwrap();

    convert(&input, &output, &ConvertOptions::default()).unwrap();

    let png = BufReader::new(fs::File::open(&output).unwrap());
    assert_eq!(PngDecoder::new(png).unwrap().icc_profile().unwrap(), None);
}

#[test]
fn png_transparency_becomes_white_in_jpeg() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.png"), dir.path().join("a.jpg"));
    // Black at each opacity, in blocks wide enough that JPEG does not mix them.
    for (alpha, expected) in [(0, 255), (128, 127), (255, 0)] {
        RgbaImage::from_pixel(16, 16, Rgba([0, 0, 0, alpha]))
            .save(&input)
            .unwrap();

        convert(&input, &output, &overwrite()).unwrap();

        let DynamicImage::ImageRgb8(image) = image::open(&output).unwrap() else {
            panic!("expected an RGB JPEG");
        };
        let level = image.get_pixel(8, 8)[0];
        assert!(level.abs_diff(expected) <= 2, "alpha {alpha} gave {level}");
    }
}

#[test]
fn grey_png_stays_grey_and_16_bit_is_reduced() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.png"), dir.path().join("a.jpg"));

    GrayAlphaImage::from_pixel(16, 16, LumaA([0, 0]))
        .save(&input)
        .unwrap();
    convert(&input, &output, &overwrite()).unwrap();
    let DynamicImage::ImageLuma8(grey) = image::open(&output).unwrap() else {
        panic!("expected a grey JPEG");
    };
    assert_eq!(grey.get_pixel(8, 8)[0], 255);

    DynamicImage::new_rgb16(16, 16).save(&input).unwrap();
    convert(&input, &output, &overwrite()).unwrap();
    assert!(matches!(
        image::open(&output).unwrap(),
        DynamicImage::ImageRgb8(_)
    ));
}

#[test]
fn lower_quality_makes_a_smaller_jpeg() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.png"), dir.path().join("a.jpg"));
    RgbImage::from_fn(64, 64, |x, y| Rgb([(x * y) as u8, (x * 7) as u8, y as u8]))
        .save(&input)
        .unwrap();

    let size = |quality| {
        let options = ConvertOptions {
            quality,
            ..overwrite()
        };
        convert(&input, &output, &options).unwrap();
        fs::metadata(&output).unwrap().len()
    };

    assert!(size(20) < size(95));
}

#[test]
fn never_replaces_the_input_even_when_overwriting() {
    let dir = tempdir().unwrap();
    let misnamed = dir.path().join("a.jpg");
    RgbImage::new(4, 4)
        .save_with_format(&misnamed, ImageFormat::Png)
        .unwrap();
    let before = fs::read(&misnamed).unwrap();

    let error = convert(&misnamed, &misnamed, &overwrite()).unwrap_err();

    assert!(matches!(error, Error::OutputIsInput { .. }));
    assert_eq!(fs::read(&misnamed).unwrap(), before);
}

#[test]
fn webp_round_trip_keeps_every_pixel_and_transparency() {
    let dir = tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);
    let original = RgbaImage::from_fn(32, 16, |x, y| {
        Rgba([x as u8 * 8, y as u8 * 16, 90, (x * y) as u8])
    });
    original.save(path("a.png")).unwrap();

    convert(&path("a.png"), &path("a.webp"), &overwrite()).unwrap();
    convert(&path("a.webp"), &path("b.png"), &overwrite()).unwrap();

    let webp = fs::read(path("a.webp")).unwrap();
    assert_eq!(image::guess_format(&webp).unwrap(), ImageFormat::WebP);
    assert_eq!(image::open(path("a.webp")).unwrap().to_rgba8(), original);
    assert_eq!(image::open(path("b.png")).unwrap().to_rgba8(), original);
}

#[test]
fn jpeg_to_webp_keeps_the_decoded_pixels_and_profile() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.jpg"), dir.path().join("a.webp"));
    let mut encoder = JpegEncoder::new(fs::File::create(&input).unwrap());
    encoder.set_icc_profile(profile(b"RGB ")).unwrap();
    RgbImage::from_fn(16, 16, |x, y| Rgb([x as u8 * 16, y as u8 * 16, 0]))
        .write_with_encoder(encoder)
        .unwrap();

    convert(&input, &output, &ConvertOptions::default()).unwrap();

    assert_eq!(
        image::open(&input).unwrap().to_rgb8(),
        image::open(&output).unwrap().to_rgb8()
    );
    let webp = BufReader::new(fs::File::open(&output).unwrap());
    let saved = WebPDecoder::new(webp).unwrap().icc_profile().unwrap();
    assert_eq!(saved, Some(profile(b"RGB ")));
}

#[test]
fn webp_to_jpeg_applies_rotation_and_whitens_transparency() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.webp"), dir.path().join("a.jpg"));
    let mut encoder = WebPEncoder::new_lossless(fs::File::create(&input).unwrap());
    // Orientation = 6 (rotate 90 degrees).
    let exif = b"II\x2A\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
    encoder.set_exif_metadata(exif.to_vec()).unwrap();
    RgbaImage::new(16, 8).write_with_encoder(encoder).unwrap();

    convert(&input, &output, &ConvertOptions::default()).unwrap();

    let image = image::open(&output).unwrap().to_rgb8();
    assert_eq!(image.dimensions(), (8, 16));
    assert_eq!(image.get_pixel(4, 8), &Rgb([255, 255, 255]));
}

#[test]
fn grey_and_16_bit_png_convert_to_webp() {
    let dir = tempdir().unwrap();
    let (input, output) = (dir.path().join("a.png"), dir.path().join("a.webp"));
    // WebP has no grey mode, so a grey profile would be wrong for its pixels.
    let mut encoder = PngEncoder::new(fs::File::create(&input).unwrap());
    encoder.set_icc_profile(profile(b"GRAY")).unwrap();
    GrayAlphaImage::from_pixel(4, 4, LumaA([80, 60]))
        .write_with_encoder(encoder)
        .unwrap();

    convert(&input, &output, &overwrite()).unwrap();

    let image = image::open(&output).unwrap().to_rgba8();
    assert_eq!(image.get_pixel(1, 1), &Rgba([80, 80, 80, 60]));
    let webp = BufReader::new(fs::File::open(&output).unwrap());
    assert_eq!(WebPDecoder::new(webp).unwrap().icc_profile().unwrap(), None);

    DynamicImage::new_rgb16(4, 4).save(&input).unwrap();
    convert(&input, &output, &overwrite()).unwrap();
}

#[test]
fn refuses_animations_instead_of_dropping_frames() {
    let dir = tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);

    // A PNG becomes animated with an acTL chunk after its 33-byte header.
    RgbImage::new(4, 4).save(path("a.png")).unwrap();
    let mut png = fs::read(path("a.png")).unwrap();
    png.splice(
        33..33,
        *b"\x00\x00\x00\x08acTL\x00\x00\x00\x02\x00\x00\x00\x00\xF3\x8D\x93p",
    );
    fs::write(path("a.png"), png).unwrap();

    // An animated WebP wraps a still image's chunk in a frame.
    RgbImage::new(4, 4).save(path("a.webp")).unwrap();
    let still = fs::read(path("a.webp")).unwrap();
    let chunk = |name: &[u8; 4], data: &[u8]| {
        [&name[..], &(data.len() as u32).to_le_bytes(), data].concat()
    };
    let size = [3, 0, 0, 3, 0, 0]; // Width and height, each less one.
    let frame = [&[0; 6][..], &size, &[100, 0, 0, 0], &still[12..]].concat();
    let chunks = [
        b"WEBP".to_vec(),
        chunk(b"VP8X", &[&[2, 0, 0, 0][..], &size].concat()),
        chunk(b"ANIM", &[0; 6]),
        chunk(b"ANMF", &frame),
    ];
    fs::write(path("a.webp"), chunk(b"RIFF", &chunks.concat())).unwrap();

    for name in ["a.png", "a.webp"] {
        let error = convert(&path(name), &path("out.jpg"), &overwrite()).unwrap_err();
        assert!(matches!(error, Error::Animated { .. }), "{name}: {error}");
        assert!(!path("out.jpg").exists());
    }
}
