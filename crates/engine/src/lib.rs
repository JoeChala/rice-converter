mod convert;
mod error;
pub mod formats;

pub use convert::{ConvertOptions, convert};
pub use error::Error;
pub use formats::{FileType, detect_file_type, detect_file_type_from_contents};

#[cfg(test)]
mod tests {
    use super::formats::{FileType, detect_file_type, detect_file_type_from_contents};
    use std::fs;
    use std::path::Path;

    #[test]
    fn missing_file_returns_error() {
        let path = Path::new("/definitely/not/a/real/file");

        let result = detect_file_type_from_contents(path);

        assert!(result.is_err());
    }
    #[test]
    fn detects_jpeg_file() {
        let path = Path::new("photo.jpg");

        let result = detect_file_type(path);

        assert_eq!(result, Some(FileType::Jpeg));
    }

    #[test]
    fn detects_png_file() {
        let path = Path::new("image.png");

        let result = detect_file_type(path);

        assert_eq!(result, Some(FileType::Png));
    }

    #[test]
    fn detects_pdf_file() {
        let path = Path::new("document.pdf");

        let result = detect_file_type(path);

        assert_eq!(result, Some(FileType::Pdf));
    }

    #[test]
    fn detects_unknown_file() {
        let path = Path::new("file.xyz");

        let result = detect_file_type(path);

        assert_eq!(result, None);
    }
    #[test]
    fn detects_jpeg_with_uppercase_extension() {
        let path = Path::new("photo.JPG");

        let result = detect_file_type(path);

        assert_eq!(result, Some(FileType::Jpeg));
    }

    #[test]
    fn detects_jpeg_with_jpeg_extension() {
        let path = Path::new("photo.jpeg");

        let result = detect_file_type(path);

        assert_eq!(result, Some(FileType::Jpeg));
    }

    #[test]
    fn detects_file_without_extension() {
        let path = Path::new("README");

        let result = detect_file_type(path);

        assert_eq!(result, None);
    }
    #[test]
    fn detects_jpeg_from_file_contents() {
        let path = std::env::temp_dir().join("rice-test.jpg");

        let jpeg_header = [0xFF, 0xD8, 0xFF, 0xE0];

        fs::write(&path, jpeg_header).unwrap();

        let result = detect_file_type_from_contents(&path);

        assert_eq!(result.unwrap(), Some(FileType::Jpeg));

        fs::remove_file(path).unwrap();
    }
    #[test]
    fn detects_png_from_file_contents() {
        let path = std::env::temp_dir().join("rice-test.png");

        let png_header = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

        fs::write(&path, png_header).unwrap();

        let result = detect_file_type_from_contents(&path);

        assert_eq!(result.unwrap(), Some(FileType::Png));

        fs::remove_file(path).unwrap();
    }
    #[test]
    fn detects_pdf_from_file_contents() {
        let path = std::env::temp_dir().join("rice-test.pdf");

        fs::write(&path, b"%PDF-1.7").unwrap();

        let result = detect_file_type_from_contents(&path);

        assert_eq!(result.unwrap(), Some(FileType::Pdf));

        fs::remove_file(path).unwrap();
    }
    #[test]
    fn unknown_file_contents_returns_none() {
        let path = std::env::temp_dir().join("rice-test.unknown");

        fs::write(&path, b"hello rice").unwrap();

        let result = detect_file_type_from_contents(&path);

        assert_eq!(result.unwrap(), None);

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn detects_webp() {
        assert_eq!(
            detect_file_type(Path::new("photo.WebP")),
            Some(FileType::WebP)
        );

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file");
        fs::write(&path, b"RIFF\x24\0\0\0WEBPVP8L").unwrap();
        let result = detect_file_type_from_contents(&path);
        assert_eq!(result.unwrap(), Some(FileType::WebP));

        // WAV and AVI files start with RIFF too.
        fs::write(&path, b"RIFF\x24\0\0\0WAVEfmt ").unwrap();
        assert_eq!(detect_file_type_from_contents(&path).unwrap(), None);
    }
}
