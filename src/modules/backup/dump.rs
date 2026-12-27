use std::path::Path;
use std::process::Stdio;

use laravel::config::database::Source;
use laravel::http::client::reqwest::Url;
use percent_encoding::percent_decode_str;
use tokio::process::Command;

/// Vuelca la base de datos por defecto en `path`, como SQL.
pub async fn write(binary: &str, path: &Path) -> laravel::Result<()> {
    let connection = connection()?;
    let file = std::fs::File::create(path)?;

    let output = Command::new(binary)
        .args(["--no-owner", "--no-acl", "--no-password"])
        .arg(format!("--dbname={}", connection.url))
        .env("PGPASSWORD", connection.password)
        .stdin(Stdio::null())
        .stdout(file)
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| laravel::Error::msg(format!("No se pudo ejecutar {binary}: {error}")))?
        .wait_with_output()
        .await?;

    if !output.status.success() {
        return Err(laravel::Error::msg(format!(
            "{binary} terminó con {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }

    Ok(())
}

/// La contraseña va aparte: los argumentos de un proceso los ve cualquier usuario de la máquina.
#[derive(Debug, PartialEq, Eq)]
struct Connection {
    url: String,
    password: String,
}

fn connection() -> laravel::Result<Connection> {
    let config = laravel::config();
    let database = &config.database;

    match database
        .connections
        .get(&database.default)
        .map(|connection| &connection.source)
    {
        Some(Source::Url(url)) => split_password(url),
        _ => Err(laravel::Error::msg(
            "La copia de seguridad necesita la conexión en DATABASE_URL",
        )),
    }
}

fn split_password(url: &str) -> laravel::Result<Connection> {
    // El error no lleva la dirección: contiene la contraseña...
    let invalid = || laravel::Error::msg("DATABASE_URL no es una dirección válida");
    let mut url = Url::parse(url).map_err(|_| invalid())?;

    let password = percent_decode_str(url.password().unwrap_or_default())
        .decode_utf8()?
        .into_owned();
    url.set_password(None).map_err(|()| invalid())?;

    Ok(Connection {
        url: url.into(),
        password,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_password_is_taken_out_of_the_address() {
        assert_eq!(
            split_password("postgres://app:s%40creta@db:5432/app?sslmode=require").ok(),
            Some(Connection {
                url: "postgres://app@db:5432/app?sslmode=require".into(),
                password: "s@creta".into(),
            })
        );
    }
}
