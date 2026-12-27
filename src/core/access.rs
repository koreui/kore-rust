use std::collections::BTreeSet;

use laravel::db;
use laravel::prelude::*;
use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;
use utoipa::ToSchema;

/// Todo lo que se puede autorizar. Añadir una variante obliga al compilador a pedir su etiqueta
/// y su módulo. El catálogo no depende de los toggles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Enum, TS, ToSchema)]
#[ts(export)]
pub enum Permission {
    #[serde(rename = "dashboard.view")]
    DashboardView,
    #[serde(rename = "users.view")]
    UsersView,
    #[serde(rename = "users.create")]
    UsersCreate,
    #[serde(rename = "users.edit")]
    UsersEdit,
    #[serde(rename = "users.delete")]
    UsersDelete,
    #[serde(rename = "roles.view")]
    RolesView,
    #[serde(rename = "roles.create")]
    RolesCreate,
    #[serde(rename = "roles.edit")]
    RolesEdit,
    #[serde(rename = "roles.delete")]
    RolesDelete,
    #[serde(rename = "invitations.manage")]
    InvitationsManage,
    #[serde(rename = "settings.manage")]
    SettingsManage,
    #[serde(rename = "webhooks.manage")]
    WebhooksManage,
}

impl Permission {
    pub const ALL: &[Self] = &[
        Self::DashboardView,
        Self::UsersView,
        Self::UsersCreate,
        Self::UsersEdit,
        Self::UsersDelete,
        Self::RolesView,
        Self::RolesCreate,
        Self::RolesEdit,
        Self::RolesDelete,
        Self::InvitationsManage,
        Self::SettingsManage,
        Self::WebhooksManage,
    ];

    /// El nombre estable: es también el scope de los tokens de la API.
    pub const fn name(self) -> &'static str {
        match self {
            Self::DashboardView => "dashboard.view",
            Self::UsersView => "users.view",
            Self::UsersCreate => "users.create",
            Self::UsersEdit => "users.edit",
            Self::UsersDelete => "users.delete",
            Self::RolesView => "roles.view",
            Self::RolesCreate => "roles.create",
            Self::RolesEdit => "roles.edit",
            Self::RolesDelete => "roles.delete",
            Self::InvitationsManage => "invitations.manage",
            Self::SettingsManage => "settings.manage",
            Self::WebhooksManage => "webhooks.manage",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::DashboardView => "Ver Dashboard",
            Self::UsersView => "Ver usuarios",
            Self::UsersCreate => "Crear usuarios",
            Self::UsersEdit => "Editar usuarios",
            Self::UsersDelete => "Eliminar usuarios",
            Self::RolesView => "Ver roles",
            Self::RolesCreate => "Crear roles",
            Self::RolesEdit => "Editar roles",
            Self::RolesDelete => "Eliminar roles",
            Self::InvitationsManage => "Gestionar invitaciones",
            Self::SettingsManage => "Administrar ajustes",
            Self::WebhooksManage => "Gestionar webhooks",
        }
    }

    /// El grupo con el que se muestra en la matriz de permisos.
    pub const fn module(self) -> &'static str {
        match self {
            Self::DashboardView => "Dashboard",
            Self::UsersView => "Usuarios",
            Self::UsersCreate => "Usuarios",
            Self::UsersEdit => "Usuarios",
            Self::UsersDelete => "Usuarios",
            Self::RolesView => "Roles",
            Self::RolesCreate => "Roles",
            Self::RolesEdit => "Roles",
            Self::RolesDelete => "Roles",
            Self::InvitationsManage => "Invitaciones",
            Self::SettingsManage => "Ajustes",
            Self::WebhooksManage => "Webhooks",
        }
    }
}

/// Los nombres serializados son los de kore: los publica la API y los guarda `users.role`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum, TS, ToSchema)]
#[ts(export)]
pub enum Role {
    /// Sólo se asigna por consola y no aparece en la interfaz.
    #[serde(rename = "superadmin")]
    Superadmin,
    #[serde(rename = "Administrador")]
    Admin,
    #[serde(rename = "Usuario")]
    User,
}

impl Role {
    pub const ASSIGNABLE: &[Self] = &[Self::Admin, Self::User];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Superadmin => "Superadministrador",
            Self::Admin => "Administrador",
            Self::User => "Usuario",
        }
    }

    pub const fn permissions(self) -> &'static [Permission] {
        match self {
            Self::Superadmin | Self::Admin => Permission::ALL,
            Self::User => &[Permission::DashboardView],
        }
    }
}

/// Permisos directos de un usuario, guardados en una columna JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, db::Json, ToSchema)]
#[serde(transparent)]
pub struct PermissionSet(BTreeSet<Permission>);

impl PermissionSet {
    pub fn iter(&self) -> impl Iterator<Item = Permission> {
        self.0.iter().copied()
    }

    pub fn contains(&self, permission: Permission) -> bool {
        self.0.contains(&permission)
    }
}

impl FromIterator<Permission> for PermissionSet {
    fn from_iter<I: IntoIterator<Item = Permission>>(permissions: I) -> Self {
        Self(permissions.into_iter().collect())
    }
}

/// Descarta los permisos que ya no existen: retirar una variante del enum no debe impedir
/// cargar a los usuarios que la tenían guardada.
impl<'de> Deserialize<'de> for PermissionSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let stored = Vec::<serde_json::Value>::deserialize(deserializer)?;

        Ok(stored
            .into_iter()
            .filter_map(|value| serde_json::from_value(value).ok())
            .collect())
    }
}

/// Una opción de un `<select>` o de una lista de casillas.
#[derive(Serialize)]
pub struct Choice<T> {
    pub value: T,
    pub label: &'static str,
}

/// Lleva sus permisos para que el formulario los marque al elegir el rol.
#[derive(Serialize)]
pub struct RoleChoice {
    pub value: Role,
    pub label: &'static str,
    pub permissions: &'static [Permission],
}

pub fn role_choices() -> Vec<RoleChoice> {
    Role::ASSIGNABLE
        .iter()
        .map(|&role| RoleChoice {
            value: role,
            label: role.label(),
            permissions: role.permissions(),
        })
        .collect()
}

/// Los permisos de un módulo, para pintar la matriz agrupada.
#[derive(Serialize)]
pub struct PermissionGroup {
    pub module: &'static str,
    pub permissions: Vec<Choice<Permission>>,
}

pub fn permission_groups() -> Vec<PermissionGroup> {
    let mut groups: Vec<PermissionGroup> = Vec::new();

    for &permission in Permission::ALL {
        let choice = Choice {
            value: permission,
            label: permission.label(),
        };

        match groups.last_mut() {
            Some(group) if group.module == permission.module() => group.permissions.push(choice),
            _ => groups.push(PermissionGroup {
                module: permission.module(),
                permissions: vec![choice],
            }),
        }
    }

    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_matches_what_is_serialized() {
        for permission in Permission::ALL {
            assert_eq!(serde_json::json!(permission), permission.name());
        }
    }

    #[test]
    fn a_retired_permission_does_not_break_the_stored_set() {
        let set: PermissionSet = serde_json::from_str(r#"["users.view", "reports.export"]"#).expect("valid JSON");

        assert_eq!(set, PermissionSet::from_iter([Permission::UsersView]));
    }
}
