pub mod data;
pub mod document;
pub mod image;
pub mod metadata;
pub mod raw;
pub mod svg;

use crate::detect::Format;
use crate::error::AppError;
use crate::sidecar::Tools;
use std::path::{Path, PathBuf};
use tokio::sync::watch;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Engine {
    Native,
    Pandoc,
    Soffice,
}

pub fn engine(from: Format, to: Format) -> Option<Engine> {
    use Engine::*;
    use Format::*;
    let engine = match (from, to) {
        (Jpeg | Png | WebP | Tiff | Bmp | Avif | Heic, Jpeg | Png | WebP | Tiff | Bmp | Avif)
            if from != to =>
        {
            Native
        }
        (Svg, Png | Jpeg | WebP) => Native,
        (Raw, Jpeg | Png | Tiff) => Native,
        (Csv, Json) | (Json, Csv) => Native,
        (Xlsx | Xls, Csv | Json) => Native,
        (Markdown, Html | Txt) => Native,
        (Txt, Html) => Native,
        (Pdf, Txt) => Native,
        (Markdown, Docx | Odt) => Pandoc,
        (Html, Markdown | Txt | Docx | Odt) => Pandoc,
        (Docx | Odt, Html | Txt | Markdown) => Pandoc,
        (Docx, Odt) | (Odt, Docx) => Pandoc,
        (Epub, Html | Txt | Markdown | Docx) => Pandoc,
        (Markdown | Html | Txt | Docx | Doc | Odt | Xlsx | Xls | Pptx | Ppt, Pdf) => Soffice,
        (Doc, Docx | Odt) => Soffice,
        (Txt, Docx | Odt) => Soffice,
        (Xls, Xlsx) | (Ppt, Pptx) => Soffice,
        _ => return None,
    };
    Some(engine)
}

#[derive(Debug, Clone)]
pub struct Options {
    pub quality: u8,
    pub max_dimension: Option<u32>,
    pub strip_metadata: bool,
}

#[derive(Debug, Clone)]
pub struct Request {
    pub input: PathBuf,
    pub output: PathBuf,
    pub from: Format,
    pub to: Format,
    pub options: Options,
}

#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct Decoders {
    pub heic: bool,
    pub avif: bool,
}

pub fn decoders() -> Decoders {
    use libheif_rs::{CompressionFormat, LibHeif};
    let lib = LibHeif::new();
    Decoders {
        heic: !lib
            .decoder_descriptors(4, Some(CompressionFormat::Hevc))
            .is_empty(),
        avif: !lib
            .decoder_descriptors(4, Some(CompressionFormat::Av1))
            .is_empty(),
    }
}

pub async fn convert(
    request: Request,
    tools: &Tools,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(), AppError> {
    let from = request.from;
    let to = request.to;
    let unsupported = || AppError::UnsupportedConversion {
        from: from.display_name().into(),
        to: to.display_name().into(),
    };
    match engine(from, to).ok_or_else(unsupported)? {
        Engine::Native => blocking(move || native(&request)).await,
        Engine::Pandoc => {
            let program = tools
                .pandoc
                .as_deref()
                .ok_or(AppError::ToolMissing("Pandoc"))?;
            document::pandoc(program, &request, cancel).await
        }
        Engine::Soffice => {
            let program = tools
                .soffice
                .as_deref()
                .ok_or(AppError::ToolMissing("LibreOffice"))?;
            document::soffice(program, &request, cancel).await
        }
    }
}

fn native(request: &Request) -> Result<(), AppError> {
    match request.from.category() {
        "image" => image::convert(request),
        "data" => data::convert(request),
        _ => document::native(request),
    }
}

pub async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    match tokio::task::spawn_blocking(move || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
    })
    .await
    {
        Ok(Ok(result)) => result,
        Ok(Err(_)) => Err(AppError::ConversionFailed(
            "The converter stopped unexpectedly on this file.".into(),
        )),
        Err(e) => Err(AppError::ConversionFailed(e.to_string())),
    }
}

pub fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "output".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use Format::*;

    fn parse_table(source: &str, name: &str) -> BTreeMap<String, BTreeSet<String>> {
        let start = source
            .find(&format!("export const {name}"))
            .unwrap_or_else(|| panic!("{name} not found in formats.ts"));
        let body = &source[start..];
        let open = body.find("= {").unwrap() + 3;
        let close = body[open..].find("\n};").unwrap() + open;
        let mut table = BTreeMap::new();
        for line in body[open..close].lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (key, rest) = line.split_once(':').unwrap();
            let list = rest.trim().trim_end_matches(',');
            let list = list.trim_start_matches('[').trim_end_matches(']');
            let values = list
                .split(',')
                .map(|v| v.trim().trim_matches('"').to_string())
                .filter(|v| !v.is_empty())
                .collect();
            table.insert(key.trim().to_string(), values);
        }
        table
    }

    fn id(format: Format) -> String {
        serde_json::to_value(format)
            .unwrap()
            .as_str()
            .unwrap()
            .to_string()
    }

    #[test]
    fn the_ui_offers_exactly_what_the_backend_can_route() {
        let source = include_str!("../../../src/lib/formats.ts");
        let offered = parse_table(source, "CONVERTIBLE_TO");
        let pandoc = parse_table(source, "PANDOC_ROUTES");
        let soffice = parse_table(source, "LIBREOFFICE_ROUTES");

        for from in Format::ALL {
            for to in Format::ALL {
                let in_ui = offered.get(&id(from)).is_some_and(|t| t.contains(&id(to)));
                let ui_engine = if !in_ui {
                    None
                } else if soffice.get(&id(from)).is_some_and(|t| t.contains(&id(to))) {
                    Some(Engine::Soffice)
                } else if pandoc.get(&id(from)).is_some_and(|t| t.contains(&id(to))) {
                    Some(Engine::Pandoc)
                } else {
                    Some(Engine::Native)
                };
                assert_eq!(
                    ui_engine,
                    engine(from, to),
                    "{from:?} to {to:?}: formats.ts and converters::engine disagree"
                );
            }
        }
    }

    #[test]
    fn pdf_is_never_a_pandoc_source_or_target() {
        for other in Format::ALL {
            assert_ne!(engine(Pdf, other), Some(Engine::Pandoc));
            assert_ne!(engine(other, Pdf), Some(Engine::Pandoc));
        }
        assert_eq!(engine(Docx, Pdf), Some(Engine::Soffice));
        assert_eq!(engine(Markdown, Pdf), Some(Engine::Soffice));
        assert_eq!(engine(Pdf, Txt), Some(Engine::Native));
        assert_eq!(engine(Pdf, Docx), None);
    }

    #[test]
    fn no_format_converts_to_itself() {
        for f in Format::ALL {
            assert_eq!(engine(f, f), None, "{f:?}");
        }
    }

    #[test]
    fn cross_category_unsupported() {
        assert_eq!(engine(Jpeg, Json), None);
        assert_eq!(engine(Csv, Png), None);
        assert_eq!(engine(Jpeg, Pdf), None);
        assert_eq!(engine(Png, Csv), None);
    }
}
