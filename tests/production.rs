#![allow(clippy::unwrap_used)]

use std::process::Command;

/// Una pantalla de error con `APP_DEBUG=true` enseña el entorno entero.
#[test]
fn production_refuses_to_start_with_debug() {
    let output = Command::new(env!("CARGO_BIN_EXE_kore-rust"))
        .arg("migrate:status")
        .envs([("APP_ENV", "production"), ("APP_DEBUG", "true")])
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("APP_DEBUG=true"));
}
