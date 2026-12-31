use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileType {
    Jpeg,
    Png,
    WebP,
    Pdf,
}

impl fmt::Display for FileType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Jpeg => "JPEG",
            Self::Png => "PNG",
            Self::WebP => "WebP",
            Self::Pdf => "PDF",
        })
    }
}

pub fn detect_file_type(path: &Path) -> Option<FileType> {
    let extension = path.extension()?.to_str()?;

    match extension.to_lowercase().as_str() {
        "jpg" | "jpeg" => Some(FileType::Jpeg),
        "png" => Some(FileType::Png),
        "webp" => Some(FileType::WebP),
        "pdf" => Some(FileType::Pdf),
        _ => None,
    }
}
pub fn detect_file_type_from_contents(path: &Path) -> std::io::Result<Option<FileType>> {
    // The longest signature below is WebP's, at 12 bytes. Shorter files are fine.
    let mut bytes = Vec::with_capacity(12);
    File::open(path)?.take(12).read_to_end(&mut bytes)?;

    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Ok(Some(FileType::Jpeg));
    }

    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Ok(Some(FileType::Png));
    }

    // Bytes 4 to 7 hold the file size.
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return Ok(Some(FileType::WebP));
    }

    if bytes.starts_with(b"%PDF-") {
        return Ok(Some(FileType::Pdf));
    }

    Ok(None)
}
