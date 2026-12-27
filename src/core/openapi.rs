//! Lo común a toda la especificación OpenAPI. Cada módulo documenta sus rutas junto a sus handlers
//! con `#[utoipa::path]` y las expone en `api_docs()`; aquí se añade lo que no cambia de una a otra.

use utoipa::openapi::path::{Operation, PathItem};
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityRequirement, SecurityScheme};
use utoipa::openapi::{Components, Info, OpenApi, Ref, RefOr, ResponseBuilder};
use utoipa::openapi::{ContentBuilder, OpenApiBuilder};
use utoipa::{PartialSchema, ToSchema};

use crate::core::errors::ApiError;

pub const PREFIX: &str = "/api/v1";
const TOKEN: &str = "token";

/// La especificación completa, con el prefijo de la versión y los errores del contrato.
pub fn document(app_name: &str, modules: OpenApi) -> OpenApi {
    let mut api = OpenApiBuilder::new()
        .info(Info::new(format!("{app_name} API"), "v1".to_owned()))
        .build()
        .nest(PREFIX, modules);

    let components = api.components.get_or_insert_with(Components::new);
    components.add_security_scheme(
        TOKEN,
        SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
    );
    components
        .schemas
        .insert(ApiError::name().into_owned(), ApiError::schema());

    let mut nested = Vec::new();
    ApiError::schemas(&mut nested);
    components.schemas.extend(nested);

    for (path, item) in &mut api.paths.paths {
        for (method, operation) in operations(item) {
            operation.operation_id = Some(operation_id(method, path));
            complete(operation, path.contains('{'));
        }
    }

    api
}

fn operations(item: &mut PathItem) -> impl Iterator<Item = (&'static str, &mut Operation)> {
    [
        ("get", &mut item.get),
        ("post", &mut item.post),
        ("put", &mut item.put),
        ("patch", &mut item.patch),
        ("delete", &mut item.delete),
    ]
    .into_iter()
    .filter_map(|(method, operation)| Some((method, operation.as_mut()?)))
}

/// `utoipa` usa el nombre del handler, y `index` o `store` se repiten en cada módulo.
fn operation_id(method: &str, path: &str) -> String {
    let path = path.trim_start_matches(PREFIX).replace(['{', '}'], "");

    format!("{method}{}", path.replace('/', "-"))
}

/// Una operación pide token salvo que declare `security(())`.
fn complete(operation: &mut Operation, has_parameters: bool) {
    let security = operation
        .security
        .get_or_insert_with(|| vec![SecurityRequirement::new(TOKEN, Vec::<String>::new())]);
    let public = security
        .iter()
        .all(|requirement| *requirement == SecurityRequirement::default());

    let errors = [
        (!public, "401", "No has iniciado sesión"),
        (!public, "403", "No tienes permiso"),
        (has_parameters, "404", "No existe"),
        (operation.request_body.is_some(), "422", "Los datos no son válidos"),
        (true, "429", "Demasiadas peticiones"),
    ];

    for (applies, status, description) in errors {
        if applies {
            operation
                .responses
                .responses
                .entry(status.to_owned())
                .or_insert_with(|| error(description));
        }
    }
}

fn error(description: &str) -> RefOr<utoipa::openapi::Response> {
    ResponseBuilder::new()
        .description(description)
        .content(
            "application/json",
            ContentBuilder::new()
                .schema(Some(Ref::from_schema_name(ApiError::name())))
                .build(),
        )
        .build()
        .into()
}
