use crate::converters::{raw, svg, Request};
use crate::detect::Format;
use crate::error::AppError;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageReader, RgbImage, RgbaImage};
use std::io::{BufWriter, Cursor};
use std::path::Path;

pub struct Decoded {
    pub image: DynamicImage,
    pub exif: Option<Vec<u8>>,
}

pub fn convert(request: &Request) -> Result<(), AppError> {
    let decoded = decode(&request.input, request.from)?;
    let image = fit_within(decoded.image, request.options.max_dimension);
    let exif = if request.options.strip_metadata {
        None
    } else {
        decoded.exif
    };
    let file = std::fs::File::create(&request.output)?;
    encode(
        &image,
        request.to,
        request.options.quality,
        exif,
        BufWriter::new(file),
    )
}

pub fn decode(path: &Path, format: Format) -> Result<Decoded, AppError> {
    match format {
        Format::Heic | Format::Avif => decode_heif(path),
        Format::Raw => raw::decode(path),
        Format::Svg => Ok(Decoded {
            image: svg::render(path, None)?,
            exif: None,
        }),
        _ => decode_with_image_crate(path),
    }
}

fn decode_with_image_crate(path: &Path) -> Result<Decoded, AppError> {
    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    let mut exif = decoder
        .exif_metadata()
        .ok()
        .flatten()
        .filter(|e| !e.is_empty());
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    if let Some(chunk) = exif.as_mut() {
        let _ = Orientation::remove_from_exif_chunk(chunk);
    }
    Ok(Decoded { image, exif })
}

fn heif_error(e: libheif_rs::HeifError) -> AppError {
    let message = e.message.trim().to_string();
    if message.to_lowercase().contains("no decoding plugin")
        || message.to_lowercase().contains("unsupported codec")
    {
        AppError::ConversionFailed(
            "This computer has no decoder for this image. Install the libheif HEVC or AV1 plugin, then try again.".into(),
        )
    } else {
        AppError::ConversionFailed(format!("Could not read this HEIC or AVIF image: {message}"))
    }
}

pub fn decode_heif(path: &Path) -> Result<Decoded, AppError> {
    use libheif_rs::{ColorSpace, HeifContext, LibHeif, RgbChroma};

    let bytes = std::fs::read(path)?;
    let lib = LibHeif::new();
    let ctx = HeifContext::read_from_bytes(&bytes).map_err(heif_error)?;
    let handle = ctx.primary_image_handle().map_err(heif_error)?;
    let alpha = handle.has_alpha_channel();
    let chroma = if alpha {
        RgbChroma::Rgba
    } else {
        RgbChroma::Rgb
    };
    let decoded = lib
        .decode(&handle, ColorSpace::Rgb(chroma), None)
        .map_err(heif_error)?;
    let planes = decoded.planes();
    let plane = planes.interleaved.ok_or_else(|| {
        AppError::ConversionFailed("Could not read the pixels of this image.".into())
    })?;

    let channels = if alpha { 4 } else { 3 };
    let pixels = packed_rows(
        plane.data,
        plane.width,
        plane.height,
        plane.stride,
        channels,
    )?;
    let image = if alpha {
        RgbaImage::from_raw(plane.width, plane.height, pixels).map(DynamicImage::ImageRgba8)
    } else {
        RgbImage::from_raw(plane.width, plane.height, pixels).map(DynamicImage::ImageRgb8)
    }
    .ok_or_else(|| AppError::ConversionFailed("Could not read the pixels of this image.".into()))?;

    let mut exif = heif_exif(&handle);
    if let Some(chunk) = exif.as_mut() {
        let _ = Orientation::remove_from_exif_chunk(chunk);
    }
    Ok(Decoded { image, exif })
}

pub fn packed_rows(
    data: &[u8],
    width: u32,
    height: u32,
    stride: usize,
    channels: usize,
) -> Result<Vec<u8>, AppError> {
    let row = width as usize * channels;
    let height = height as usize;
    if stride < row || data.len() < stride * height.saturating_sub(1) + row {
        return Err(AppError::ConversionFailed(
            "The image data is shorter than its size says.".into(),
        ));
    }
    let mut pixels = Vec::with_capacity(row * height);
    for y in 0..height {
        let start = y * stride;
        pixels.extend_from_slice(&data[start..start + row]);
    }
    Ok(pixels)
}

fn heif_exif(handle: &libheif_rs::ImageHandle) -> Option<Vec<u8>> {
    let mut ids = [0; 8];
    let count = handle.metadata_block_ids(&mut ids, b"Exif");
    let data = handle.metadata(*ids[..count].first()?).ok()?;
    if data.len() < 4 {
        return None;
    }
    let offset = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
    let tiff = data.get(4 + offset..)?;
    (tiff.len() > 8).then(|| tiff.to_vec())
}

pub fn fit_within(image: DynamicImage, max_dimension: Option<u32>) -> DynamicImage {
    let Some(max) = max_dimension.filter(|m| *m > 0) else {
        return image;
    };
    if image.width() <= max && image.height() <= max {
        return image;
    }
    image.resize(max, max, image::imageops::FilterType::Lanczos3)
}

pub fn flatten_on_white(image: &DynamicImage) -> RgbImage {
    if !image.color().has_alpha() {
        return image.to_rgb8();
    }
    let rgba = image.to_rgba8();
    let mut out = RgbImage::new(rgba.width(), rgba.height());
    for (src, dst) in rgba.pixels().zip(out.pixels_mut()) {
        let a = src[3] as u32;
        for c in 0..3 {
            dst[c] = ((src[c] as u32 * a + 255 * (255 - a) + 127) / 255) as u8;
        }
    }
    out
}

fn to_eight_bit(image: &DynamicImage) -> DynamicImage {
    match image {
        DynamicImage::ImageLuma8(_)
        | DynamicImage::ImageLumaA8(_)
        | DynamicImage::ImageRgb8(_)
        | DynamicImage::ImageRgba8(_) => image.clone(),
        other if other.color().has_alpha() => DynamicImage::ImageRgba8(other.to_rgba8()),
        other => DynamicImage::ImageRgb8(other.to_rgb8()),
    }
}

pub fn encode<W: std::io::Write + std::io::Seek>(
    image: &DynamicImage,
    format: Format,
    quality: u8,
    exif: Option<Vec<u8>>,
    mut out: W,
) -> Result<(), AppError> {
    let quality = quality.clamp(1, 100);
    match format {
        Format::Jpeg => {
            let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
            if let Some(exif) = exif {
                let _ = encoder.set_exif_metadata(exif);
            }
            DynamicImage::ImageRgb8(flatten_on_white(image)).write_with_encoder(encoder)?;
        }
        Format::Png => {
            let mut encoder = image::codecs::png::PngEncoder::new(&mut out);
            if let Some(exif) = exif {
                let _ = encoder.set_exif_metadata(exif);
            }
            image.write_with_encoder(encoder)?;
        }
        Format::WebP => {
            let mut encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut out);
            if let Some(exif) = exif {
                let _ = encoder.set_exif_metadata(exif);
            }
            to_eight_bit(image).write_with_encoder(encoder)?;
        }
        Format::Tiff => {
            image.write_with_encoder(image::codecs::tiff::TiffEncoder::new(&mut out))?;
        }
        Format::Bmp => {
            let encoder = image::codecs::bmp::BmpEncoder::new(&mut out);
            DynamicImage::ImageRgb8(flatten_on_white(image)).write_with_encoder(encoder)?;
        }
        Format::Avif => encode_avif(image, quality, &mut out)?,
        other => {
            return Err(AppError::UnsupportedConversion {
                from: "an image".into(),
                to: other.display_name().into(),
            })
        }
    }
    out.flush()?;
    Ok(())
}

fn encode_avif<W: std::io::Write>(
    image: &DynamicImage,
    quality: u8,
    out: &mut W,
) -> Result<(), AppError> {
    use ravif::{Encoder, Img};
    use rgb::AsPixels;

    let encoder = Encoder::new()
        .with_quality(quality as f32)
        .with_alpha_quality(quality as f32)
        .with_speed(6);
    let (w, h) = (image.width() as usize, image.height() as usize);
    let encoded = if image.color().has_alpha() {
        let rgba = image.to_rgba8();
        encoder.encode_rgba(Img::new(rgba.as_raw().as_pixels(), w, h))
    } else {
        let rgb = image.to_rgb8();
        encoder.encode_rgb(Img::new(rgb.as_raw().as_pixels(), w, h))
    }
    .map_err(|e| AppError::ConversionFailed(format!("Could not encode AVIF: {e}")))?;
    out.write_all(&encoded.avif_file)?;
    Ok(())
}

pub fn thumbnail(path: &Path, format: Format, size: u32) -> Result<Vec<u8>, AppError> {
    let image = match format {
        Format::Raw => raw::preview(path)?,
        Format::Svg => svg::render(path, Some(size * 2))?,
        Format::Heic | Format::Avif => decode_heif(path)?.image,
        _ => decode_with_image_crate(path)?.image,
    };
    let small = image.thumbnail(size, size);
    let mut bytes = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(Cursor::new(&mut bytes));
    to_eight_bit(&small).write_with_encoder(encoder)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_copied_by_stride_not_packed_width() {
        let width = 3u32;
        let height = 2u32;
        let stride = 16usize;
        let mut data = vec![0xEEu8; stride * height as usize];
        for y in 0..height as usize {
            for i in 0..9 {
                data[y * stride + i] = (y * 10 + i) as u8;
            }
        }
        let packed = packed_rows(&data, width, height, stride, 3).unwrap();
        assert_eq!(packed.len(), 18);
        assert_eq!(&packed[..9], &[0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(&packed[9..], &[10, 11, 12, 13, 14, 15, 16, 17, 18]);
        assert!(!packed.contains(&0xEE));
    }

    #[test]
    fn short_plane_data_is_an_error_not_a_panic() {
        assert!(packed_rows(&[0; 10], 4, 4, 12, 3).is_err());
    }

    #[test]
    fn transparent_pixels_become_white_not_black() {
        let mut rgba = RgbaImage::new(2, 1);
        rgba.put_pixel(0, 0, image::Rgba([0, 0, 0, 0]));
        rgba.put_pixel(1, 0, image::Rgba([255, 0, 0, 255]));
        let flat = flatten_on_white(&DynamicImage::ImageRgba8(rgba));
        assert_eq!(flat.get_pixel(0, 0).0, [255, 255, 255]);
        assert_eq!(flat.get_pixel(1, 0).0, [255, 0, 0]);
    }

    #[test]
    fn sixteen_bit_images_encode_to_every_target() {
        let img = DynamicImage::ImageRgba16(image::ImageBuffer::from_pixel(
            5,
            3,
            image::Rgba([60000u16, 1000, 30000, 40000]),
        ));
        for format in [
            Format::Jpeg,
            Format::Png,
            Format::WebP,
            Format::Tiff,
            Format::Bmp,
            Format::Avif,
        ] {
            let mut out = Cursor::new(Vec::new());
            encode(&img, format, 80, None, &mut out).unwrap_or_else(|e| panic!("{format:?}: {e}"));
            assert!(!out.get_ref().is_empty(), "{format:?}");
        }
    }
}
