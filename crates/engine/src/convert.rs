use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;

use image::codecs::jpeg::{JpegDecoder, JpegEncoder};
use image::codecs::png::{PngDecoder, PngEncoder};
use image::codecs::webp::{WebPDecoder, WebPEncoder};
use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageError, ImageResult};

use crate::{Error, FileType, detect_file_type, detect_file_type_from_contents};

#[derive(Debug, Clone)]
pub struct ConvertOptions {
    /// Replace the output file if it already exists.
    pub overwrite: bool,
    /// JPEG quality from 1 to 100; values outside that are clamped. Only JPEG uses it.
    pub quality: u8,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            overwrite: false,
            quality: 90,
        }
    }
}

impl FileType {
    /// Whether [`convert`] supports this pair of types.
    pub fn can_convert_to(self, to: FileType) -> bool {
        let is_image = |kind| matches!(kind, FileType::Jpeg | FileType::Png | FileType::WebP);
        self != to && is_image(self) && is_image(to)
    }
}

/// Converts `input` to the type named by `output`'s extension.
///
/// The input type comes from its contents, not its extension. The output
/// appears only once it is complete, so a failure never leaves a partial file.
///
/// JPEG has no transparency, so transparent areas become white. WebP output is
/// lossless. Animations are refused, because only one frame would survive.
pub fn convert(input: &Path, output: &Path, options: &ConvertOptions) -> Result<(), Error> {
    let read_error = |source| Error::Read {
        path: input.into(),
        source,
    };
    let from = detect_file_type_from_contents(input)
        .map_err(read_error)?
        .ok_or_else(|| Error::UnknownType { path: input.into() })?;
    let to = detect_file_type(output).ok_or_else(|| Error::UnknownType {
        path: output.into(),
    })?;

    if !from.can_convert_to(to) {
        return Err(Error::Unsupported { from, to });
    }
    // Possible when the input has the wrong extension, such as a PNG named `a.jpg`.
    if let (Ok(input), Ok(real_output)) = (input.canonicalize(), output.canonicalize())
        && input == real_output
    {
        return Err(Error::OutputIsInput {
            path: output.into(),
        });
    }
    // Fails early; `save` checks again when it puts the file in place.
    if !options.overwrite && output.exists() {
        return Err(Error::OutputExists {
            path: output.into(),
        });
    }

    let reader = BufReader::new(File::open(input).map_err(read_error)?);
    let (image, icc_profile) = decode_file(reader, from)
        .map_err(|source| Error::Decode {
            path: input.into(),
            source,
        })?
        .ok_or_else(|| Error::Animated { path: input.into() })?;

    save(output, options.overwrite, |writer| match to {
        FileType::Jpeg => {
            let encoder = JpegEncoder::new_with_quality(writer, options.quality);
            encode(&flatten_onto_white(&image), icc_profile, encoder)
        }
        FileType::Png => encode(&image, icc_profile, PngEncoder::new(writer)),
        FileType::WebP => encode(
            &to_8_bit_colour(&image),
            icc_profile,
            WebPEncoder::new_lossless(writer),
        ),
        FileType::Pdf => unreachable!("`can_convert_to` rejects PDF"),
    })
}

type Decoded = (DynamicImage, Option<Vec<u8>>);

/// Returns `None` for an animation.
fn decode_file(reader: BufReader<File>, from: FileType) -> ImageResult<Option<Decoded>> {
    match from {
        FileType::Jpeg => decode(JpegDecoder::new(reader)?).map(Some),
        FileType::Png => {
            let decoder = PngDecoder::new(reader)?;
            if decoder.is_apng()? {
                return Ok(None);
            }
            decode(decoder).map(Some)
        }
        FileType::WebP => {
            let decoder = WebPDecoder::new(reader)?;
            if decoder.has_animation() {
                return Ok(None);
            }
            decode(decoder).map(Some)
        }
        FileType::Pdf => unreachable!("`can_convert_to` rejects PDF"),
    }
}

/// Returns the upright image and its colour profile, if it has one.
fn decode(mut decoder: impl ImageDecoder) -> ImageResult<Decoded> {
    decoder.set_limits(image::Limits::default())?;
    let icc_profile = decoder.icc_profile()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    // The output carries no Exif, so the rotation has to go into the pixels.
    image.apply_orientation(orientation);
    Ok((image, icc_profile))
}

fn encode(
    image: &DynamicImage,
    icc_profile: Option<Vec<u8>>,
    mut encoder: impl ImageEncoder,
) -> ImageResult<()> {
    // Decoding turns CMYK into RGB, which leaves a CMYK profile wrong for the pixels.
    // Bytes 16 to 19 of a profile name its colour space.
    let colour_space: &[u8] = if image.color().has_color() {
        b"RGB "
    } else {
        b"GRAY"
    };
    if let Some(profile) = icc_profile.filter(|p| p.get(16..20) == Some(colour_space)) {
        encoder
            .set_icc_profile(profile)
            .map_err(ImageError::Unsupported)?;
    }
    image.write_with_encoder(encoder)
}

/// Returns the only kind of image WebP can hold: 8 bits per channel, never grey.
fn to_8_bit_colour(image: &DynamicImage) -> DynamicImage {
    if image.color().has_alpha() {
        image.to_rgba8().into()
    } else {
        image.to_rgb8().into()
    }
}

/// Returns an opaque 8-bit image, which is all that JPEG can hold.
fn flatten_onto_white(image: &DynamicImage) -> DynamicImage {
    let mut rgba = image.to_rgba8();
    for pixel in rgba.pixels_mut() {
        let [r, g, b, alpha] = pixel.0;
        let alpha = u32::from(alpha);
        let blend =
            |channel| ((u32::from(channel) * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
        pixel.0 = [blend(r), blend(g), blend(b), 255];
    }
    let flat = DynamicImage::from(rgba);
    if image.color().has_color() {
        flat.to_rgb8().into()
    } else {
        flat.to_luma8().into()
    }
}

/// Writes to a temporary file, then moves it to `output` once `write` succeeds.
fn save(
    output: &Path,
    overwrite: bool,
    write: impl FnOnce(&mut BufWriter<&mut File>) -> ImageResult<()>,
) -> Result<(), Error> {
    let write_error = |source| Error::Write {
        path: output.into(),
        source,
    };

    // The temporary file must share the output's folder for the final rename to be atomic.
    let folder = match output.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        // tempfile defaults to owner-only; use the usual mode for new files.
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o666));
    }
    let mut temp = builder.tempfile_in(folder).map_err(write_error)?;

    let mut writer = BufWriter::new(temp.as_file_mut());
    write(&mut writer).map_err(|source| Error::Encode {
        path: output.into(),
        source,
    })?;
    writer.flush().map_err(write_error)?;
    drop(writer);
    temp.as_file().sync_all().map_err(write_error)?;

    let saved = if overwrite {
        temp.persist(output)
    } else {
        temp.persist_noclobber(output)
    };
    saved.map(drop).map_err(|error| match error.error.kind() {
        io::ErrorKind::AlreadyExists => Error::OutputExists {
            path: output.into(),
        },
        _ => write_error(error.error),
    })
}
