use anyhow::{Context, Result};
use rxing::{
    common::{GlobalHistogramBinarizer, HybridBinarizer},
    BarcodeFormat, BinaryBitmap, BufferedImageLuminanceSource, DecodeHintType, DecodeHintValue,
    MultiFormatReader, Reader,
};
use image::{imageops::FilterType, DynamicImage, GenericImageView};
use std::collections::{HashMap, HashSet};
use std::path::Path;

use zxingcpp::{Binarizer as ZXingBinarizer, BarcodeFormat as ZXingBarcodeFormat, BarcodeReader as ZXingBarcodeReader, ImageFormat as ZXingImageFormat, ImageView as ZXingImageView, TextMode as ZXingTextMode};

#[derive(Debug)]
pub struct ScanResult {
    pub format: String,
    pub text: String,
    pub metadata: HashMap<String, String>,
}

fn default_gs1_hints() -> HashMap<DecodeHintType, DecodeHintValue> {
    let mut hints = HashMap::new();

    let formats: HashSet<BarcodeFormat> = vec![BarcodeFormat::RSS_14, BarcodeFormat::RSS_EXPANDED]
        .into_iter()
        .collect();

    hints.insert(
        DecodeHintType::POSSIBLE_FORMATS,
        DecodeHintValue::PossibleFormats(formats),
    );

    hints.insert(DecodeHintType::TRY_HARDER, DecodeHintValue::TryHarder(true));
    hints.insert(DecodeHintType::ASSUME_GS1, DecodeHintValue::AssumeGs1(true));
    hints.insert(
        DecodeHintType::ALSO_INVERTED,
        DecodeHintValue::AlsoInverted(true),
    );

    hints
}

fn image_variants(img: &DynamicImage) -> Vec<DynamicImage> {
    let mut variants = Vec::new();
    variants.push(img.clone());

    let luma = img.to_luma8();
    variants.push(DynamicImage::ImageLuma8(luma.clone()));

    let mut inv = luma;
    image::imageops::invert(&mut inv);
    variants.push(DynamicImage::ImageLuma8(inv));

    variants.push(img.rotate90());
    variants.push(img.rotate180());
    variants.push(img.rotate270());

    let (w, h) = img.dimensions();
    if w > 0 && h > 0 {
        let max_dim = w.max(h);
        if max_dim < 1200 {
            let scale = (1200.0_f32 / max_dim as f32).clamp(1.25_f32, 2.5_f32);
            let nw = (w as f32 * scale).round() as u32;
            let nh = (h as f32 * scale).round() as u32;
            variants.push(img.resize(nw, nh, FilterType::CatmullRom));
        }
    }

    variants
}

fn try_decode(img: DynamicImage, hints: &HashMap<DecodeHintType, DecodeHintValue>) -> Result<ScanResult> {
    let mut reader = MultiFormatReader::default();
    let mut errors: Vec<anyhow::Error> = Vec::new();

    {
        let source = BufferedImageLuminanceSource::new(img.clone());
        let binarizer = HybridBinarizer::new(source);
        let mut bitmap = BinaryBitmap::new(binarizer);
        match reader.decode_with_hints(&mut bitmap, hints) {
            Ok(result) => {
                let format_string = format!("{:?}", result.getBarcodeFormat());
                let mut metadata = HashMap::new();
                for (k, v) in result.getRXingResultMetadata().iter() {
                    metadata.insert(format!("{:?}", k), format!("{:?}", v));
                }
                return Ok(ScanResult {
                    format: format_string,
                    text: result.getText().to_string(),
                    metadata,
                });
            }
            Err(e) => errors.push(anyhow::anyhow!("HybridBinarizer: {:?}", e)),
        }
    }

    {
        let source = BufferedImageLuminanceSource::new(img);
        let binarizer = GlobalHistogramBinarizer::new(source);
        let mut bitmap = BinaryBitmap::new(binarizer);
        match reader.decode_with_hints(&mut bitmap, hints) {
            Ok(result) => {
                let format_string = format!("{:?}", result.getBarcodeFormat());
                let mut metadata = HashMap::new();
                for (k, v) in result.getRXingResultMetadata().iter() {
                    metadata.insert(format!("{:?}", k), format!("{:?}", v));
                }
                return Ok(ScanResult {
                    format: format_string,
                    text: result.getText().to_string(),
                    metadata,
                });
            }
            Err(e) => errors.push(anyhow::anyhow!("GlobalHistogramBinarizer: {:?}", e)),
        }
    }

    Err(anyhow::anyhow!(
        "Failed to decode barcode (tried multiple strategies). Last errors: {}",
        errors
            .into_iter()
            .rev()
            .take(2)
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join(" | ")
    ))
}

fn decode_with_zxingcpp(reader: ZXingBarcodeReader, img: &DynamicImage) -> Result<ScanResult> {
    let gray = img.to_luma8();
    let iv = ZXingImageView::from_slice(
        gray.as_raw(),
        gray.width(),
        gray.height(),
        ZXingImageFormat::Lum,
    )
    .context("Failed to create zxingcpp ImageView")?;

    let barcodes = reader.from(iv).context("zxingcpp decode failed")?;
    let barcode = barcodes
        .into_iter()
        .find(|b| b.is_valid())
        .context("zxingcpp returned no valid barcodes")?;

    let mut metadata = HashMap::new();
    metadata.insert("content_type".to_string(), barcode.content_type().to_string());
    metadata.insert(
        "symbology_identifier".to_string(),
        barcode.symbology_identifier(),
    );
    metadata.insert("orientation".to_string(), barcode.orientation().to_string());
    metadata.insert("is_inverted".to_string(), barcode.is_inverted().to_string());
    metadata.insert("is_mirrored".to_string(), barcode.is_mirrored().to_string());
    metadata.insert("line_count".to_string(), barcode.line_count().to_string());
    metadata.insert("position".to_string(), barcode.position().to_string());

    Ok(ScanResult {
        format: barcode.format().to_string(),
        text: barcode.text(),
        metadata,
    })
}

fn try_decode_zxingcpp(img: &DynamicImage) -> Result<ScanResult> {
    let formats = ZXingBarcodeFormat::DataBar
        | ZXingBarcodeFormat::DataBarExpanded
        | ZXingBarcodeFormat::DataBarLimited;

    let local = zxingcpp::read()
        .formats(formats)
        .try_harder(true)
        .try_rotate(true)
        .try_invert(true)
        .try_downscale(true)
        .text_mode(ZXingTextMode::HRI)
        .return_errors(true)
        .max_number_of_symbols(1)
        .binarizer(ZXingBinarizer::LocalAverage);
    match decode_with_zxingcpp(local, img) {
        Ok(r) => return Ok(r),
        Err(e1) => {
            let global = zxingcpp::read()
                .formats(formats)
                .try_harder(true)
                .try_rotate(true)
                .try_invert(true)
                .try_downscale(true)
                .text_mode(ZXingTextMode::HRI)
                .return_errors(true)
                .max_number_of_symbols(1)
                .binarizer(ZXingBinarizer::GlobalHistogram);
            match decode_with_zxingcpp(global, img) {
                Ok(r) => Ok(r),
                Err(e2) => Err(anyhow::anyhow!(
                    "zxingcpp failed (LocalAverage: {e1}; GlobalHistogram: {e2})"
                )),
            }
        }
    }
}

pub fn decode_gs1_from_file<P: AsRef<Path>>(path: P) -> Result<ScanResult> {
    let img = image::open(path).context("Failed to open image file")?;

    let hints = default_gs1_hints();
    let variants = image_variants(&img);

    let mut last_err: Option<anyhow::Error> = None;
    for variant in &variants {
        match try_decode(variant.clone(), &hints) {
            Ok(r) => return Ok(r),
            Err(e) => last_err = Some(e),
        }
    }

    for variant in &variants {
        match try_decode_zxingcpp(variant) {
            Ok(r) => return Ok(r),
            Err(e) => last_err = Some(e),
        }
    }

    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("Failed to decode barcode")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selbex () {
        println!("Test: Selbex");
        let result = decode_gs1_from_file("samples/selbex.jpg").unwrap();
        // println!("{:?}", result);
        assert!(result.text == "0104987699458939".to_string());
    }

    #[test]
    fn test_loxoprofen_tape () {
        let result = decode_gs1_from_file("samples/loxoprofen_tape.jpg").unwrap();
        assert!(result.text == "0104987042357612".to_string());
    }

    #[test]
    fn test_loxoprofen_tablet () {
        println!("Test: Loxoprofen Na Tablet (Sawai)");
        let result = decode_gs1_from_file("samples/loxoprofen_tablet.jpg").unwrap();
        assert!(result.text == "0104987080989356".to_string());
    }
}