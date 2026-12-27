use laravel::http::{Next, Request, Response, middleware};

use crate::config::security::Security;

/// `style-src` necesita `unsafe-inline` por la barra de progreso de Inertia; los scripts no.
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self'; \
    style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; \
    connect-src 'self' wss:; object-src 'none'; frame-ancestors 'self'; base-uri 'self'; \
    form-action 'self'";

/// Completa las cabeceras que Laravel ya emite (`X-Frame-Options` y `X-Content-Type-Options`).
#[middleware]
pub async fn browser_policies(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await.with_headers([
        ("referrer-policy", "strict-origin-when-cross-origin"),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=(), payment=()",
        ),
        ("cross-origin-opener-policy", "same-origin"),
    ]);

    // En local, Vite sirve los módulos desde otro origen e inyecta scripts en línea...
    if laravel::config().app.env.is_local() {
        return response;
    }

    let config = laravel::config().section::<Security>().clone();

    if config.csp {
        let name = if config.csp_report_only {
            "content-security-policy-report-only"
        } else {
            "content-security-policy"
        };

        let policy = config.csp_report_uri.filter(|uri| !uri.trim().is_empty()).map_or_else(
            || CONTENT_SECURITY_POLICY.to_owned(),
            |uri| format!("{CONTENT_SECURITY_POLICY}; report-uri {}", uri.trim()),
        );

        response = response.with_header(name, policy);
    }

    if config.hsts {
        response = response.with_header("strict-transport-security", "max-age=31536000; includeSubDomains");
    }

    response
}
