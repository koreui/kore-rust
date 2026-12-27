use std::io::{self, Cursor};
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngDecoder, PngEncoder};
use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageError, ImageFormat, ImageReader};
use laravel::model::update;
use laravel::prelude::*;
use laravel::process::Process;
use laravel::{storage, task};

use crate::config::files::{Files, files};
use crate::core::contracts::files::CompressionStatus;
use crate::models::Media;

/// Fallar aquí no cuesta el archivo: el original sólo se sustituye por uno más pequeño.
pub async fn compress(file_id: u64) -> laravel::Result<CompressionStatus> {
    let Some(mut media) = Media::find(file_id).await? else {
        return Ok(CompressionStatus::Skipped);
    };

    let (status, size) = match attempt(&media).await {
        Ok(Some(compressed)) => {
            let size = compressed.len() as u64;

            if size > 0 && size < media.size {
                storage::disk(&media.disk)?.put(&media.path(), compressed).await?;
                (CompressionStatus::Done, size)
            } else {
                (CompressionStatus::Done, media.size)
            }
        }
        Ok(None) => (CompressionStatus::Skipped, media.size),
        Err(error) => {
            tracing::warn!(file_id, %error, "no se pudo comprimir el archivo");
            (CompressionStatus::Failed, media.size)
        }
    };

    update!(media {
        compression_status: status,
        size
    })
    .await?;

    Ok(status)
}

/// `None` cuando no hay nada que hacer: un tipo que no se comprime, o falta Ghostscript.
async fn attempt(media: &Media) -> laravel::Result<Option<Vec<u8>>> {
    let config = files();

    let format = match media.mime_type.as_deref() {
        Some("application/pdf") => None,
        Some("image/jpeg") => Some(ImageFormat::Jpeg),
        Some("image/png") => Some(ImageFormat::Png),
        _ => return Ok(None),
    };

    let contents = storage::disk(&media.disk)?.get(&media.path()).await?;

    match format {
        Some(format) => task::spawn_blocking(move || compress_image(&contents, format, config.image_quality)).await?,
        None => compress_pdf(&contents, &config).await,
    }
}

fn compress_image(contents: &[u8], format: ImageFormat, quality: u8) -> laravel::Result<Option<Vec<u8>>> {
    // Recodificar un PNG animado lo dejaría en su primer fotograma...
    if format == ImageFormat::Png && PngDecoder::new(Cursor::new(contents))?.is_apng()? {
        return Ok(None);
    }

    let mut decoder = ImageReader::with_format(Cursor::new(contents), format).into_decoder()?;
    let orientation = decoder.orientation()?;
    let profile = decoder.icc_profile()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    let mut output = Vec::new();

    // El EXIF no se conserva, así que el giro que indicaba se aplica a los píxeles...
    image.apply_orientation(orientation);

    if format == ImageFormat::Jpeg {
        let mut encoder = JpegEncoder::new_with_quality(&mut output, quality.clamp(1, 100));

        if let Some(profile) = profile {
            encoder.set_icc_profile(profile).map_err(ImageError::Unsupported)?;
        }

        image.write_with_encoder(encoder)?;
    } else {
        let mut encoder = PngEncoder::new_with_quality(&mut output, CompressionType::Best, FilterType::Adaptive);

        if let Some(profile) = profile {
            encoder.set_icc_profile(profile).map_err(ImageError::Unsupported)?;
        }

        image.write_with_encoder(encoder)?;
    }

    Ok(Some(output))
}

async fn compress_pdf(contents: &[u8], config: &Files) -> laravel::Result<Option<Vec<u8>>> {
    let mut directory = tempfile::Builder::new();
    directory.prefix("ferrum-files-");

    let directory = match &config.tmp_dir {
        Some(path) => directory.tempdir_in(path)?,
        None => directory.tempdir()?,
    };

    let input = directory.path().join("input.pdf");
    let output = directory.path().join("output.pdf");

    tokio::fs::write(&input, contents).await?;

    let finished = ghostscript(&config.ghostscript_binary, &input, &output).run().await;

    match finished {
        Ok(result) => {
            result.ensure_successful()?;
        }
        Err(error) if is_missing(&error) => return Ok(None),
        Err(error) => return Err(error),
    }

    Ok(Some(tokio::fs::read(&output).await?))
}

fn ghostscript(binary: &str, input: &Path, output: &Path) -> Process {
    Process::new([
        binary.to_owned(),
        "-dSAFER".to_owned(),
        "-sDEVICE=pdfwrite".to_owned(),
        "-dCompatibilityLevel=1.4".to_owned(),
        "-dPDFSETTINGS=/ebook".to_owned(),
        "-dNOPAUSE".to_owned(),
        "-dQUIET".to_owned(),
        "-dBATCH".to_owned(),
        format!("-sOutputFile={}", output.display()),
        input.display().to_string(),
    ])
    .timeout(100.seconds())
}

fn is_missing(error: &laravel::Error) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == io::ErrorKind::NotFound)
}
