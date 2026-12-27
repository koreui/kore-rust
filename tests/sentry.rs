#![allow(clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use laravel::testing::prelude::*;

static SENTRY: OnceLock<Mutex<Receiver<String>>> = OnceLock::new();

/// Un Sentry de mentira en un puerto libre, y una aplicación que le envía sus errores.
fn reporting() -> Application {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (sender, receiver) = mpsc::channel();
    SENTRY.set(Mutex::new(receiver)).unwrap();

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            stream.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
            let mut request = Vec::new();
            let _ = stream.read_to_end(&mut request);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
            let _ = sender.send(String::from_utf8_lossy(&request).into_owned());
        }
    });

    app::testing::configure()
        .with_env("SENTRY_DSN", format!("http://clave@127.0.0.1:{port}/1"))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/_test/falla", async || -> laravel::Result<String> {
                    Err(laravel::Error::msg("se acabó el papel"))
                });
                route.get("/_test/prohibido", async || -> laravel::Result<String> {
                    Err(laravel::abort(403))
                });
            });
        })
        .create()
}

fn with_an_invalid_dsn() -> Application {
    app::testing::configure()
        .with_env("SENTRY_DSN", "esto no es un dsn")
        .create()
}

#[laravel::test(app = reporting)]
async fn server_errors_are_reported_and_client_errors_are_not(app: Application) {
    app.get("/_test/prohibido").await.assert_forbidden();
    app.get("/_test/falla?token=privado").await.assert_server_error();

    let received = tokio::task::spawn_blocking(|| {
        SENTRY
            .get()
            .unwrap()
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
    })
    .await
    .unwrap();

    assert!(received.contains("se acabó el papel"), "{received}");
    assert!(received.contains("\"environment\":\"testing\""), "{received}");
    assert!(received.contains("\"http.method\":\"GET\""), "{received}");
    assert!(received.contains("\"http.route\":\"/_test/falla\""), "{received}");
    assert!(received.contains("\"request_id\":\""), "{received}");
    assert!(!received.contains("privado"), "{received}");
}

#[laravel::test(app = with_an_invalid_dsn)]
async fn an_invalid_dsn_does_not_stop_the_application(app: Application) {
    app.get("/login").await.assert_ok();
}
