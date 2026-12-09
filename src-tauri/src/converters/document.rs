use crate::converters::{blocking, file_stem, metadata, Request};
use crate::detect::Format;
use crate::error::AppError;
use crate::sidecar;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use tokio::sync::watch;

const STRIP_META_FILTER: &str = "function Meta(meta)\n  return pandoc.Meta({})\nend\n";

const PAGE_STYLE: &str = "body{font-family:sans-serif;line-height:1.5;max-width:46em;margin:2em auto;padding:0 1em}pre,code{font-family:monospace}pre{white-space:pre-wrap}table{border-collapse:collapse}td,th{border:1px solid #999;padding:.25em .5em}img{max-width:100%}";

fn failed(e: impl std::fmt::Display) -> AppError {
    AppError::ConversionFailed(e.to_string())
}

pub fn native(request: &Request) -> Result<(), AppError> {
    match (request.from, request.to) {
        (Format::Markdown, Format::Html) => {
            let md = std::fs::read_to_string(&request.input)?;
            let html = html_document(&file_stem(&request.input), &markdown_body(&md, false), None);
            std::fs::write(&request.output, html)?;
            Ok(())
        }
        (Format::Markdown, Format::Txt) => markdown_to_txt(request),
        (Format::Txt, Format::Html) => {
            let text = read_text(&request.input)?;
            let html = html_document(&file_stem(&request.input), &text_body(&text), None);
            std::fs::write(&request.output, html)?;
            Ok(())
        }
        (Format::Pdf, Format::Txt) => pdf_to_txt(request),
        (Format::Xlsx | Format::Xls, Format::Csv) => spreadsheet_to_csv(request),
        (Format::Xlsx | Format::Xls, Format::Json) => spreadsheet_to_json(request),
        (from, to) => Err(AppError::UnsupportedConversion {
            from: from.display_name().into(),
            to: to.display_name().into(),
        }),
    }
}

fn read_text(path: &Path) -> Result<String, AppError> {
    let bytes = std::fs::read(path)?;
    let text = match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => e.into_bytes().iter().map(|&b| b as char).collect(),
    };
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

pub fn html_document(title: &str, body: &str, base: Option<&Path>) -> String {
    let base = base
        .map(|dir| {
            let mut url = sidecar::file_url(dir);
            if !url.ends_with('/') {
                url.push('/');
            }
            format!("<base href=\"{}\">", escape(&url))
        })
        .unwrap_or_default();
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n{base}<title>{}</title>\n<style>{PAGE_STYLE}</style>\n</head>\n<body>\n{body}</body>\n</html>\n",
        escape(title)
    )
}

fn markdown_options() -> pulldown_cmark::Options {
    use pulldown_cmark::Options;
    Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
}

pub fn markdown_body(md: &str, drop_remote_images: bool) -> String {
    use pulldown_cmark::{Event, Parser, Tag};
    let events = Parser::new_ext(md, markdown_options()).map(|event| match event {
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) if drop_remote_images && is_remote(&dest_url) => Event::Start(Tag::Image {
            link_type,
            dest_url: "".into(),
            title,
            id,
        }),
        other => other,
    });
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, events);
    html
}

fn is_remote(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("http:")
        || lower.starts_with("https:")
        || lower.starts_with("ftp:")
        || lower.starts_with("//")
}

pub fn text_body(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut html = String::new();
    for paragraph in normalized
        .split("\n\n")
        .map(|p| p.trim_matches('\n'))
        .filter(|p| !p.trim().is_empty())
    {
        let lines: Vec<String> = paragraph.lines().map(escape).collect();
        html.push_str("<p>");
        html.push_str(&lines.join("<br>\n"));
        html.push_str("</p>\n");
    }
    html
}

fn markdown_to_txt(request: &Request) -> Result<(), AppError> {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};

    let md = std::fs::read_to_string(&request.input)?;
    let mut out = String::new();
    for event in Parser::new_ext(&md, markdown_options()) {
        match event {
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::SoftBreak => out.push(' '),
            Event::HardBreak => out.push('\n'),
            Event::Start(Tag::Item) => out.push_str("- "),
            Event::End(TagEnd::Paragraph) | Event::End(TagEnd::Heading(_)) => out.push_str("\n\n"),
            Event::End(TagEnd::Item)
            | Event::End(TagEnd::CodeBlock)
            | Event::End(TagEnd::TableRow)
            | Event::End(TagEnd::TableHead) => out.push('\n'),
            Event::End(TagEnd::TableCell) => out.push('\t'),
            Event::TaskListMarker(done) => out.push_str(if done { "[x] " } else { "[ ] " }),
            Event::Rule => out.push_str("\n---\n\n"),
            _ => {}
        }
    }
    std::fs::write(&request.output, out.trim_end().to_string() + "\n")?;
    Ok(())
}

fn pdf_to_txt(request: &Request) -> Result<(), AppError> {
    let mut doc = lopdf::Document::load(&request.input)
        .map_err(|e| AppError::ConversionFailed(format!("Could not read this PDF: {e}")))?;
    if doc.is_encrypted() && doc.decrypt("").is_err() {
        return Err(AppError::ConversionFailed(
            "This PDF is protected with a password.".into(),
        ));
    }
    let pages: Vec<u32> = doc.get_pages().keys().copied().collect();
    let mut text = String::new();
    for page in pages {
        if let Ok(page_text) = doc.extract_text(&[page]) {
            text.push_str(page_text.trim_end());
            text.push_str("\n\n");
        }
    }
    if text.trim().is_empty() {
        return Err(AppError::ConversionFailed(
            "No text found in this PDF. It may contain scanned pages only.".into(),
        ));
    }
    std::fs::write(&request.output, text.trim_end().to_string() + "\n")?;
    Ok(())
}

fn first_sheet(request: &Request) -> Result<calamine::Range<calamine::Data>, AppError> {
    use calamine::{open_workbook_auto, Reader};
    let mut workbook = open_workbook_auto(&request.input).map_err(failed)?;
    let first = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| AppError::ConversionFailed("This workbook has no sheets.".into()))?;
    workbook.worksheet_range(&first).map_err(failed)
}

fn spreadsheet_to_csv(request: &Request) -> Result<(), AppError> {
    let range = first_sheet(request)?;
    let mut writer = csv::Writer::from_path(&request.output).map_err(failed)?;
    for row in range.rows() {
        let cells: Vec<String> = row.iter().map(|c| c.to_string()).collect();
        writer.write_record(&cells).map_err(failed)?;
    }
    writer.flush().map_err(failed)?;
    Ok(())
}

fn spreadsheet_to_json(request: &Request) -> Result<(), AppError> {
    use calamine::Data;
    let range = first_sheet(request)?;
    let mut rows = range.rows();
    let headers: Vec<String> = rows
        .next()
        .map(|r| r.iter().map(|c| c.to_string()).collect())
        .unwrap_or_default();

    let records: Vec<serde_json::Value> = rows
        .map(|row| {
            let obj: serde_json::Map<String, serde_json::Value> = headers
                .iter()
                .zip(row.iter())
                .map(|(k, v)| {
                    let value = match v {
                        Data::Int(i) => serde_json::Value::Number((*i).into()),
                        Data::Float(f) => serde_json::json!(f),
                        Data::Bool(b) => serde_json::Value::Bool(*b),
                        Data::Empty => serde_json::Value::Null,
                        other => serde_json::Value::String(other.to_string()),
                    };
                    (k.clone(), value)
                })
                .collect();
            serde_json::Value::Object(obj)
        })
        .collect();

    let json = serde_json::to_string_pretty(&records).map_err(failed)?;
    std::fs::write(&request.output, json)?;
    Ok(())
}

fn pandoc_reader(format: Format) -> Option<&'static str> {
    Some(match format {
        Format::Markdown => "markdown",
        Format::Html => "html",
        Format::Docx => "docx",
        Format::Odt => "odt",
        Format::Epub => "epub",
        _ => return None,
    })
}

fn pandoc_writer(format: Format) -> Option<&'static str> {
    Some(match format {
        Format::Markdown => "gfm",
        Format::Html => "html5",
        Format::Txt => "plain",
        Format::Docx => "docx",
        Format::Odt => "odt",
        _ => return None,
    })
}

pub fn pandoc_args(request: &Request, filter: Option<&Path>) -> Result<Vec<OsString>, AppError> {
    let unsupported = || AppError::UnsupportedConversion {
        from: request.from.display_name().into(),
        to: request.to.display_name().into(),
    };
    let reader = pandoc_reader(request.from).ok_or_else(unsupported)?;
    let writer = pandoc_writer(request.to).ok_or_else(unsupported)?;

    let mut args: Vec<OsString> = vec![
        "--sandbox".into(),
        "-f".into(),
        reader.into(),
        "-t".into(),
        writer.into(),
    ];
    match request.to {
        Format::Html => {
            args.push("--standalone".into());
            args.push("--embed-resources".into());
            args.push("-V".into());
            args.push(format!("pagetitle={}", file_stem(&request.input)).into());
        }
        Format::Txt | Format::Markdown => args.push("--wrap=none".into()),
        _ => {}
    }
    if let Some(filter) = filter {
        args.push("--lua-filter".into());
        args.push(filter.as_os_str().to_owned());
    }
    args.push("-o".into());
    args.push(request.output.as_os_str().to_owned());
    args.push(request.input.as_os_str().to_owned());
    Ok(args)
}

pub async fn pandoc(
    program: &Path,
    request: &Request,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(), AppError> {
    let scratch = tempfile::Builder::new().prefix("zconvert-").tempdir()?;
    let filter = if request.options.strip_metadata {
        let path = scratch.path().join("strip-meta.lua");
        std::fs::write(&path, STRIP_META_FILTER)?;
        Some(path)
    } else {
        None
    };
    let args = pandoc_args(request, filter.as_deref())?;
    sidecar::run("Pandoc", program, &args, cancel).await?;
    finish(request).await
}

fn soffice_filter(format: Format) -> Option<&'static str> {
    Some(match format {
        Format::Pdf => "pdf",
        Format::Docx => "docx:MS Word 2007 XML",
        Format::Odt => "odt",
        Format::Xlsx => "xlsx:Calc MS Excel 2007 XML",
        Format::Pptx => "pptx:Impress MS PowerPoint 2007 XML",
        _ => return None,
    })
}

fn work_root(program: &Path, output: &Path) -> PathBuf {
    let launcher = program.to_string_lossy();
    if launcher.contains("/snap/") || launcher.contains("flatpak") {
        if let Some(parent) = output.parent() {
            return parent.to_path_buf();
        }
    }
    std::env::temp_dir()
}

pub async fn soffice(
    program: &Path,
    request: &Request,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(), AppError> {
    let filter = soffice_filter(request.to).ok_or_else(|| AppError::UnsupportedConversion {
        from: request.from.display_name().into(),
        to: request.to.display_name().into(),
    })?;

    let work = tempfile::Builder::new()
        .prefix("zconvert-")
        .tempdir_in(work_root(program, &request.output))?;
    let profile = work.path().join("profile");
    let out_dir = work.path().join("out");
    std::fs::create_dir_all(&out_dir)?;

    let input = if request.from == Format::Markdown {
        let md = std::fs::read_to_string(&request.input)?;
        let html = html_document(
            &file_stem(&request.input),
            &markdown_body(&md, true),
            request.input.parent(),
        );
        let rendered = work
            .path()
            .join(format!("{}.html", file_stem(&request.input)));
        std::fs::write(&rendered, html)?;
        rendered
    } else {
        request.input.clone()
    };

    let args: Vec<OsString> = vec![
        "--headless".into(),
        "--norestore".into(),
        "--nologo".into(),
        "--nodefault".into(),
        "--nolockcheck".into(),
        format!("-env:UserInstallation={}", sidecar::file_url(&profile)).into(),
        "--convert-to".into(),
        filter.into(),
        "--outdir".into(),
        out_dir.as_os_str().to_owned(),
        input.as_os_str().to_owned(),
    ];
    let output = sidecar::run("LibreOffice", program, &args, cancel).await?;

    let produced = std::fs::read_dir(&out_dir)?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.is_file())
        .ok_or_else(|| {
            let mut log = output.stdout.clone();
            log.extend_from_slice(&output.stderr);
            AppError::ToolFailed {
                tool: "LibreOffice",
                detail: sidecar::summarize(&log)
                    .unwrap_or_else(|| "it did not write a file".into()),
            }
        })?;
    std::fs::copy(&produced, &request.output)?;
    drop(work);
    finish(request).await
}

async fn finish(request: &Request) -> Result<(), AppError> {
    let written = std::fs::metadata(&request.output)
        .map(|m| m.len())
        .unwrap_or(0);
    if written == 0 && request.to != Format::Txt {
        return Err(AppError::ConversionFailed(
            "The converter wrote an empty file.".into(),
        ));
    }
    if request.options.strip_metadata {
        let path = request.output.clone();
        let to = request.to;
        blocking(move || metadata::strip_document(&path, to)).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::converters::Options;

    fn request(from: Format, to: Format, strip: bool) -> Request {
        Request {
            input: PathBuf::from("/in/report.v2.docx"),
            output: PathBuf::from("/out/.tmp123"),
            from,
            to,
            options: Options {
                quality: 85,
                max_dimension: None,
                strip_metadata: strip,
            },
        }
    }

    fn strings(args: &[OsString]) -> Vec<String> {
        args.iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn pandoc_never_gets_pdf_or_plain_as_a_reader() {
        for to in Format::ALL {
            assert!(pandoc_args(&request(Format::Pdf, to, false), None).is_err());
            assert!(pandoc_args(&request(Format::Txt, to, false), None).is_err());
        }
        assert!(pandoc_args(&request(Format::Docx, Format::Pdf, false), None).is_err());
    }

    #[test]
    fn pandoc_runs_sandboxed_and_names_its_formats() {
        let args =
            strings(&pandoc_args(&request(Format::Docx, Format::Markdown, false), None).unwrap());
        assert_eq!(args[0], "--sandbox");
        assert!(args.windows(2).any(|w| w == ["-f", "docx"]));
        assert!(args.windows(2).any(|w| w == ["-t", "gfm"]));
        assert!(args.contains(&"--wrap=none".to_string()));
        assert_eq!(args.last().unwrap(), "/in/report.v2.docx");
    }

    #[test]
    fn html_output_is_standalone_with_a_title() {
        let args =
            strings(&pandoc_args(&request(Format::Docx, Format::Html, false), None).unwrap());
        assert!(args.contains(&"--standalone".to_string()));
        assert!(args.contains(&"--embed-resources".to_string()));
        assert!(args.contains(&"pagetitle=report.v2".to_string()));
    }

    #[test]
    fn strip_adds_the_metadata_filter() {
        let filter = PathBuf::from("/tmp/strip-meta.lua");
        let args = strings(
            &pandoc_args(&request(Format::Docx, Format::Odt, true), Some(&filter)).unwrap(),
        );
        assert!(args
            .windows(2)
            .any(|w| w == ["--lua-filter", "/tmp/strip-meta.lua"]));
    }

    #[test]
    fn plain_text_becomes_escaped_paragraphs() {
        let html = text_body("a < b\r\nline two\n\n\nnext & last\n");
        assert_eq!(
            html,
            "<p>a &lt; b<br>\nline two</p>\n<p>next &amp; last</p>\n"
        );
    }

    #[test]
    fn markdown_for_libreoffice_drops_remote_images_only() {
        let md = "![a](https://example.com/x.png) ![b](local.png)";
        let html = markdown_body(md, true);
        assert!(!html.contains("example.com"));
        assert!(html.contains("local.png"));
        assert!(markdown_body(md, false).contains("example.com"));
    }

    #[test]
    fn markdown_tables_render() {
        let html = markdown_body("| a | b |\n|---|---|\n| 1 | 2 |\n", false);
        assert!(html.contains("<table>"));
    }

    #[test]
    fn soffice_has_a_filter_for_each_target_it_is_routed_to() {
        for from in Format::ALL {
            for to in Format::ALL {
                if crate::converters::engine(from, to) == Some(crate::converters::Engine::Soffice) {
                    assert!(soffice_filter(to).is_some(), "{from:?} to {to:?}");
                }
            }
        }
    }
}
