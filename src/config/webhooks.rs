/// Eventos publicables: `{dominio}.{recurso}.{verbo en pasado}` y su descripción. Publicar uno que
/// no está aquí es un error.
pub const EVENTS: &[(&str, &str)] = &[("auth.api_token.issued", "Se emitió un token de API para un usuario")];
