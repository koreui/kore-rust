use laravel::config::Config;
use laravel::http::client::reqwest::Url;

use crate::config::tenancy::Tenancy;

/// Los dominios centrales de `TENANCY_CENTRAL_DOMAINS` y el de `APP_URL`, en minúsculas.
pub fn central(config: &Config) -> Vec<String> {
    let app_url = Url::parse(&config.app.url).ok();
    let app_host = app_url.as_ref().and_then(Url::host_str);

    let mut domains: Vec<String> = config
        .section::<Tenancy>()
        .central_domains
        .iter()
        .map(String::as_str)
        .chain(app_host)
        .map(|domain| domain.trim().to_ascii_lowercase())
        .filter(|domain| !domain.is_empty())
        .collect();

    domains.sort();
    domains.dedup();

    domains
}

/// El dominio normalizado, o `None` si no es un nombre de host sin esquema, puerto ni ruta.
pub fn normalize(domain: &str) -> Option<String> {
    let domain = domain.trim().to_ascii_lowercase();
    let is_label = |label: &str| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    };

    (domain.len() <= 253 && domain.split('.').all(is_label)).then_some(domain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_host_names_are_domains() {
        assert_eq!(normalize(" Acme.Example.COM ").as_deref(), Some("acme.example.com"));

        for domain in [
            "",
            "https://acme.test",
            "acme.test:8000",
            "acme.test/x",
            "acme..test",
            "-a.test",
        ] {
            assert_eq!(normalize(domain), None, "{domain}");
        }
    }
}
