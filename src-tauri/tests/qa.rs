use image::{
    DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, RgbImage, RgbaImage,
};
use std::io::Write;
use std::path::{Path, PathBuf};
use tempfile::tempdir;
use tokio::sync::watch;
use zconvert_lib::converters::{self, Engine, Options, Request};
use zconvert_lib::detect::Format;
use zconvert_lib::sidecar::Tools;

fn request(input: &Path, output: &Path, from: Format, to: Format, strip: bool) -> Request {
    Request {
        input: input.to_path_buf(),
        output: output.to_path_buf(),
        from,
        to,
        options: Options {
            quality: 85,
            max_dimension: None,
            strip_metadata: strip,
        },
    }
}

async fn convert(
    input: &Path,
    output: &Path,
    from: Format,
    to: Format,
    strip: bool,
) -> Result<(), String> {
    let (_tx, mut cancel) = watch::channel(false);
    let tools = Tools::locate();
    converters::convert(request(input, output, from, to, strip), &tools, &mut cancel)
        .await
        .map_err(|e| e.to_string())
}

fn exif_block(orientation: u16) -> Vec<u8> {
    let artist = b"Jane Roe\0";
    let mut v = b"II*\0".to_vec();
    v.extend(8u32.to_le_bytes());
    v.extend(2u16.to_le_bytes());
    v.extend(0x0112u16.to_le_bytes());
    v.extend(3u16.to_le_bytes());
    v.extend(1u32.to_le_bytes());
    v.extend(orientation.to_le_bytes());
    v.extend([0, 0]);
    v.extend(0x013Bu16.to_le_bytes());
    v.extend(2u16.to_le_bytes());
    v.extend((artist.len() as u32).to_le_bytes());
    v.extend(38u32.to_le_bytes());
    v.extend(0u32.to_le_bytes());
    v.extend(artist);
    v
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn gradient(w: u32, h: u32) -> RgbImage {
    RgbImage::from_fn(w, h, |x, y| {
        image::Rgb([(x * 40 % 256) as u8, (y * 40 % 256) as u8, 128])
    })
}

fn write_image(dir: &Path, name: &str, format: ImageFormat) -> PathBuf {
    let path = dir.join(name);
    DynamicImage::ImageRgb8(gradient(9, 5))
        .save_with_format(&path, format)
        .unwrap();
    path
}

fn write_portrait_jpeg(dir: &Path) -> PathBuf {
    let path = dir.join("portrait.jpg");
    let file = std::fs::File::create(&path).unwrap();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(file, 90);
    encoder.set_exif_metadata(exif_block(6)).unwrap();
    DynamicImage::ImageRgb8(gradient(40, 20))
        .write_with_encoder(encoder)
        .unwrap();
    path
}

fn write_transparent_png(dir: &Path) -> PathBuf {
    let path = dir.join("logo.png");
    let mut img = RgbaImage::new(8, 8);
    img.put_pixel(4, 4, image::Rgba([200, 30, 30, 255]));
    DynamicImage::ImageRgba8(img)
        .save_with_format(&path, ImageFormat::Png)
        .unwrap();
    path
}

fn write_avif(dir: &Path, w: usize, h: usize) -> PathBuf {
    use rgb::AsPixels;
    let path = dir.join("odd.avif");
    let pixels = gradient(w as u32, h as u32).into_raw();
    let encoded = ravif::Encoder::new()
        .with_quality(90.0)
        .with_speed(10)
        .encode_rgb(ravif::Img::new(pixels.as_pixels(), w, h))
        .unwrap();
    std::fs::write(&path, encoded.avif_file).unwrap();
    path
}

fn write_svg(dir: &Path) -> PathBuf {
    let path = dir.join("shape.svg");
    std::fs::write(
        &path,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="32"><circle cx="16" cy="16" r="8" fill="red"/></svg>"#,
    )
    .unwrap();
    path
}

fn write_pdf(dir: &Path) -> PathBuf {
    use lopdf::content::{Content, Operation};
    use lopdf::{dictionary, Document, Object, Stream};
    let path = dir.join("letter.pdf");
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(
        dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" },
    );
    let resources_id = doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font_id } });
    let content = Content {
        operations: vec![
            Operation::new("BT", vec![]),
            Operation::new("Tf", vec!["F1".into(), 24.into()]),
            Operation::new("Td", vec![100.into(), 600.into()]),
            Operation::new("Tj", vec![Object::string_literal("Hello from a PDF")]),
            Operation::new("ET", vec![]),
        ],
    };
    let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
    let page_id = doc.add_object(
        dictionary! { "Type" => "Page", "Parent" => pages_id, "Contents" => content_id },
    );
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
            "Resources" => resources_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);
    doc.save(&path).unwrap();
    path
}

fn write_xlsx(dir: &Path) -> PathBuf {
    let path = dir.join("people.xlsx");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let opts = zip::write::SimpleFileOptions::default();
    let parts = [
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#,
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#,
        ),
        (
            "xl/workbook.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="People" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
        (
            "xl/worksheets/sheet1.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>name</t></is></c><c r="B1" t="inlineStr"><is><t>age</t></is></c></row><row r="2"><c r="A2" t="inlineStr"><is><t>Alice</t></is></c><c r="B2"><v>30</v></c></row></sheetData></worksheet>"#,
        ),
    ];
    for (name, body) in parts {
        zip.start_file(name, opts).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    path
}

fn fixture(dir: &Path, format: Format) -> Option<PathBuf> {
    let text = |name: &str, body: &str| {
        let p = dir.join(name);
        std::fs::write(&p, body).unwrap();
        p
    };
    Some(match format {
        Format::Jpeg => write_image(dir, "a.jpg", ImageFormat::Jpeg),
        Format::Png => write_image(dir, "a.png", ImageFormat::Png),
        Format::WebP => write_image(dir, "a.webp", ImageFormat::WebP),
        Format::Tiff => write_image(dir, "a.tiff", ImageFormat::Tiff),
        Format::Bmp => write_image(dir, "a.bmp", ImageFormat::Bmp),
        Format::Avif => write_avif(dir, 33, 7),
        Format::Svg => write_svg(dir),
        Format::Csv => text("a.csv", "name,age\nAlice,30\n"),
        Format::Json => text("a.json", r#"[{"name":"Alice","age":30}]"#),
        Format::Markdown => text("a.md", "# Title\n\nSome *text*.\n\n- one\n- two\n"),
        Format::Txt => text("a.txt", "First line\nsecond line\n\nNew paragraph\n"),
        Format::Html => text("a.html", "<!DOCTYPE html><html><head><title>t</title></head><body><h1>Title</h1><p>Some text</p></body></html>"),
        Format::Pdf => write_pdf(dir),
        Format::Xlsx => write_xlsx(dir),
        _ => return None,
    })
}

mod detection {
    use super::*;
    use zconvert_lib::detect::detect;

    #[test]
    fn every_extension_maps_to_its_format() {
        let dir = tempdir().unwrap();
        let cases = [
            ("a.jpg", Format::Jpeg),
            ("a.jpeg", Format::Jpeg),
            ("a.png", Format::Png),
            ("a.webp", Format::WebP),
            ("a.heic", Format::Heic),
            ("a.avif", Format::Avif),
            ("a.tif", Format::Tiff),
            ("a.bmp", Format::Bmp),
            ("a.svg", Format::Svg),
            ("a.nef", Format::Raw),
            ("a.cr2", Format::Raw),
            ("a.dng", Format::Raw),
            ("a.arw", Format::Raw),
            ("a.pdf", Format::Pdf),
            ("a.docx", Format::Docx),
            ("a.doc", Format::Doc),
            ("a.xlsx", Format::Xlsx),
            ("a.xls", Format::Xls),
            ("a.pptx", Format::Pptx),
            ("a.odt", Format::Odt),
            ("a.md", Format::Markdown),
            ("a.epub", Format::Epub),
            ("a.html", Format::Html),
            ("a.txt", Format::Txt),
            ("a.csv", Format::Csv),
            ("a.json", Format::Json),
        ];
        for (name, expected) in cases {
            let p = dir.path().join(name);
            std::fs::write(&p, b"plain bytes").unwrap();
            assert_eq!(detect(&p).unwrap(), expected, "{name}");
        }
    }

    #[test]
    fn jpeg_magic_bytes_without_an_extension() {
        let dir = tempdir().unwrap();
        let p = dir.path().join("noext");
        let mut data = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
        data.extend_from_slice(b"JFIF\x00");
        data.resize(512, 0);
        std::fs::write(&p, &data).unwrap();
        assert_eq!(detect(&p).unwrap(), Format::Jpeg);
    }
}

mod native_routes {
    use super::*;

    #[tokio::test]
    async fn every_native_conversion_the_ui_offers_works() {
        let dir = tempdir().unwrap();
        let mut ran = 0;
        let decoders = converters::decoders();
        for from in Format::ALL {
            if from == Format::Avif && !decoders.avif {
                continue;
            }
            for to in Format::ALL {
                if converters::engine(from, to) != Some(Engine::Native) {
                    continue;
                }
                let Some(input) = fixture(dir.path(), from) else {
                    continue;
                };
                let output = dir
                    .path()
                    .join(format!("out-{from:?}-{to:?}.{}", to.extension()));
                convert(&input, &output, from, to, true)
                    .await
                    .unwrap_or_else(|e| panic!("{from:?} to {to:?}: {e}"));
                let size = std::fs::metadata(&output).unwrap().len();
                assert!(size > 0, "{from:?} to {to:?} wrote nothing");
                ran += 1;
            }
        }
        assert!(ran >= 40, "only {ran} native routes ran");
    }

    #[tokio::test]
    async fn a_portrait_photo_stays_upright() {
        let dir = tempdir().unwrap();
        let input = write_portrait_jpeg(dir.path());
        let output = dir.path().join("upright.png");
        convert(&input, &output, Format::Jpeg, Format::Png, true)
            .await
            .unwrap();
        let img = image::open(&output).unwrap();
        assert_eq!((img.width(), img.height()), (20, 40));
    }

    #[tokio::test]
    async fn strip_on_removes_exif_and_strip_off_keeps_it_with_orientation_reset() {
        let dir = tempdir().unwrap();
        let input = write_portrait_jpeg(dir.path());

        let stripped = dir.path().join("stripped.webp");
        convert(&input, &stripped, Format::Jpeg, Format::WebP, true)
            .await
            .unwrap();
        assert!(!contains(&std::fs::read(&stripped).unwrap(), b"Jane Roe"));

        for to in [Format::Png, Format::WebP] {
            let kept = dir.path().join(format!("kept.{}", to.extension()));
            convert(&input, &kept, Format::Jpeg, to, false)
                .await
                .unwrap();
            assert!(
                contains(&std::fs::read(&kept).unwrap(), b"Jane Roe"),
                "{to:?}"
            );
            let mut decoder = ImageReader::open(&kept)
                .unwrap()
                .with_guessed_format()
                .unwrap()
                .into_decoder()
                .unwrap();
            assert_eq!(
                decoder.orientation().unwrap(),
                image::metadata::Orientation::NoTransforms,
                "{to:?}"
            );
            assert_eq!(decoder.dimensions(), (20, 40), "{to:?}");
        }
    }

    #[tokio::test]
    async fn transparent_png_and_svg_become_jpeg_on_white() {
        let dir = tempdir().unwrap();
        let png = write_transparent_png(dir.path());
        let out = dir.path().join("logo.jpg");
        convert(&png, &out, Format::Png, Format::Jpeg, true)
            .await
            .unwrap();
        let px = image::open(&out).unwrap().to_rgb8().get_pixel(0, 0).0;
        assert!(px.iter().all(|c| *c > 245), "corner is {px:?}");

        let svg = write_svg(dir.path());
        let out = dir.path().join("shape.jpg");
        convert(&svg, &out, Format::Svg, Format::Jpeg, true)
            .await
            .unwrap();
        let img = image::open(&out).unwrap().to_rgb8();
        assert!(img.get_pixel(60, 2).0.iter().all(|c| *c > 245));
        assert!(img.get_pixel(16, 16).0[0] > 200 && img.get_pixel(16, 16).0[1] < 60);
    }

    #[tokio::test]
    async fn avif_with_an_odd_width_decodes() {
        if !converters::decoders().avif {
            eprintln!("skipped: libheif has no AV1 decoder here");
            return;
        }
        let dir = tempdir().unwrap();
        let input = write_avif(dir.path(), 33, 7);
        let output = dir.path().join("odd.png");
        convert(&input, &output, Format::Avif, Format::Png, true)
            .await
            .unwrap();
        let img = image::open(&output).unwrap().to_rgb8();
        assert_eq!((img.width(), img.height()), (33, 7));
        let source = gradient(33, 7);
        let error: u64 = img
            .pixels()
            .zip(source.pixels())
            .map(|(a, b)| {
                (0..3)
                    .map(|c| (a[c] as i64 - b[c] as i64).unsigned_abs())
                    .sum::<u64>()
            })
            .sum::<u64>()
            / (33 * 7 * 3);
        assert!(error < 12, "rows are sheared, mean error {error}");
    }

    #[tokio::test]
    async fn max_dimension_shrinks_large_images() {
        let dir = tempdir().unwrap();
        let input = write_image(dir.path(), "big.png", ImageFormat::Png);
        let output = dir.path().join("small.jpg");
        let (_tx, mut cancel) = watch::channel(false);
        let mut req = request(&input, &output, Format::Png, Format::Jpeg, true);
        req.options.max_dimension = Some(3);
        converters::convert(req, &Tools::default(), &mut cancel)
            .await
            .unwrap();
        let img = image::open(&output).unwrap();
        assert!(img.width() <= 3 && img.height() <= 3);
    }

    #[tokio::test]
    async fn pdf_text_is_extracted() {
        let dir = tempdir().unwrap();
        let input = write_pdf(dir.path());
        let output = dir.path().join("letter.txt");
        convert(&input, &output, Format::Pdf, Format::Txt, true)
            .await
            .unwrap();
        assert!(std::fs::read_to_string(&output)
            .unwrap()
            .contains("Hello from a PDF"));
    }

    #[tokio::test]
    async fn spreadsheets_become_csv_and_typed_json() {
        let dir = tempdir().unwrap();
        let input = write_xlsx(dir.path());
        let csv = dir.path().join("people.csv");
        convert(&input, &csv, Format::Xlsx, Format::Csv, true)
            .await
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(&csv).unwrap(),
            "name,age\nAlice,30\n"
        );
        let json = dir.path().join("people.json");
        convert(&input, &json, Format::Xlsx, Format::Json, true)
            .await
            .unwrap();
        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&json).unwrap()).unwrap();
        assert_eq!(value[0]["name"], "Alice");
        assert!(value[0]["age"].is_number());
    }

    #[tokio::test]
    async fn json_to_csv_uses_every_key_it_sees() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("rows.json");
        std::fs::write(&input, r#"[{"a":1},{"a":2,"b":"x"}]"#).unwrap();
        let output = dir.path().join("rows.csv");
        convert(&input, &output, Format::Json, Format::Csv, true)
            .await
            .unwrap();
        assert_eq!(std::fs::read_to_string(&output).unwrap(), "a,b\n1,\n2,x\n");
    }

    #[tokio::test]
    async fn csv_json_roundtrip_keeps_rows() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("t.csv");
        std::fs::write(&input, "name,age,city\nAlice,30,NYC\nBob,25,LA\n").unwrap();
        let json = dir.path().join("t.json");
        convert(&input, &json, Format::Csv, Format::Json, true)
            .await
            .unwrap();
        let back = dir.path().join("t2.csv");
        convert(&json, &back, Format::Json, Format::Csv, true)
            .await
            .unwrap();
        let text = std::fs::read_to_string(&back).unwrap();
        assert_eq!(text.lines().count(), 3);
        assert!(text.contains("Alice") && text.contains("LA"));
    }

    #[tokio::test]
    async fn a_missing_tool_gives_a_sentence_not_a_crash() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("a.md");
        std::fs::write(&input, "# hi").unwrap();
        let (_tx, mut cancel) = watch::channel(false);
        let err = converters::convert(
            request(
                &input,
                &dir.path().join("a.pdf"),
                Format::Markdown,
                Format::Pdf,
                true,
            ),
            &Tools::default(),
            &mut cancel,
        )
        .await
        .unwrap_err()
        .to_string();
        assert!(err.contains("LibreOffice is not installed"), "{err}");
    }
}

mod pandoc_routes {
    use super::*;

    fn pandoc() -> bool {
        let found = Tools::locate().pandoc.is_some();
        if !found {
            eprintln!("skipped: no pandoc (run pnpm fetch-sidecars)");
        }
        found
    }

    #[tokio::test]
    async fn every_pandoc_route_works() {
        if !pandoc() {
            return;
        }
        let dir = tempdir().unwrap();
        let md = dir.path().join("notes.md");
        std::fs::write(
            &md,
            "---\ntitle: Notes\nauthor: Jane Roe\n---\n\n# Heading\n\nSome **bold** text.\n",
        )
        .unwrap();
        let docx = dir.path().join("notes.docx");
        convert(&md, &docx, Format::Markdown, Format::Docx, false)
            .await
            .unwrap();
        let odt = dir.path().join("notes.odt");
        convert(&md, &odt, Format::Markdown, Format::Odt, false)
            .await
            .unwrap();
        let html = fixture(dir.path(), Format::Html).unwrap();

        let sources = [
            (Format::Docx, docx.clone()),
            (Format::Odt, odt.clone()),
            (Format::Html, html),
        ];
        for (from, input) in sources {
            for to in Format::ALL {
                if converters::engine(from, to) != Some(Engine::Pandoc) {
                    continue;
                }
                let out = dir
                    .path()
                    .join(format!("p-{from:?}-{to:?}.{}", to.extension()));
                convert(&input, &out, from, to, true)
                    .await
                    .unwrap_or_else(|e| panic!("{from:?} to {to:?}: {e}"));
                assert!(
                    std::fs::metadata(&out).unwrap().len() > 0,
                    "{from:?} to {to:?}"
                );
            }
        }
        let text = std::fs::read_to_string(dir.path().join("p-Docx-Txt.txt")).unwrap();
        assert!(
            text.contains("Some BOLD text") || text.contains("Some bold text"),
            "{text}"
        );
        let page = std::fs::read_to_string(dir.path().join("p-Docx-Html.html")).unwrap();
        assert!(page.contains("<title>notes</title>"), "{page}");
    }

    #[tokio::test]
    async fn stripping_removes_the_author_from_pandoc_output() {
        if !pandoc() {
            return;
        }
        let dir = tempdir().unwrap();
        let md = dir.path().join("memo.md");
        std::fs::write(
            &md,
            "---\ntitle: Memo\nauthor: Jane Roe\n---\n\nBody text.\n",
        )
        .unwrap();

        let kept = dir.path().join("kept.docx");
        convert(&md, &kept, Format::Markdown, Format::Docx, false)
            .await
            .unwrap();
        let stripped = dir.path().join("stripped.docx");
        convert(&md, &stripped, Format::Markdown, Format::Docx, true)
            .await
            .unwrap();

        let read_core = |p: &Path| {
            let mut a = zip::ZipArchive::new(std::fs::File::open(p).unwrap()).unwrap();
            let mut s = String::new();
            std::io::Read::read_to_string(&mut a.by_name("docProps/core.xml").unwrap(), &mut s)
                .unwrap();
            s
        };
        assert!(read_core(&kept).contains("Jane Roe"));
        assert!(!read_core(&stripped).contains("Jane Roe"));
        let mut all = String::new();
        let mut a = zip::ZipArchive::new(std::fs::File::open(&stripped).unwrap()).unwrap();
        std::io::Read::read_to_string(&mut a.by_name("word/document.xml").unwrap(), &mut all)
            .unwrap();
        assert!(!all.contains("Jane Roe"));
        assert!(all.contains("Body text"));
    }
}

#[cfg(unix)]
mod libreoffice_routes {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn fake_soffice(dir: &Path) -> PathBuf {
        let path = dir.join("soffice");
        let script = "#!/bin/sh\nout=\"\"\nlast=\"\"\nwhile [ $# -gt 0 ]; do\n  case \"$1\" in --outdir) out=\"$2\"; shift;; esac\n  last=\"$1\"\n  shift\ndone\nname=$(basename \"$last\")\nstem=\"${name%.*}\"\nprintf '%%PDF-1.4 from the fake' > \"$out/$stem.pdf\"\n";
        std::fs::write(&path, format!("{script}{}", " ".repeat(1100))).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[tokio::test]
    async fn libreoffice_never_writes_into_the_output_folder() {
        let tools_dir = tempdir().unwrap();
        let soffice = fake_soffice(tools_dir.path());
        let folder = tempdir().unwrap();
        let input = folder.path().join("report.docx");
        std::fs::write(&input, b"not really a docx").unwrap();
        let existing = folder.path().join("report.pdf");
        std::fs::write(&existing, b"the user's own report.pdf").unwrap();

        let tmp = tempfile::Builder::new()
            .prefix(".zconvert-")
            .tempfile_in(folder.path())
            .unwrap();
        let (_tx, mut cancel) = watch::channel(false);
        let tools = Tools {
            pandoc: None,
            soffice: Some(soffice),
        };
        converters::convert(
            request(&input, tmp.path(), Format::Docx, Format::Pdf, false),
            &tools,
            &mut cancel,
        )
        .await
        .unwrap();

        assert_eq!(
            std::fs::read(&existing).unwrap(),
            b"the user's own report.pdf"
        );
        assert_eq!(
            std::fs::read(tmp.path()).unwrap(),
            b"%PDF-1.4 from the fake"
        );
        let mut names: Vec<String> = std::fs::read_dir(folder.path())
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !n.starts_with(".zconvert-"))
            .collect();
        names.sort();
        assert_eq!(names, ["report.docx", "report.pdf"]);
    }

    #[tokio::test]
    async fn real_libreoffice_makes_pdfs() {
        let Some(soffice) = Tools::locate().soffice else {
            eprintln!("skipped: LibreOffice is not installed");
            return;
        };
        let dir = tempdir().unwrap();
        let tools = Tools {
            pandoc: Tools::locate().pandoc,
            soffice: Some(soffice),
        };
        let md = fixture(dir.path(), Format::Markdown).unwrap();
        let txt = fixture(dir.path(), Format::Txt).unwrap();
        let html = fixture(dir.path(), Format::Html).unwrap();
        let xlsx = write_xlsx(dir.path());
        let mut sources = vec![
            (Format::Markdown, md.clone()),
            (Format::Txt, txt),
            (Format::Html, html),
            (Format::Xlsx, xlsx),
        ];
        if tools.pandoc.is_some() {
            let docx = dir.path().join("from-md.docx");
            convert(&md, &docx, Format::Markdown, Format::Docx, false)
                .await
                .unwrap();
            sources.push((Format::Docx, docx));
        }
        for (from, input) in sources {
            for to in Format::ALL {
                if converters::engine(from, to) != Some(Engine::Soffice) {
                    continue;
                }
                let out = dir
                    .path()
                    .join(format!("lo-{from:?}-{to:?}.{}", to.extension()));
                let (_tx, mut cancel) = watch::channel(false);
                converters::convert(request(&input, &out, from, to, true), &tools, &mut cancel)
                    .await
                    .unwrap_or_else(|e| panic!("{from:?} to {to:?}: {e}"));
                let bytes = std::fs::read(&out).unwrap();
                if to == Format::Pdf {
                    assert!(bytes.starts_with(b"%PDF"), "{from:?} to PDF");
                    assert!(
                        !contains(&bytes, b"LibreOffice"),
                        "{from:?} to PDF still names its producer"
                    );
                } else {
                    assert!(bytes.starts_with(b"PK"), "{from:?} to {to:?}");
                }
            }
        }
    }
}

mod sample_files {
    use super::*;

    fn samples() -> Vec<PathBuf> {
        let Some(dir) = std::env::var_os("ZCONVERT_SAMPLES") else {
            eprintln!("skipped: set ZCONVERT_SAMPLES to a folder of HEIC, AVIF and RAW files");
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .collect();
        files.sort();
        files
    }

    #[tokio::test]
    async fn heic_avif_and_raw_samples_become_colour_jpegs() {
        let out_dir = std::env::var_os("ZCONVERT_SAMPLES_OUT").map(PathBuf::from);
        let scratch = tempdir().unwrap();
        for input in samples() {
            let from = zconvert_lib::detect::detect(&input).unwrap();
            if !matches!(from, Format::Heic | Format::Avif | Format::Raw) {
                continue;
            }
            let name = format!("{}.jpg", input.file_name().unwrap().to_string_lossy());
            let output = out_dir
                .clone()
                .unwrap_or_else(|| scratch.path().to_path_buf())
                .join(name);
            convert(&input, &output, from, Format::Jpeg, true)
                .await
                .unwrap_or_else(|e| panic!("{}: {e}", input.display()));
            let img = image::open(&output).unwrap().to_rgb8();
            assert!(
                img.width() > 200 && img.height() > 200,
                "{}",
                input.display()
            );
            let (mut chroma, mut luma, mut n) = (0u64, 0u64, 0u64);
            for px in img.pixels().step_by(97) {
                let [r, g, b] = px.0.map(u64::from);
                chroma += r.max(g).max(b) - r.min(g).min(b);
                luma += (r + g + b) / 3;
                n += 1;
            }
            let (chroma, luma) = (chroma / n, luma / n);
            assert!(
                chroma > 6,
                "{} looks grey (chroma {chroma})",
                input.display()
            );
            assert!(
                (25..=235).contains(&luma),
                "{} is too dark or bright (mean {luma})",
                input.display()
            );
            eprintln!(
                "{} -> {}x{}, mean {luma}, chroma {chroma}",
                input.display(),
                img.width(),
                img.height()
            );
        }
    }
}
