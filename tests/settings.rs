use app::config::settings::{EditableSetting, SettingKind, SettingsCatalog};
use app::core::access::{Permission, Role};
use app::core::contracts::settings::{Organization, Settings};
use app::models::{Setting, User};
use ferrum_audit::Activity;
use laravel::testing::prelude::*;
use laravel::time::ExactDuration;
use laravel::validation::InvalidInput;
use laravel::{cache, db};

async fn settings() -> laravel::Result<Inject<dyn Settings>> {
    laravel::resolve::<dyn Settings>().await
}

async fn admin() -> laravel::Result<User> {
    User::factory().role(Role::Admin).create().await
}

async fn stored(key: &str) -> laravel::Result<Option<Setting>> {
    Setting::first_where(Setting::key.eq(key)).await
}

fn named_notaria() -> Application {
    app::testing::configure()
        .with_env("APP_NAME", "Notaría de prueba")
        .create()
}

fn with_typed_settings() -> Application {
    app::testing::configure()
        .with_config(|config, _| {
            config.set(SettingsCatalog {
                cache_ttl: ExactDuration::default(),
                editable: vec![
                    EditableSetting::new("organization.active", "Activa", SettingKind::Bool).default(true),
                    EditableSetting::new("organization.employees", "Empleados", SettingKind::Int),
                ],
            });
        })
        .create()
}

fn without_settings() -> Application {
    app::testing::configure()
        .with_config(|config, _| {
            config.set(SettingsCatalog {
                cache_ttl: ExactDuration::default(),
                editable: vec![],
            });
        })
        .create()
}

#[laravel::test(app = named_notaria)]
async fn without_a_row_the_configured_default_applies_and_reading_writes_nothing() -> laravel::Result<()> {
    let settings = settings().await?;

    assert_eq!(settings.get("organization.name").await?, "Notaría de prueba");
    assert_eq!(
        Settings::all(&*settings).await?["organization.name"],
        "Notaría de prueba"
    );
    assert_eq!(Setting::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = named_notaria)]
async fn a_saved_value_wins_until_it_is_forgotten() -> laravel::Result<()> {
    let settings = settings().await?;
    let actor = admin().await?;

    settings.set("organization.name", json!("Notaría 42"), actor.id).await?;

    assert_eq!(settings.get("organization.name").await?, "Notaría 42");
    assert_eq!(
        stored("organization.name")
            .await?
            .and_then(|setting| setting.changed_by),
        Some(actor.id)
    );

    settings.forget("organization.name", actor.id).await?;

    assert_eq!(settings.get("organization.name").await?, "Notaría de prueba");
    assert!(stored("organization.name").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn every_change_is_audited_without_its_value(_app: Application) -> laravel::Result<()> {
    let settings = settings().await?;
    let actor = admin().await?;

    settings
        .set("organization.phone", json!("5550001111"), actor.id)
        .await?;
    settings.forget("organization.phone", actor.id).await?;

    let log = Activity::query()
        .filter(Activity::log_name.eq("settings"))
        .order_by(Activity::id.asc())
        .get()
        .await?;
    let events: Vec<_> = log.iter().map(|entry| entry.description.as_str()).collect();

    assert_eq!(events, ["settings.updated", "settings.reset"]);

    for entry in &log {
        assert_eq!(entry.log_name.as_deref(), Some("settings"));
        assert_eq!(entry.causer_id, Some(actor.id));
        assert_eq!(entry.properties, Some(json!({ "keys": ["organization.phone"] })));
    }

    Ok(())
}

#[laravel::test]
async fn deleting_the_author_keeps_the_setting(_app: Application) -> laravel::Result<()> {
    let actor = admin().await?;

    settings()
        .await?
        .set("organization.name", json!("Notaría 42"), actor.id)
        .await?;
    actor.delete().await?;

    let setting = stored("organization.name").await?;

    assert_eq!(setting.map(|setting| setting.changed_by), Some(None));

    Ok(())
}

#[laravel::test]
async fn undeclared_keys_are_rejected(_app: Application) -> laravel::Result<()> {
    let settings = settings().await?;
    let actor = admin().await?;

    assert!(settings.get("organization.inventada").await.is_err());
    assert!(
        settings
            .set("organization.inventada", json!("x"), actor.id)
            .await
            .is_err()
    );
    assert!(settings.forget("organization.inventada", actor.id).await.is_err());
    assert_eq!(Setting::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_contract_applies_the_rules_of_each_kind(_app: Application) -> laravel::Result<()> {
    let result = settings()
        .await?
        .set("organization.email", json!("no-es-un-correo"), admin().await?.id)
        .await;

    let error = result.expect_err("the email is invalid");
    let invalid = error.downcast_ref::<InvalidInput>().expect("a validation error");

    assert!(invalid.errors()["organization.email"][0].contains("correo de contacto"));
    assert!(stored("organization.email").await?.is_none());

    Ok(())
}

#[laravel::test(app = with_typed_settings)]
async fn booleans_and_integers_keep_their_type() -> laravel::Result<()> {
    let settings = settings().await?;
    let actor = admin().await?.id;

    settings.set("organization.active", json!(false), actor).await?;
    settings.set("organization.employees", json!("12"), actor).await?;

    assert_eq!(settings.get("organization.active").await?, false);
    assert_eq!(settings.get("organization.employees").await?, 12);
    assert!(
        settings
            .set("organization.active", json!("quizá"), actor)
            .await
            .is_err()
    );
    assert!(settings.set("organization.employees", json!(1.5), actor).await.is_err());

    Ok(())
}

#[laravel::test]
async fn reads_are_cached_and_every_write_invalidates_them(_app: Application) -> laravel::Result<()> {
    let settings = settings().await?;
    let actor = admin().await?.id;

    settings.get("organization.name").await?;
    assert!(cache::has("settings").await?);

    settings.set("organization.name", json!("Notaría 42"), actor).await?;
    assert!(!cache::has("settings").await?);
    assert_eq!(settings.get("organization.name").await?, "Notaría 42");

    settings.forget("organization.name", actor).await?;
    assert!(!cache::has("settings").await?);

    Ok(())
}

#[laravel::test]
async fn a_rolled_back_change_never_reaches_the_cache(_app: Application) -> laravel::Result<()> {
    let settings = settings().await?;
    let actor = admin().await?.id;

    let result: laravel::Result<()> = db::transaction(async |_| {
        settings.set("organization.phone", json!("555"), actor).await?;
        assert_eq!(settings.get("organization.phone").await?, "555");

        Err(laravel::Error::msg("se revierte"))
    })
    .await;

    assert!(result.is_err());
    assert!(settings.get("organization.phone").await?.is_null());

    Ok(())
}

#[laravel::test]
async fn the_organization_is_composed_from_the_settings(_app: Application) -> laravel::Result<()> {
    let settings = settings().await?;
    let actor = admin().await?.id;

    settings.set("organization.name", json!("Notaría 42"), actor).await?;

    let organization = Organization::from_settings(&Settings::all(&*settings).await?);
    assert_eq!(organization.display_name(), "Notaría 42");
    assert_eq!(organization.tax_id, None);

    settings
        .set("organization.legal_name", json!("Notaría 42, S.C."), actor)
        .await?;

    let organization = Organization::from_settings(&Settings::all(&*settings).await?);
    assert_eq!(organization.name, "Notaría 42");
    assert_eq!(organization.display_name(), "Notaría 42, S.C.");

    Ok(())
}

#[laravel::test]
async fn the_screen_requires_its_permission(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let manager = User::factory().allowed([Permission::SettingsManage]).create().await?;
    let values = json!({ "values": { "organization.name": "Secuestrada" } });

    app.get("/settings").await.assert_redirect_to("/login");
    app.get("/settings").acting_as(&user).await.assert_forbidden();
    app.put("/settings")
        .acting_as(&user)
        .json(values)
        .await
        .assert_forbidden();
    app.delete("/settings/organization.name")
        .acting_as(&user)
        .await
        .assert_forbidden();
    assert_eq!(Setting::query().count().await?, 0);

    app.get("/settings")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("settings/Edit")
        .has_count("fields", 7)
        .equals("fields.0.key", "organization.name")
        .equals("fields.0.required", true);

    Ok(())
}

#[laravel::test]
async fn admins_save_every_field_at_once(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.put("/settings")
        .acting_as(&admin)
        .json(json!({ "values": {
            "organization.name": "Notaría 42",
            "organization.email": "contacto@notaria42.test",
            "organization.phone": "",
        } }))
        .await
        .assert_redirect_to("/settings");

    let name = stored("organization.name").await?.expect("the saved name");
    assert_eq!(name.value, Some(json!("Notaría 42")));
    assert_eq!(name.changed_by, Some(admin.id));

    let phone = settings().await?.get("organization.phone").await?;
    assert!(phone.is_null());

    app.get("/dashboard")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("name", "Notaría 42");
    app.get("/login").await.assert_inertia().equals("name", "Notaría 42");

    Ok(())
}

#[laravel::test]
async fn an_invalid_field_saves_nothing(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;

    app.put("/settings")
        .acting_as(&admin)
        .json(json!({ "values": {
            "organization.name": "",
            "organization.email": "esto-no-es-un-correo",
            "organization.tax_id": "XAXX010101000",
        } }))
        .await
        .assert_invalid(&["organization.name", "organization.email"])
        .assert_valid(&["organization.tax_id"]);

    app.put("/settings")
        .acting_as(&admin)
        .json(json!({ "values": { "organization.phone": "555", "organization.inventada": "x" } }))
        .await
        .assert_not_found();

    assert_eq!(Setting::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_field_is_restored_to_its_default(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    settings()
        .await?
        .set("organization.name", json!("Notaría 42"), admin.id)
        .await?;

    app.delete("/settings/organization.inventada")
        .acting_as(&admin)
        .await
        .assert_not_found();
    assert!(stored("organization.name").await?.is_some());

    app.delete("/settings/organization.name")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings");
    assert!(stored("organization.name").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_command_says_where_each_value_comes_from(app: Application) -> laravel::Result<()> {
    app.command("settings:show")
        .await
        .assert_successful()
        .assert_output_contains("organization.name")
        .assert_output_contains("config")
        .assert_output_missing("base de datos");

    settings()
        .await?
        .set("organization.name", json!("Notaría 42"), admin().await?.id)
        .await?;

    app.command("settings:show")
        .await
        .assert_successful()
        .assert_output_contains("Notaría 42")
        .assert_output_contains("base de datos");

    Ok(())
}

#[laravel::test]
async fn the_command_works_before_migrating(app: Application) -> laravel::Result<()> {
    db::query!("DROP TABLE settings").statement().await?;

    app.command("settings:show")
        .await
        .assert_successful()
        .assert_error_output_contains("¿Falta migrar?")
        .assert_output_contains("organization.name");

    Ok(())
}

#[laravel::test(app = without_settings)]
async fn the_command_warns_when_nothing_is_declared(app: Application) {
    app.command("settings:show")
        .await
        .assert_successful()
        .assert_error_output_contains("No hay ningún ajuste declarado");
}
