use crate::core::contracts::notifications::NotificationCategory;

/// Los tres canales van siempre: un PUT reemplaza la preferencia entera.
#[laravel::input]
#[derive(utoipa::ToSchema)]
#[validate(authenticated)]
pub struct UpdatePreference {
    #[validate(required, label = "categoría")]
    pub category: NotificationCategory,
    #[validate(required, label = "bandeja")]
    pub in_app: bool,
    #[validate(required, label = "correo")]
    pub mail: bool,
    #[validate(required, label = "push")]
    pub push: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePreferences {
    #[validate(required, distinct(category), label = "preferencias")]
    pub preferences: Vec<UpdatePreference>,
}
