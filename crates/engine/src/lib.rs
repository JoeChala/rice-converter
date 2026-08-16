pub mod formats;

#[cfg(test)]
mod tests {
    use super::formats::{FileType, detect_file_type};
    use std::path::Path;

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
}
