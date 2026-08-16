use std::path::Path;
use std::fs;
#[derive(Debug, PartialEq)]
pub enum FileType {
    Jpeg,
    Png,
    Pdf,
}

pub fn detect_file_type(path: &Path) -> Option<FileType> {
    let extension = path.extension()?.to_str()?;

    match extension.to_lowercase().as_str() {
        "jpg" | "jpeg" => Some(FileType::Jpeg),
        "png" => Some(FileType::Png),
        "pdf" => Some(FileType::Pdf),
        _ => None,
    }
}
pub fn detect_file_type_from_contents(
    path: &Path,
) -> std::io::Result<Option<FileType>> {
    let bytes = fs::read(path)?;

    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Ok(Some(FileType::Jpeg));
    }

    if bytes.starts_with(&[
        0x89, 0x50, 0x4E, 0x47,
        0x0D, 0x0A, 0x1A, 0x0A,
    ]) {
        return Ok(Some(FileType::Png));
    }

    if bytes.starts_with(b"%PDF-") {
        return Ok(Some(FileType::Pdf));
    }

    Ok(None)
}