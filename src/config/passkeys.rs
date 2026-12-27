use laravel::config::Section;

/// El dominio al que quedan atadas las credenciales sale de `APP_URL`; no tiene variable propia.
#[derive(Debug, Clone, Section)]
pub struct Passkeys {
    /// De aquí sale el identificador de cada usuario ante el autenticador. Sin valor se usa
    /// `APP_KEY`: fíjalo antes de rotarla o las passkeys registradas dejarán de servir.
    #[env("PASSKEYS_USER_HANDLE_SECRET")]
    pub user_handle_secret: Option<String>,
}
