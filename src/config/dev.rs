use laravel::config::Config;

/// Atajos de desarrollo. No tienen variable propia para que nadie pueda encenderlos en
/// producción: dependen de `APP_ENV=local`.
#[derive(Clone, Debug)]
pub struct DevTools {
    pub account_switcher: bool,
}

impl DevTools {
    pub fn register(config: &mut Config) {
        let account_switcher = config.app.env.is_local();

        config.set(Self { account_switcher });
    }
}
