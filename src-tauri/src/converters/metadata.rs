use crate::detect::Format;
use crate::error::AppError;
use std::io::{Read, Write};
use std::path::Path;

const OOXML_CORE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:dcmitype="http://purl.org/dc/dcmitype/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"></cp:coreProperties>"#;

const OOXML_APP: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"></Properties>"#;

const OOXML_CUSTOM: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/custom-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes"></Properties>"#;

pub fn strip_document(path: &Path, format: Format) -> Result<(), AppError> {
    match format {
        Format::Pdf => strip_pdf_metadata(path),
        Format::Docx | Format::Xlsx | Format::Pptx | Format::Odt => strip_office_metadata(path),
        _ => Ok(()),
    }
}

pub fn strip_pdf_metadata(path: &Path) -> Result<(), AppError> {
    use lopdf::{Dictionary, Document, Object};

    let fail = |e: lopdf::Error| AppError::MetadataStrip(e.to_string());
    let mut doc = Document::load(path).map_err(fail)?;

    if let Some(id) = doc
        .trailer
        .get(b"Info")
        .ok()
        .and_then(|o| o.as_reference().ok())
    {
        if let Some(entry) = doc.objects.get_mut(&id) {
            *entry = Object::Dictionary(Dictionary::new());
        }
    }

    if let Ok(catalog) = doc.catalog_mut() {
        catalog.remove(b"Metadata");
    }

    let xmp: Vec<_> = doc
        .objects
        .iter()
        .filter_map(|(id, obj)| {
            let stream = obj.as_stream().ok()?;
            let kind = stream.dict.get(b"Type").ok()?.as_name().ok()?;
            (kind == b"Metadata").then_some(*id)
        })
        .collect();
    for id in xmp {
        doc.objects.remove(&id);
    }

    doc.save(path)
        .map_err(|e| AppError::MetadataStrip(e.to_string()))?;
    Ok(())
}

fn odf_meta(original: &str) -> String {
    let version = original
        .split("office:version=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .filter(|v| v.len() <= 8 && v.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .unwrap_or("1.2");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" office:version="{version}"><office:meta/></office:document-meta>"#
    )
}

pub fn strip_office_metadata(path: &Path) -> Result<(), AppError> {
    let fail = |e: zip::result::ZipError| AppError::MetadataStrip(e.to_string());
    let source = std::fs::read(path)?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&source)).map_err(fail)?;
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::with_capacity(source.len())));
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for i in 0..archive.len() {
        let name = archive.by_index_raw(i).map_err(fail)?.name().to_string();
        let replacement = match name.as_str() {
            "docProps/core.xml" => Some(OOXML_CORE.to_string()),
            "docProps/app.xml" => Some(OOXML_APP.to_string()),
            "docProps/custom.xml" => Some(OOXML_CUSTOM.to_string()),
            "meta.xml" => {
                let mut original = String::new();
                archive
                    .by_index(i)
                    .map_err(fail)?
                    .read_to_string(&mut original)?;
                Some(odf_meta(&original))
            }
            _ => None,
        };
        match replacement {
            Some(xml) => {
                out.start_file(name, deflated).map_err(fail)?;
                out.write_all(xml.as_bytes())?;
            }
            None => {
                let entry = archive.by_index_raw(i).map_err(fail)?;
                out.raw_copy_file(entry).map_err(fail)?;
            }
        }
    }

    let bytes = out.finish().map_err(fail)?.into_inner();
    std::fs::write(path, bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;

    fn zip_with(entries: &[(&str, &str, zip::CompressionMethod)]) -> Vec<u8> {
        let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, body, method) in entries {
            w.start_file(
                *name,
                SimpleFileOptions::default().compression_method(*method),
            )
            .unwrap();
            w.write_all(body.as_bytes()).unwrap();
        }
        w.finish().unwrap().into_inner()
    }

    fn read(bytes: &[u8], name: &str) -> String {
        let mut a = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut s = String::new();
        a.by_name(name).unwrap().read_to_string(&mut s).unwrap();
        s
    }

    #[test]
    fn docx_author_and_company_are_removed() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.docx");
        std::fs::write(
            &p,
            zip_with(&[
                (
                    "[Content_Types].xml",
                    "<Types/>",
                    zip::CompressionMethod::Deflated,
                ),
                (
                    "docProps/core.xml",
                    "<cp:coreProperties><dc:creator>Jane Roe</dc:creator></cp:coreProperties>",
                    zip::CompressionMethod::Deflated,
                ),
                (
                    "docProps/app.xml",
                    "<Properties><Company>Acme</Company></Properties>",
                    zip::CompressionMethod::Deflated,
                ),
                (
                    "word/document.xml",
                    "<w:document>Jane Roe wrote this</w:document>",
                    zip::CompressionMethod::Deflated,
                ),
            ]),
        )
        .unwrap();
        strip_office_metadata(&p).unwrap();
        let bytes = std::fs::read(&p).unwrap();
        assert!(!read(&bytes, "docProps/core.xml").contains("Jane"));
        assert!(!read(&bytes, "docProps/app.xml").contains("Acme"));
        assert!(read(&bytes, "word/document.xml").contains("Jane Roe wrote this"));
    }

    #[test]
    fn odt_meta_is_emptied_and_mimetype_stays_first_and_stored() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.odt");
        std::fs::write(
            &p,
            zip_with(&[
                ("mimetype", "application/vnd.oasis.opendocument.text", zip::CompressionMethod::Stored),
                ("meta.xml", r#"<office:document-meta office:version="1.3"><office:meta><meta:initial-creator>Jane Roe</meta:initial-creator></office:meta></office:document-meta>"#, zip::CompressionMethod::Deflated),
                ("content.xml", "<office:document-content/>", zip::CompressionMethod::Deflated),
            ]),
        )
        .unwrap();
        strip_office_metadata(&p).unwrap();
        let bytes = std::fs::read(&p).unwrap();
        let meta = read(&bytes, "meta.xml");
        assert!(!meta.contains("Jane"));
        assert!(meta.contains(r#"office:version="1.3""#));
        let mut a = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let first = a.by_index(0).unwrap();
        assert_eq!(first.name(), "mimetype");
        assert_eq!(first.compression(), zip::CompressionMethod::Stored);
    }

    #[test]
    fn pdf_info_and_xmp_are_removed() {
        use lopdf::{dictionary, Document, Object, Stream};
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.pdf");
        let mut doc = Document::with_version("1.5");
        let info = doc.add_object(dictionary! { "Author" => Object::string_literal("Jane Roe"), "Producer" => Object::string_literal("Writer") });
        let xmp = doc.add_object(Stream::new(
            dictionary! { "Type" => "Metadata", "Subtype" => "XML" },
            b"<x:xmpmeta>Jane Roe</x:xmpmeta>".to_vec(),
        ));
        let pages = doc.add_object(
            dictionary! { "Type" => "Pages", "Kids" => Vec::<Object>::new(), "Count" => 0 },
        );
        let catalog = doc
            .add_object(dictionary! { "Type" => "Catalog", "Pages" => pages, "Metadata" => xmp });
        doc.trailer.set("Root", catalog);
        doc.trailer.set("Info", info);
        doc.save(&p).unwrap();

        strip_pdf_metadata(&p).unwrap();
        let raw = std::fs::read(&p).unwrap();
        assert!(!raw.windows(8).any(|w| w == b"Jane Roe"));
        let reloaded = Document::load(&p).unwrap();
        assert!(reloaded.catalog().unwrap().get(b"Metadata").is_err());
    }
}
