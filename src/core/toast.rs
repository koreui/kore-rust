use laravel::{inertia, lang};
use serde_json::json;

/// Los avisos que enseña `KoreToaster`, con la forma que espera `useKoreFlash`.
fn send(kind: &str, title: String, description: String) -> laravel::Result<()> {
    inertia::flash(
        "toast",
        json!({ "type": kind, "title": title, "description": description }),
    )
}

pub fn success(message: String) -> laravel::Result<()> {
    send("success", lang::get!("¡Listo!"), message)
}

pub fn warning(title: String, message: String) -> laravel::Result<()> {
    send("warning", title, message)
}

pub fn error(title: String, message: String) -> laravel::Result<()> {
    send("error", title, message)
}
