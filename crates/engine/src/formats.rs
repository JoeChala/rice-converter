use std::path::Path;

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
