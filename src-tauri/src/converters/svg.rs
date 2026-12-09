use crate::error::AppError;
use image::{DynamicImage, RgbaImage};
use std::path::Path;
use std::sync::{Arc, OnceLock};

const LARGEST_SIDE: f32 = 8192.0;

fn fonts() -> Arc<usvg::fontdb::Database> {
    static FONTS: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_system_fonts();
            Arc::new(db)
        })
        .clone()
}

pub fn render(path: &Path, longest_side: Option<u32>) -> Result<DynamicImage, AppError> {
    let data = std::fs::read(path)?;
    let options = usvg::Options {
        resources_dir: path.parent().map(Path::to_path_buf),
        fontdb: fonts(),
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_data(&data, &options)
        .map_err(|e| AppError::ConversionFailed(format!("Could not read this SVG: {e}")))?;

    let size = tree.size();
    let longest = size.width().max(size.height()).max(1.0);
    let target = longest_side
        .map(|s| s as f32)
        .unwrap_or(longest)
        .min(LARGEST_SIDE);
    let scale = target / longest;
    let w = (size.width() * scale).ceil().max(1.0) as u32;
    let h = (size.height() * scale).ceil().max(1.0) as u32;

    let mut pixmap = tiny_skia::Pixmap::new(w, h)
        .ok_or_else(|| AppError::ConversionFailed("This SVG has no drawable size.".into()))?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    let mut straight = Vec::with_capacity((w * h * 4) as usize);
    for pixel in pixmap.pixels() {
        let c = pixel.demultiply();
        straight.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    RgbaImage::from_raw(w, h, straight)
        .map(DynamicImage::ImageRgba8)
        .ok_or_else(|| AppError::ConversionFailed("Could not render this SVG.".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_transparent_edges_keep_their_colour() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.svg");
        std::fs::write(
            &p,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><rect width="4" height="4" fill="#ff0000" fill-opacity="0.5"/></svg>"##,
        )
        .unwrap();
        let img = render(&p, None).unwrap().to_rgba8();
        let px = img.get_pixel(1, 1).0;
        assert!(px[0] > 240, "red channel was premultiplied: {px:?}");
        assert!((120..=135).contains(&px[3]), "alpha {px:?}");
    }

    #[test]
    fn huge_svgs_are_capped() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("big.svg");
        std::fs::write(
            &p,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="40000" height="200"/>"#,
        )
        .unwrap();
        let img = render(&p, None).unwrap();
        assert_eq!(img.width(), 8192);
        assert_eq!(img.height(), 41);
    }
}
