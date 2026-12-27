use laravel::auth::Auth;
use laravel::cache;
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::process::Process;
use laravel::str;
use serde_json::{Value, json};

use super::mailbox;
use crate::config::e2e::database_name;
use crate::config::toggles::toggles;
use crate::core::access::{Permission, PermissionSet, Role};
use crate::core::contracts::notifications::{NotificationCategory, NotificationPayload, Notifier};
use crate::models::{Notification, User};

/// La misma contraseña que siembran los seeders: la cuenta sirve también para entrar por la interfaz.
const DEFAULT_PASSWORD: &str = "password";

/// Los únicos comandos que se pueden lanzar. La ruta no pide contraseña: con cualquiera, sería una
/// terminal remota.
const ALLOWED_COMMANDS: [&str; 2] = ["cache:clear", "webhooks:dispatch"];

#[laravel::input]
#[validate(anyone)]
pub struct Account {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreUser {
    role: Role,
    #[transform(lowercase)]
    #[validate(email)]
    email: Option<String>,
    name: Option<String>,
    password: Option<Password>,
    /// Permisos directos. Sin la clave, una cuenta que ya existe conserva los suyos.
    permissions: Option<Vec<Permission>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct Notice {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    title: Option<String>,
    body: Option<String>,
    category: Option<NotificationCategory>,
    url: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct CommandLine {
    command: String,
    #[serde(default)]
    arguments: Vec<String>,
}

#[laravel::query]
pub struct Recipient {
    to: Option<String>,
}

/// Confirma a la suite contra qué base está corriendo.
pub async fn ping() -> laravel::Result<Json<Value>> {
    let config = laravel::config();

    Ok(Json(json!({
        "ok": true,
        "app": config.app.name,
        "environment": config.app.env.as_str(),
        "database": database_name(&config.database),
        "users": User::query().count().await?,
    })))
}

pub async fn login_as(auth: Auth<User>, Valid(input): Valid<Account>) -> laravel::Result<Response> {
    let Some(user) = find(&input.email).await? else {
        return Ok(unknown_account(&input.email));
    };

    auth.login(&user).await?;

    Ok(Json(described(&user)).into_response())
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    auth.logout().await?;

    Ok(Json(json!({ "ok": true })))
}

/// Crea la cuenta o deja como se pide la que ya existe.
pub async fn store_user(Valid(input): Valid<StoreUser>) -> laravel::Result<Response> {
    let email = input
        .email
        .unwrap_or_else(|| format!("e2e-{}@e2e.test", str::random(16).to_lowercase()));
    let permissions = match input.permissions {
        Some(permissions) => PermissionSet::from_iter(permissions),
        None => find(&email).await?.map(|user| user.permissions).unwrap_or_default(),
    };

    let user = User::update_or_create(
        User::email.eq(email),
        create!(User {
            name: input.name.unwrap_or_else(|| "Usuario E2E".to_owned()),
            password: input.password.unwrap_or_else(|| Password::from(DEFAULT_PASSWORD)),
            email_verified_at: laravel::now(),
            role: input.role,
            permissions,
            ..
        }),
    )
    .await?;

    Ok(Json(described(&user)).with_status(201).into_response())
}

/// `deleted: 0` no es un error: la cuenta ya no estaba.
pub async fn destroy_user(Valid(input): Valid<Account>) -> laravel::Result<Json<Value>> {
    let deleted = User::query().filter(User::email.eq(input.email)).delete().await?;

    Ok(Json(json!({ "deleted": deleted })))
}

/// Manda un aviso por el mismo contrato que usa la aplicación, así que pasa por las preferencias.
pub async fn notify(Valid(input): Valid<Notice>) -> laravel::Result<Response> {
    let Some(user) = find(&input.email).await? else {
        return Ok(unknown_account(&input.email));
    };

    if !toggles().notifications {
        return Ok(refused(
            409,
            "El módulo Notifications está apagado (NOTIFICATIONS_ENABLED).",
        ));
    }

    let payload = NotificationPayload {
        category: input.category.unwrap_or(NotificationCategory::System),
        url: input.url,
        mail: false,
        push: false,
        ..NotificationPayload::new(
            input.title.unwrap_or_else(|| "Aviso de prueba".to_owned()),
            input.body.unwrap_or_else(|| "Cuerpo del aviso de prueba.".to_owned()),
        )
    };

    laravel::resolve::<dyn Notifier>()
        .await?
        .notify(user.id, payload)
        .await?;

    let unread = Notification::unread_of(&user).count().await?;

    Ok(Json(json!({ "ok": true, "user_id": user.id, "unread": unread }))
        .with_status(201)
        .into_response())
}

pub async fn last_mail(Query(query): Query<Recipient>) -> laravel::Result<Response> {
    let to = query.to.filter(|to| !to.is_empty());

    Ok(match (mailbox::last(to.as_deref()).await?, to) {
        (Some(mail), _) => Json(mail).into_response(),
        (None, Some(to)) => refused(404, &format!("No hay ningún correo para «{to}».")),
        (None, None) => refused(404, "El buzón está vacío."),
    })
}

pub async fn clear_mail() -> laravel::Result<Json<Value>> {
    mailbox::clear().await?;

    Ok(Json(json!({ "ok": true })))
}

/// Los límites de peticiones viven en la caché, que en una base de pruebas se puede vaciar entera.
pub async fn clear_throttle() -> laravel::Result<Json<Value>> {
    cache::flush().await?;

    Ok(Json(json!({ "ok": true })))
}

/// Corre un comando como lo haría la agenda: el mismo binario, en otro proceso y con este entorno.
pub async fn run_command(Valid(input): Valid<CommandLine>) -> laravel::Result<Response> {
    if !ALLOWED_COMMANDS.contains(&input.command.as_str()) {
        return Ok(Json(json!({
            "error": format!("«{}» no está en la lista de comandos del harness.", input.command),
            "allowed": ALLOWED_COMMANDS,
        }))
        .with_status(422)
        .into_response());
    }

    let program = std::env::current_exe()?.to_string_lossy().into_owned();
    let line = [program, "--no-interaction".to_owned(), input.command]
        .into_iter()
        .chain(input.arguments);
    let result = Process::new(line).run().await?;

    Ok(Json(json!({
        "exit_code": result.exit_code(),
        "output": format!("{}{}", result.output(), result.error_output()),
    }))
    .into_response())
}

async fn find(email: &str) -> laravel::Result<Option<User>> {
    User::first_where(User::email.eq(email)).await
}

fn described(user: &User) -> Value {
    json!({
        "id": user.id,
        "email": user.email,
        "role": user.role,
        "permissions": user.permissions,
    })
}

fn unknown_account(email: &str) -> Response {
    refused(404, &format!("No existe el usuario «{email}»."))
}

fn refused(status: u16, reason: &str) -> Response {
    Json(json!({ "error": reason })).with_status(status).into_response()
}
