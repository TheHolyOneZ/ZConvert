use crate::converters::image::Decoded;
use crate::error::AppError;
use image::metadata::Orientation;
use image::{DynamicImage, ImageBuffer, Rgb};
use rawler::decoders::RawDecodeParams;
use rawler::imgop::develop::{ProcessingStep, RawDevelop};
use rawler::RawFile;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

fn open(path: &Path) -> Result<(RawFile, Box<dyn rawler::decoders::Decoder>), AppError> {
    let file = std::fs::File::open(path)?;
    let mut rawfile = RawFile::new(path, file);
    let decoder = rawler::get_decoder(&mut rawfile).map_err(|e| {
        AppError::ConversionFailed(format!("This camera RAW file is not supported: {e}"))
    })?;
    Ok((rawfile, decoder))
}

fn orientation(decoder: &dyn rawler::decoders::Decoder, rawfile: &mut RawFile) -> Orientation {
    decoder
        .raw_metadata(rawfile, RawDecodeParams::default())
        .ok()
        .and_then(|m| m.exif.orientation)
        .and_then(|o| Orientation::from_exif(o.min(255) as u8))
        .unwrap_or(Orientation::NoTransforms)
}

fn develop(raw: &rawler::RawImage) -> Option<DynamicImage> {
    let attempts = [
        RawDevelop::default(),
        RawDevelop {
            steps: vec![
                ProcessingStep::Rescale,
                ProcessingStep::Demosaic,
                ProcessingStep::CropActiveArea,
                ProcessingStep::WhiteBalance,
                ProcessingStep::CropDefault,
                ProcessingStep::SRgb,
            ],
        },
    ];
    for develop in attempts {
        let result = catch_unwind(AssertUnwindSafe(|| {
            develop
                .develop_intermediate(raw)
                .ok()
                .and_then(|i| i.to_dynamic_image())
        }));
        if let Ok(Some(developed)) = result {
            let rgb = developed.to_rgb16();
            let (w, h) = (rgb.width(), rgb.height());
            if let Some(buffer) = ImageBuffer::<Rgb<u16>, Vec<u16>>::from_raw(w, h, rgb.into_raw())
            {
                return Some(DynamicImage::ImageRgb16(buffer));
            }
        }
    }
    None
}

fn embedded(
    decoder: &dyn rawler::decoders::Decoder,
    rawfile: &mut RawFile,
    smallest: bool,
) -> Option<DynamicImage> {
    let found = if smallest {
        decoder
            .thumbnail_image(rawfile)
            .ok()
            .flatten()
            .or_else(|| decoder.preview_image(rawfile).ok().flatten())
            .or_else(|| decoder.full_image(rawfile).ok().flatten())
    } else {
        decoder
            .full_image(rawfile)
            .ok()
            .flatten()
            .or_else(|| decoder.preview_image(rawfile).ok().flatten())
    }?;
    let rgb = found.to_rgb8();
    let (w, h) = (rgb.width(), rgb.height());
    image::RgbImage::from_raw(w, h, rgb.into_raw()).map(DynamicImage::ImageRgb8)
}

pub fn decode(path: &Path) -> Result<Decoded, AppError> {
    let (mut rawfile, decoder) = open(path)?;
    let turn = orientation(decoder.as_ref(), &mut rawfile);

    let developed = catch_unwind(AssertUnwindSafe(|| {
        decoder
            .raw_image(&mut rawfile, RawDecodeParams::default(), false)
            .ok()
    }))
    .ok()
    .flatten()
    .and_then(|raw| develop(&raw));

    let mut image = match developed {
        Some(image) => image,
        None => embedded(decoder.as_ref(), &mut rawfile, false).ok_or_else(|| {
            AppError::ConversionFailed(
                "Could not develop this RAW file, and it has no embedded preview to fall back on."
                    .into(),
            )
        })?,
    };
    image.apply_orientation(turn);
    Ok(Decoded { image, exif: None })
}

pub fn preview(path: &Path) -> Result<DynamicImage, AppError> {
    let (mut rawfile, decoder) = open(path)?;
    let turn = orientation(decoder.as_ref(), &mut rawfile);
    let mut image = embedded(decoder.as_ref(), &mut rawfile, true)
        .ok_or_else(|| AppError::ConversionFailed("No preview in this RAW file.".into()))?;
    image.apply_orientation(turn);
    Ok(image)
}
