use crate::error::AppError;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Jpeg,
    Png,
    WebP,
    Heic,
    Avif,
    Tiff,
    Bmp,
    Svg,
    Raw,

    Pdf,
    Docx,
    Doc,
    Xlsx,
    Xls,
    Pptx,
    Ppt,
    Odt,
    Markdown,
    Epub,
    Html,
    Txt,

    Csv,
    Json,
}

impl Format {
    pub const ALL: [Format; 23] = [
        Format::Jpeg,
        Format::Png,
        Format::WebP,
        Format::Heic,
        Format::Avif,
        Format::Tiff,
        Format::Bmp,
        Format::Svg,
        Format::Raw,
        Format::Pdf,
        Format::Docx,
        Format::Doc,
        Format::Xlsx,
        Format::Xls,
        Format::Pptx,
        Format::Ppt,
        Format::Odt,
        Format::Markdown,
        Format::Epub,
        Format::Html,
        Format::Txt,
        Format::Csv,
        Format::Json,
    ];

    pub fn category(&self) -> &'static str {
        match self {
            Format::Jpeg
            | Format::Png
            | Format::WebP
            | Format::Heic
            | Format::Avif
            | Format::Tiff
            | Format::Bmp
            | Format::Svg
            | Format::Raw => "image",
            Format::Pdf
            | Format::Docx
            | Format::Doc
            | Format::Xlsx
            | Format::Xls
            | Format::Pptx
            | Format::Ppt
            | Format::Odt
            | Format::Markdown
            | Format::Epub
            | Format::Html
            | Format::Txt => "document",
            Format::Csv | Format::Json => "data",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Format::Jpeg => "JPEG",
            Format::Png => "PNG",
            Format::WebP => "WebP",
            Format::Heic => "HEIC",
            Format::Avif => "AVIF",
            Format::Tiff => "TIFF",
            Format::Bmp => "BMP",
            Format::Svg => "SVG",
            Format::Raw => "RAW",
            Format::Pdf => "PDF",
            Format::Docx => "DOCX",
            Format::Doc => "DOC",
            Format::Xlsx => "XLSX",
            Format::Xls => "XLS",
            Format::Pptx => "PPTX",
            Format::Ppt => "PPT",
            Format::Odt => "ODT",
            Format::Markdown => "Markdown",
            Format::Epub => "EPUB",
            Format::Html => "HTML",
            Format::Txt => "TXT",
            Format::Csv => "CSV",
            Format::Json => "JSON",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            Format::Jpeg => "jpg",
            Format::Png => "png",
            Format::WebP => "webp",
            Format::Heic => "heic",
            Format::Avif => "avif",
            Format::Tiff => "tiff",
            Format::Bmp => "bmp",
            Format::Svg => "svg",
            Format::Raw => "tiff",
            Format::Pdf => "pdf",
            Format::Docx => "docx",
            Format::Doc => "doc",
            Format::Xlsx => "xlsx",
            Format::Xls => "xls",
            Format::Pptx => "pptx",
            Format::Ppt => "ppt",
            Format::Odt => "odt",
            Format::Markdown => "md",
            Format::Epub => "epub",
            Format::Html => "html",
            Format::Txt => "txt",
            Format::Csv => "csv",
            Format::Json => "json",
        }
    }

    pub fn from_extension(ext: &str) -> Option<Format> {
        match ext.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" | "jfif" | "jpe" => Some(Format::Jpeg),
            "png" => Some(Format::Png),
            "webp" => Some(Format::WebP),
            "heic" | "heif" | "hif" => Some(Format::Heic),
            "avif" => Some(Format::Avif),
            "tif" | "tiff" => Some(Format::Tiff),
            "bmp" | "dib" => Some(Format::Bmp),
            "svg" => Some(Format::Svg),
            "nef" | "nrw" | "cr2" | "cr3" | "crw" | "dng" | "orf" | "arw" | "srf" | "sr2"
            | "rw2" | "raf" | "pef" | "erf" | "kdc" | "dcr" | "mrw" | "mos" | "3fr" | "iiq"
            | "srw" | "x3f" => Some(Format::Raw),
            "pdf" => Some(Format::Pdf),
            "docx" => Some(Format::Docx),
            "doc" => Some(Format::Doc),
            "xlsx" => Some(Format::Xlsx),
            "xls" => Some(Format::Xls),
            "pptx" => Some(Format::Pptx),
            "ppt" => Some(Format::Ppt),
            "odt" => Some(Format::Odt),
            "md" | "markdown" | "mdown" | "mkd" => Some(Format::Markdown),
            "epub" => Some(Format::Epub),
            "html" | "htm" | "xhtml" => Some(Format::Html),
            "txt" | "text" => Some(Format::Txt),
            "csv" => Some(Format::Csv),
            "json" => Some(Format::Json),
            _ => None,
        }
    }

    fn from_mime(mime: &str) -> Option<Format> {
        match mime {
            "image/jpeg" => Some(Format::Jpeg),
            "image/png" => Some(Format::Png),
            "image/webp" => Some(Format::WebP),
            "image/heic" | "image/heif" | "image/heic-sequence" | "image/heif-sequence" => {
                Some(Format::Heic)
            }
            "image/avif" => Some(Format::Avif),
            "image/tiff" => Some(Format::Tiff),
            "image/bmp" => Some(Format::Bmp),
            "image/svg+xml" => Some(Format::Svg),
            "image/x-canon-cr2" => Some(Format::Raw),
            "application/pdf" => Some(Format::Pdf),
            "application/epub+zip" => Some(Format::Epub),
            "application/msword" => Some(Format::Doc),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => {
                Some(Format::Docx)
            }
            "application/vnd.ms-excel" => Some(Format::Xls),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
                Some(Format::Xlsx)
            }
            "application/vnd.ms-powerpoint" => Some(Format::Ppt),
            "application/vnd.openxmlformats-officedocument.presentationml.presentation" => {
                Some(Format::Pptx)
            }
            "application/vnd.oasis.opendocument.text" => Some(Format::Odt),
            "text/html" => Some(Format::Html),
            _ => None,
        }
    }
}

pub fn detect(path: &Path) -> Result<Format, AppError> {
    let by_extension = path
        .extension()
        .and_then(|e| e.to_str())
        .and_then(Format::from_extension);

    if by_extension == Some(Format::Raw) {
        return Ok(Format::Raw);
    }

    if let Ok(bytes) = read_header(path) {
        if let Some(kind) = infer::get(&bytes) {
            if let Some(fmt) = Format::from_mime(kind.mime_type()) {
                return Ok(fmt);
            }
        }
    }

    by_extension.ok_or_else(|| {
        AppError::DetectionFailed(
            path.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string()),
        )
    })
}

fn read_header(path: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut f = std::fs::File::open(path)?;
    let mut buf = Vec::with_capacity(8192);
    f.by_ref().take(8192).read_to_end(&mut buf)?;
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn tiff_header() -> Vec<u8> {
        let mut data = b"MM\x00\x2a\x00\x00\x00\x08".to_vec();
        data.resize(512, 0);
        data
    }

    #[test]
    fn ext_fallback_jpeg() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("photo.jpg");
        fs::write(&p, b"not-real-jpeg").unwrap();
        assert_eq!(detect(&p).unwrap(), Format::Jpeg);
    }

    #[test]
    fn ext_fallback_csv() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("data.csv");
        fs::write(&p, b"a,b\n1,2").unwrap();
        assert_eq!(detect(&p).unwrap(), Format::Csv);
    }

    #[test]
    fn ext_fallback_markdown() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("readme.md");
        fs::write(&p, b"# hello").unwrap();
        assert_eq!(detect(&p).unwrap(), Format::Markdown);
    }

    #[test]
    fn unknown_extension_returns_err() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("file.zzz999");
        fs::write(&p, b"garbage").unwrap();
        assert!(detect(&p).is_err());
    }

    #[test]
    fn tiff_based_raw_files_are_raw_not_tiff() {
        let dir = tempdir().unwrap();
        for name in [
            "photo.nef",
            "photo.NEF",
            "photo.dng",
            "photo.arw",
            "photo.pef",
            "photo.orf",
        ] {
            let p = dir.path().join(name);
            fs::write(&p, tiff_header()).unwrap();
            assert_eq!(detect(&p).unwrap(), Format::Raw, "{name}");
        }
    }

    #[test]
    fn a_real_tiff_stays_tiff() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("scan.tif");
        fs::write(&p, tiff_header()).unwrap();
        assert_eq!(detect(&p).unwrap(), Format::Tiff);
    }

    #[test]
    fn magic_bytes_beat_a_wrong_extension() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("really-a-png.jpg");
        let mut data = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        data.resize(64, 0);
        fs::write(&p, &data).unwrap();
        assert_eq!(detect(&p).unwrap(), Format::Png);
    }

    #[test]
    fn every_format_has_names_and_a_category() {
        for f in Format::ALL {
            assert!(!f.display_name().is_empty(), "{f:?} has empty display name");
            assert!(!f.extension().is_empty(), "{f:?} has empty extension");
            assert!(!f.category().is_empty(), "{f:?} has empty category");
        }
    }

    #[test]
    fn format_categories_correct() {
        assert_eq!(Format::Jpeg.category(), "image");
        assert_eq!(Format::Pdf.category(), "document");
        assert_eq!(Format::Csv.category(), "data");
        assert_eq!(Format::Json.category(), "data");
        assert_eq!(Format::Markdown.category(), "document");
    }
}
