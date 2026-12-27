//! El buzón de la suite: un correo por línea, en JSON.

use std::io::ErrorKind;
use std::path::PathBuf;

use laravel::mail::{Email, SentMessage, Transport};
use laravel::str;
use serde::{Deserialize, Serialize};
use tokio::fs::{self, OpenOptions};
use tokio::io::AsyncWriteExt;

use crate::config::e2e::E2e;

const CODE_LENGTH: usize = 6;

pub struct Mailbox;

#[derive(Serialize, Deserialize)]
struct Stored {
    to: Vec<String>,
    subject: String,
    body: String,
}

#[derive(Serialize)]
pub struct Mail {
    to: String,
    subject: String,
    body: String,
    /// El código de un solo uso, si el correo trae uno.
    otp: Option<String>,
    links: Vec<String>,
}

impl Transport for Mailbox {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let stored = Stored {
            to: email.to().iter().map(|address| address.email().to_owned()).collect(),
            subject: email.subject().to_owned(),
            body: email.text().or_else(|| email.html()).unwrap_or_default().to_owned(),
        };
        let mut line = serde_json::to_vec(&stored)?;
        line.push(b'\n');

        // Una sola escritura en modo `append`: dos correos a la vez no se mezclan...
        let mut file = OpenOptions::new().create(true).append(true).open(path()).await?;
        file.write_all(&line).await?;
        file.flush().await?;

        Ok(SentMessage::new(str::uuid().to_string()))
    }
}

/// El último correo o, con `to`, el último para esa dirección: la suite corre en paralelo y el
/// último a secas puede ser de otro test.
pub async fn last(to: Option<&str>) -> laravel::Result<Option<Mail>> {
    let contents = match fs::read_to_string(path()).await {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };

    let is_recipient =
        |stored: &Stored| to.is_none_or(|to| stored.to.iter().any(|address| address.eq_ignore_ascii_case(to)));

    Ok(contents
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str(line).ok())
        .find(is_recipient)
        .map(Mail::from))
}

pub async fn clear() -> laravel::Result<()> {
    Ok(fs::write(path(), "").await?)
}

fn path() -> PathBuf {
    let config = laravel::config();

    config.app.base_path.join(&config.section::<E2e>().mailbox)
}

impl From<Stored> for Mail {
    fn from(stored: Stored) -> Self {
        Self {
            to: stored.to.join(", "),
            otp: code_in(&stored.body).or_else(|| code_in(&stored.subject)),
            links: links_in(&stored.body),
            subject: stored.subject,
            body: stored.body,
        }
    }
}

fn code_in(text: &str) -> Option<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .find(|word| word.len() == CODE_LENGTH && word.bytes().all(|byte| byte.is_ascii_digit()))
        .map(str::to_owned)
}

fn links_in(text: &str) -> Vec<String> {
    let mut links: Vec<String> = Vec::new();

    for word in text.split(|character: char| character.is_whitespace() || "\"'<>()[]".contains(character)) {
        if (word.starts_with("http://") || word.starts_with("https://")) && !links.iter().any(|link| link == word) {
            links.push(word.to_owned());
        }
    }

    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_a_word_of_six_digits() {
        assert_eq!(code_in("Tu código es **481516**."), Some("481516".to_owned()));
        assert_eq!(code_in("Pedido 1234567, token a123456, año 2026"), None);
    }

    #[test]
    fn links_keep_their_order_without_repeating() {
        let text =
            "Entra en <https://ferrum.test/a?b=1&c=2> o (http://localhost:8010/x).\nhttps://ferrum.test/a?b=1&c=2";

        assert_eq!(
            links_in(text),
            ["https://ferrum.test/a?b=1&c=2", "http://localhost:8010/x"]
        );
    }
}
