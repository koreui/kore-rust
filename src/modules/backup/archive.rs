use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use laravel::task;
use zip::write::SimpleFileOptions;
use zip::{AesMode, CompressionMethod, ZipWriter};

/// Lo que entra en el zip: un archivo o una carpeta entera, y la ruta que tendrá dentro.
pub struct Entry {
    pub source: PathBuf,
    pub name: PathBuf,
}

/// Sólo se cifra el contenido; los nombres de los archivos se leen sin la contraseña.
pub async fn write(
    path: PathBuf,
    entries: Vec<Entry>,
    excluded: Vec<PathBuf>,
    password: Option<String>,
) -> laravel::Result<()> {
    task::spawn_blocking(move || {
        let mut archive = ZipWriter::new(File::create(path)?);

        for Entry { source, name } in entries {
            add(&mut archive, &source, &name, &excluded, password.as_deref())?;
        }

        archive.finish()?;

        Ok(())
    })
    .await?
}

fn add(
    archive: &mut ZipWriter<File>,
    source: &Path,
    name: &Path,
    excluded: &[PathBuf],
    password: Option<&str>,
) -> laravel::Result<()> {
    let metadata = match fs::symlink_metadata(source) {
        Ok(metadata) => metadata,
        // Un archivo que se borra mientras se copia no invalida la copia...
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };

    if metadata.is_symlink() || excluded.iter().any(|excluded| excluded == source) {
        return Ok(());
    }

    if metadata.is_dir() {
        for child in fs::read_dir(source)? {
            let child = child?;
            add(
                archive,
                &child.path(),
                &name.join(child.file_name()),
                excluded,
                password,
            )?;
        }

        return Ok(());
    }

    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);
    let options = match password {
        Some(password) => options.with_aes_encryption(AesMode::Aes256, password),
        None => options,
    };

    let mut file = File::open(source)?;
    archive.start_file_from_path(name, options)?;
    io::copy(&mut file, archive)?;

    Ok(())
}
