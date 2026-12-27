use app::core::access::{Permission, PermissionSet, Role};
use app::core::account::AccountStatus;
use app::models::User;
use app::modules::auth::events::AccountActivated;
use app::modules::users::events::{UserCreated, UserDeleted, UserUpdated};
use ferrum_audit::Activity;
use laravel::event;
use laravel::model::update;
use laravel::testing::prelude::*;

fn payload(role: &str, permissions: &[&str]) -> serde_json::Value {
    json!({
        "name": "Ada Lovelace",
        "email": "Ada@Example.com",
        "password": "clave-segura-1",
        "password_confirmation": "clave-segura-1",
        "role": role,
        "permissions": permissions,
    })
}

async fn admin() -> laravel::Result<User> {
    User::factory().role(Role::Admin).create().await
}

async fn with(permissions: &[Permission]) -> laravel::Result<User> {
    User::factory().allowed(permissions.iter().copied()).create().await
}

#[laravel::test]
async fn every_screen_requires_its_permission(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let target = User::factory().create().await?;

    for path in [
        "/users".to_owned(),
        "/users/create".to_owned(),
        format!("/users/{}/edit", target.id),
    ] {
        app.get(&path).await.assert_redirect_to("/login");
        app.get(&path).acting_as(&user).await.assert_forbidden();
        app.get(&path).acting_as(&admin().await?).await.assert_ok();
    }

    app.delete(format!("/users/{}", target.id))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.assert_model_exists(&target).await;

    Ok(())
}

#[laravel::test]
async fn the_list_filters_and_hides_superadmins(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let hidden = User::factory().role(Role::Superadmin).create().await?;
    User::factory()
        .state(|user, _| user.name("Grace Hopper"))
        .create()
        .await?;

    app.get("/users?search=grace&role=Usuario")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("users/Index")
        .has_count("users.data", 1)
        .equals("users.data.0.name", "Grace Hopper")
        .equals("users.data.0.can.delete", true);

    app.get("/users").acting_as(&admin).await.assert_dont_see(&hidden.email);
    app.get(format!("/api/v1/users/{}", hidden.id))
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_create_users(app: Application) -> laravel::Result<()> {
    app.post("/users")
        .acting_as(&admin().await?)
        .form([
            ("name", "Ada Lovelace"),
            ("email", "Ada@Example.com"),
            ("password", "clave-segura-1"),
            ("password_confirmation", "clave-segura-1"),
            ("role", "Usuario"),
            ("permissions[]", "users.view"),
        ])
        .await
        .assert_redirect_to("/users");

    let user = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;

    assert_eq!(user.role, Role::User);
    assert_eq!(user.permissions, PermissionSet::from_iter([Permission::UsersView]));

    Ok(())
}

#[laravel::test]
async fn invalid_input_is_explained_in_spanish(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.post("/api/v1/users")
        .acting_as(&admin)
        .json(json!({ "name": "", "email": admin.email, "password": "corta", "role": "Usuario" }))
        .await
        .assert_unprocessable()
        .assert_json_path("error.code", "validation_failed")
        .assert_json_path("error.details.name.0", "El campo nombre es obligatorio.")
        .assert_json_path_where("error.details.email", |errors: Vec<String>| errors.len() == 1)
        .assert_json_path_where("error.details.password", |errors: Vec<String>| !errors.is_empty());

    Ok(())
}

#[laravel::test]
async fn nobody_grants_what_they_do_not_have(app: Application) -> laravel::Result<()> {
    let actor = with(&[Permission::UsersCreate, Permission::UsersView]).await?;

    app.post("/api/v1/users")
        .acting_as(&actor)
        .json(payload("Administrador", &[]))
        .await
        .assert_unprocessable()
        .assert_json_path_where("error.details.role", |errors: Vec<String>| !errors.is_empty());

    app.post("/api/v1/users")
        .acting_as(&actor)
        .json(payload("Usuario", &["users.delete"]))
        .await
        .assert_unprocessable()
        .assert_see("No puedes conceder el permiso «users.delete»");

    app.post("/api/v1/users")
        .acting_as(&admin().await?)
        .json(payload("superadmin", &[]))
        .await
        .assert_unprocessable()
        .assert_json_path_where("error.details.role", |errors: Vec<String>| !errors.is_empty());

    app.post("/api/v1/users")
        .acting_as(&actor)
        .json(payload("Usuario", &["users.view"]))
        .await
        .assert_created()
        .assert_json_path("data.email", "ada@example.com");

    Ok(())
}

#[laravel::test]
async fn nobody_edits_or_deletes_an_account_with_more_privileges(app: Application) -> laravel::Result<()> {
    let actor = with(&[Permission::UsersEdit, Permission::UsersDelete]).await?;

    for target in [admin().await?, User::factory().role(Role::Superadmin).create().await?] {
        let path = format!("/api/v1/users/{}", target.id);

        app.put(&path)
            .acting_as(&actor)
            .json(payload("Usuario", &[]))
            .await
            .assert_forbidden();
        app.delete(&path).acting_as(&actor).await.assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn updating_without_a_password_keeps_the_current_one(app: Application) -> laravel::Result<()> {
    let target = User::factory().create().await?;

    app.put(format!("/users/{}", target.id))
        .acting_as(&admin().await?)
        .form([
            ("name", "Nuevo"),
            ("email", target.email.as_str()),
            ("password", ""),
            ("role", "Administrador"),
        ])
        .await
        .assert_redirect_to("/users");

    let updated = User::find_or_fail(target.id).await?;
    assert_eq!((updated.name.as_str(), updated.role), ("Nuevo", Role::Admin));

    app.post("/login")
        .form([("email", target.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&updated);

    Ok(())
}

#[laravel::test]
async fn admins_delete_others_but_not_themselves(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let target = User::factory().create().await?;

    app.delete(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.delete(format!("/users/{}", target.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");

    app.assert_model_exists(&admin).await;
    app.assert_model_missing(&target).await;

    Ok(())
}

#[laravel::test]
async fn the_api_paginates_with_a_cursor(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    User::factory().count(30).create().await?;

    app.get("/api/v1/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_count_at("data", 25)
        .assert_json_path_where("meta.next_cursor", |cursor: Option<String>| cursor.is_some())
        .assert_json_missing_path("data.0.password");

    Ok(())
}

#[laravel::test]
async fn an_account_is_promoted_from_the_console(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("users:promote {}", user.email))
        .await
        .assert_successful();
    assert_eq!(User::find_or_fail(user.id).await?.role, Role::Superadmin);

    app.command("users:promote nadie@example.com").await.assert_failed();

    Ok(())
}

fn with_invitations() -> Application {
    app::testing::configure().with_env("AUTH_INVITATIONS", "true").create()
}

fn without_invitations() -> Application {
    app::testing::configure().with_env("AUTH_INVITATIONS", "false").create()
}

fn without_api() -> Application {
    app::testing::configure().with_env("API_ENABLED", "false").create()
}

async fn last_activity() -> laravel::Result<Activity> {
    Activity::query().order_by(Activity::id.desc()).first_or_fail().await
}

#[laravel::test]
async fn the_api_answers_with_the_contract_and_nothing_else(app: Application) -> laravel::Result<()> {
    let target = with(&[Permission::UsersView]).await?;

    app.get(format!("/api/v1/users/{}", target.id))
        .acting_as(&admin().await?)
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "data": {
                "id": target.id,
                "name": target.name,
                "email": target.email,
                "roles": ["Usuario"],
                "permissions": ["dashboard.view", "users.view"],
                "created_at": target.created_at.strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string(),
            },
        }));

    Ok(())
}

#[laravel::test]
async fn every_api_route_needs_its_scope_and_the_permission(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let nobody = User::factory().create().await?;
    let target = User::factory().create().await?;
    let one = format!("/api/v1/users/{}", target.id);

    for (method, path, scope) in [
        ("GET", "/api/v1/users", "users.view"),
        ("GET", &one, "users.view"),
        ("POST", "/api/v1/users", "users.create"),
        ("PUT", &one, "users.edit"),
        ("PATCH", &one, "users.edit"),
        ("DELETE", &one, "users.delete"),
    ] {
        let request = || match method {
            "GET" => app.get(path),
            "POST" => app.post(path).json(payload("Usuario", &[])),
            "PUT" => app.put(path).json(payload("Usuario", &[])),
            "PATCH" => app.patch(path).json(payload("Usuario", &[])),
            _ => app.delete(path),
        };

        request()
            .await
            .assert_unauthorized()
            .assert_json_path("error.code", "unauthenticated");
        request()
            .acting_as(&admin)
            .with_scopes(["dashboard.view"])
            .await
            .assert_forbidden();
        request()
            .acting_as(&nobody)
            .with_scopes([scope])
            .await
            .assert_forbidden();
    }
    app.assert_model_exists(&target).await;

    app.patch(&one)
        .acting_as(&admin)
        .with_scopes(["users.edit"])
        .json(payload("Administrador", &[]))
        .await
        .assert_ok()
        .assert_json_path("data.roles", json!(["Administrador"]));
    app.delete(&one)
        .acting_as(&admin)
        .with_scopes(["users.delete"])
        .await
        .assert_no_content();

    Ok(())
}

#[laravel::test(app = without_api)]
async fn without_the_api_there_are_no_routes(app: Application) -> laravel::Result<()> {
    app.get("/api/v1/users")
        .acting_as(&admin().await?)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_pages_keep_the_filters_and_the_offered_size(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    User::factory()
        .count(11)
        .state(|user, _| user.name("Paginada"))
        .create()
        .await?;

    app.get("/users?search=Paginada&sort=name&per_page=10")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 10)
        .equals("users.total", 11)
        .equals("users.per_page", 10)
        .satisfies("users.links.2.url", |url: String| {
            ["search=Paginada", "sort=name", "per_page=10", "page=2"]
                .iter()
                .all(|part| url.contains(part))
        });

    app.get("/users?per_page=1000000")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("users.per_page", 25);

    Ok(())
}

#[laravel::test]
async fn the_table_sorts_by_its_columns(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    for name in ["Beatriz", "Ana"] {
        User::factory()
            .state(move |user, _| user.name(name).email(format!("{name}@tabla.example")))
            .create()
            .await?;
    }

    for (query, first) in [
        ("sort=name&ascending=true", "Ana"),
        ("sort=id&ascending=true", "Beatriz"),
        ("sort=name", "Beatriz"),
    ] {
        app.get(format!("/users?search=tabla.example&{query}"))
            .acting_as(&admin)
            .await
            .assert_inertia()
            .equals("users.data.0.name", first);
    }

    Ok(())
}

#[laravel::test]
async fn every_write_dispatches_its_event(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let events = event::fake()
        .only::<UserCreated>()
        .only::<UserUpdated>()
        .only::<UserDeleted>();

    app.post("/api/v1/users")
        .acting_as(&admin)
        .json(payload("Usuario", &[]))
        .await
        .assert_created();
    events.assert_dispatched_times::<UserCreated>(1);

    let user = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("the user");
    let path = format!("/api/v1/users/{}", user.id);
    app.put(&path)
        .acting_as(&admin)
        .json(payload("Usuario", &[]))
        .await
        .assert_ok();
    events.assert_dispatched_times::<UserUpdated>(1);

    app.delete(&path).acting_as(&admin).await.assert_no_content();
    events.assert_dispatched_where::<UserDeleted>(|event| event.user.id == user.id);

    Ok(())
}

#[laravel::test]
async fn the_audit_keeps_what_changed_and_who_did_it(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    app.post("/users")
        .acting_as(&admin)
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("password", "clave-segura-1"),
            ("password_confirmation", "clave-segura-1"),
            ("role", "Usuario"),
        ])
        .await
        .assert_redirect_to("/users");

    let mut user = User::first_where(User::email.eq("ada@example.com"))
        .await?
        .expect("the user");
    let created = last_activity().await?;
    assert_eq!(
        (created.description.as_str(), created.subject_id),
        ("created", Some(user.id))
    );
    assert_eq!(created.causer_id, Some(admin.id));
    assert_eq!(
        json!(created.attribute_changes),
        json!({ "attributes": {
            "name": "Ada Lovelace", "email": "ada@example.com", "account_status": "active", "role": "Usuario",
            "permissions": [],
        } })
    );

    app.put(format!("/users/{}", user.id))
        .acting_as(&admin)
        .form([
            ("name", "Ada Byron"),
            ("email", "ada@example.com"),
            ("password", "otra-clave-12"),
            ("password_confirmation", "otra-clave-12"),
            ("role", "Administrador"),
        ])
        .await
        .assert_redirect_to("/users");
    let updated = last_activity().await?;
    assert_eq!(updated.description, "updated");
    assert_eq!(
        json!(updated.attribute_changes),
        json!({
            "attributes": { "name": "Ada Byron", "role": "Administrador" },
            "old": { "name": "Ada Lovelace", "role": "Usuario" },
        })
    );

    // Ni lo que no cambia ni la contraseña dejan rastro...
    let before = Activity::query().count().await?;
    user.refresh().await?;
    let name = user.name.clone();
    update!(user { name }).await?;
    update!(user {
        password: "sólo-la-clave-1"
    })
    .await?;
    assert_eq!(Activity::query().count().await?, before);

    app.delete(format!("/users/{}", user.id)).acting_as(&admin).await;
    assert_eq!(last_activity().await?.description, "deleted");

    Ok(())
}

#[laravel::test]
async fn the_audit_keeps_direct_permissions(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = User::factory().create().await?;
    let save = async |permissions: &[&str]| {
        app.put(format!("/users/{}", user.id))
            .acting_as(&admin)
            .json(json!({
                "name": user.name,
                "email": user.email,
                "role": "Usuario",
                "permissions": permissions,
            }))
            .await
            .assert_redirect_to("/users");
    };

    // Conceder y retirar...
    save(&["users.view"]).await;
    let granted = last_activity().await?;
    save(&[]).await;
    let revoked = last_activity().await?;

    assert_eq!(granted.causer_id, Some(admin.id));
    assert_eq!(
        json!(granted.attribute_changes),
        json!({ "attributes": { "permissions": ["users.view"] }, "old": { "permissions": [] } })
    );
    assert_eq!(
        json!(revoked.attribute_changes),
        json!({ "attributes": { "permissions": [] }, "old": { "permissions": ["users.view"] } })
    );

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn an_editor_suspends_and_reactivates_an_account(app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<AccountActivated>();
    let actor = with(&[Permission::UsersEdit]).await?;
    let target = User::factory().status(AccountStatus::Pending).create().await?;
    let path = format!("/users/{}/status", target.id);
    let change = |status: &'static str| app.put(&path).acting_as(&actor).form([("status", status)]);

    app.get(format!("/users/{}/edit", target.id))
        .acting_as(&actor)
        .await
        .assert_inertia()
        .equals("status.value", "pending")
        .equals("status.can_change", true);

    change("active").await.assert_redirect();
    let first = User::find_or_fail(target.id).await?;
    assert_eq!(first.account_status, AccountStatus::Active);
    assert!(first.activated_at.is_some());
    change("active").await.assert_redirect();
    events.assert_dispatched_times::<AccountActivated>(1);

    change("suspended").await.assert_redirect();
    assert_eq!(
        json!(last_activity().await?.attribute_changes)["attributes"],
        json!({ "account_status": "suspended" })
    );

    change("active").await.assert_redirect();
    assert_eq!(User::find_or_fail(target.id).await?.activated_at, first.activated_at);
    events.assert_dispatched_times::<AccountActivated>(2);

    change("pending").await.assert_invalid(&["status"]);

    Ok(())
}

#[laravel::test(app = with_invitations)]
async fn nobody_changes_their_own_status_nor_that_of_someone_above(app: Application) -> laravel::Result<()> {
    let superadmin = User::factory().role(Role::Superadmin).create().await?;
    let editor = with(&[Permission::UsersEdit]).await?;
    let stranger = User::factory().create().await?;

    app.put(format!("/users/{}/status", superadmin.id))
        .acting_as(&superadmin)
        .form([("status", "suspended")])
        .await
        .assert_redirect();
    for (actor, target) in [(&editor, &superadmin), (&stranger, &editor)] {
        app.put(format!("/users/{}/status", target.id))
            .acting_as(actor)
            .form([("status", "suspended")])
            .await
            .assert_forbidden();
    }
    for user in [&superadmin, &editor] {
        assert_eq!(User::find_or_fail(user.id).await?.account_status, AccountStatus::Active);
    }

    app.get(format!("/users/{}/edit", editor.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("status.can_change", false);

    Ok(())
}

#[laravel::test(app = without_invitations)]
async fn without_invitations_there_is_no_status_panel(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let target = User::factory().create().await?;

    app.get(format!("/users/{}/edit", target.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("status", json!(null));
    app.put(format!("/users/{}/status", target.id))
        .acting_as(&admin)
        .form([("status", "suspended")])
        .await
        .assert_not_found();

    Ok(())
}
