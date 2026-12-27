use app::config::devices::Devices;
use app::core::client_version::minimum_client_version;
use app::core::contracts::push::PushTokenDirectory;
use app::models::{Device, Platform, User};
use app::modules::auth::events::{ApiTokenIssued, ApiTokenRevoked};
use laravel::auth::PersonalAccessToken;
use laravel::db::{self, col, values};
use laravel::testing::prelude::*;
use serde_json::Value;

const DEVICES: &str = "/api/v1/devices";
const PUSH_TOKEN: &str = "/api/v1/devices/current/push-token";

fn enabled() -> Application {
    app::testing::configure().with_env("DEVICES_ENABLED", "true").create()
}

fn without_api() -> Application {
    app::testing::configure()
        .with_envs([("DEVICES_ENABLED", "true"), ("API_ENABLED", "false")])
        .create()
}

/// Un usuario con un token y el dispositivo que lo usa.
struct Phone {
    user: User,
    token_id: u64,
    bearer: String,
    device: Device,
}

async fn token(user: &User, name: &str) -> laravel::Result<(u64, String)> {
    let token = PersonalAccessToken::create(user, name).await?;

    Ok((token.token().id.unsigned_abs(), token.plain_text().to_owned()))
}

async fn phone() -> laravel::Result<Phone> {
    let user = User::factory().create().await?;
    let (token_id, bearer) = token(&user, "iPhone de Ada").await?;
    let device = Device::factory()
        .for_(Device::user, &user)
        .create()
        .name("iPhone de Ada")
        .app_version("2.4.0")
        .access_token_id(token_id)
        .await?;

    Ok(Phone {
        user,
        token_id,
        bearer,
        device,
    })
}

async fn token_exists(id: u64) -> laravel::Result<bool> {
    let count = db::table("personal_access_tokens")
        .filter(col("id").eq(id.cast_signed()))
        .count()
        .await?;

    Ok(count > 0)
}

fn issued(user: &User, token_id: u64, device_id: Option<&str>) -> ApiTokenIssued {
    ApiTokenIssued {
        user: user.clone(),
        token_id,
        token_name: "iPhone de Ada".into(),
        device_id: device_id.map(Into::into),
        platform: Some("ios".into()),
        app_version: Some("2.4.0".into()),
        replaces: None,
    }
}

fn revoked(user: &User, token_id: Option<u64>) -> ApiTokenRevoked {
    ApiTokenRevoked {
        user: user.clone(),
        token_id,
        reason: "logout".into(),
    }
}

async fn is_revoked(device: &Device) -> laravel::Result<bool> {
    Ok(Device::find_or_fail(device.id).await?.revoked_at.is_some())
}

mod registering {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn a_token_with_a_device_id_registers_it(_app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        issued(&user, 7, Some("ABC-123")).dispatch().await?;

        let device = Device::query().sole().await?;
        assert_eq!((device.user_id, device.device_id.as_str()), (user.id, "ABC-123"));
        assert_eq!(device.name.as_deref(), Some("iPhone de Ada"));
        assert_eq!(device.platform, Some(Platform::Ios));
        assert_eq!(device.app_version.as_deref(), Some("2.4.0"));
        assert_eq!(device.access_token_id, Some(7));
        assert!(device.last_seen_at.is_some() && device.revoked_at.is_none());

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_token_without_a_device_id_registers_nothing(_app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        issued(&user, 7, None).dispatch().await?;
        issued(&user, 8, Some("")).dispatch().await?;

        assert_eq!(Device::query().count().await?, 0);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn logging_in_again_reuses_the_row(_app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        issued(&user, 7, Some("ABC-123")).dispatch().await?;
        let first = Device::query().sole().await?;
        ApiTokenIssued {
            app_version: Some("2.5.0".into()),
            ..issued(&user, 8, Some("ABC-123"))
        }
        .dispatch()
        .await?;

        let device = Device::query().sole().await?;
        assert_eq!(device.uuid, first.uuid);
        assert_eq!(device.app_version.as_deref(), Some("2.5.0"));
        assert_eq!(device.access_token_id, Some(8));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn logging_in_again_revokes_the_previous_token(_app: Application) -> laravel::Result<()> {
        let phone = phone().await?;
        let (token_id, _) = token(&phone.user, "iPhone de Ada").await?;

        issued(&phone.user, token_id, Some(&phone.device.device_id))
            .dispatch()
            .await?;

        assert!(!token_exists(phone.token_id).await?);
        assert!(token_exists(token_id).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn logging_in_again_revives_a_revoked_device(_app: Application) -> laravel::Result<()> {
        let device = Device::factory().revoked(3).create().await?;
        let user = User::find_or_fail(device.user_id).await?;

        issued(&user, 7, Some(&device.device_id)).dispatch().await?;

        assert!(!is_revoked(&device).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_unknown_platform_is_left_empty(_app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        ApiTokenIssued {
            platform: Some("windows-phone".into()),
            ..issued(&user, 7, Some("ABC-123"))
        }
        .dispatch()
        .await?;

        assert_eq!(Device::query().sole().await?.platform, None);

        Ok(())
    }

    fn only_mobile() -> Application {
        app::testing::configure()
            .with_envs([("DEVICES_ENABLED", "true"), ("DEVICES_PLATFORMS", "ios,android")])
            .create()
    }

    #[laravel::test(app = only_mobile)]
    async fn a_platform_outside_the_accepted_ones_is_left_empty(_app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;

        ApiTokenIssued {
            platform: Some("cli".into()),
            ..issued(&user, 7, Some("ABC-123"))
        }
        .dispatch()
        .await?;

        assert_eq!(Device::query().sole().await?.platform, None);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn two_users_on_the_same_phone_are_two_devices(_app: Application) -> laravel::Result<()> {
        for token_id in [7, 8] {
            let user = User::factory().create().await?;
            issued(&user, token_id, Some("MISMO-APARATO")).dispatch().await?;
        }

        assert_eq!(Device::query().count().await?, 2);

        Ok(())
    }
}

mod revoking {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn a_token_id_revokes_only_its_device(_app: Application) -> laravel::Result<()> {
        let phone = phone().await?;
        let other = Device::factory()
            .for_(Device::user, &phone.user)
            .create()
            .access_token_id(9_999_u64)
            .await?;

        revoked(&phone.user, phone.device.access_token_id).dispatch().await?;

        assert!(is_revoked(&phone.device).await?);
        assert!(!is_revoked(&other).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn no_token_id_revokes_every_device_of_the_user(_app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let own = Device::factory().count(3).for_(Device::user, &user).create().await?;
        let foreign = Device::factory().create().await?;

        revoked(&user, None).dispatch().await?;

        for device in &own {
            assert!(is_revoked(device).await?);
        }
        assert!(!is_revoked(&foreign).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_already_revoked_device_keeps_its_date(_app: Application) -> laravel::Result<()> {
        let device = Device::factory().revoked(10).create().await?;
        let device = Device::find_or_fail(device.id).await?;
        let user = User::find_or_fail(device.user_id).await?;

        revoked(&user, None).dispatch().await?;

        assert_eq!(Device::find_or_fail(device.id).await?.revoked_at, device.revoked_at);

        Ok(())
    }
}

/// El recorrido entero por los endpoints de Auth, sin despachar los eventos a mano.
mod session {
    use super::*;

    async fn login(app: &Application, user: &User) -> laravel::Result<String> {
        let response = app
            .post("/api/v1/auth/login")
            .json(json!({
                "email": user.email,
                "password": "password",
                "device_name": "iPhone de Ada",
                "device_id": "ABC-123",
                "platform": "ios",
            }))
            .await;

        bearer(&response.assert_created().text())
    }

    fn bearer(body: &str) -> laravel::Result<String> {
        let body: Value = serde_json::from_str(body)?;

        body["data"]["token"]
            .as_str()
            .map(ToOwned::to_owned)
            .ok_or_else(|| laravel::Error::msg("la respuesta no trae token"))
    }

    #[laravel::test(app = enabled)]
    async fn logging_out_revokes_the_device(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let bearer = login(&app, &user).await?;

        app.get(DEVICES)
            .token(&bearer)
            .await
            .assert_json_path("data.0.current", true);
        app.post("/api/v1/auth/logout").token(&bearer).await.assert_no_content();

        assert!(is_revoked(&Device::query().sole().await?).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_device_survives_a_token_refresh(app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let old = login(&app, &user).await?;

        let response = app.post("/api/v1/auth/refresh").token(&old).await;
        let new = bearer(&response.assert_created().text())?;

        app.get(DEVICES)
            .token(&new)
            .await
            .assert_json_count_at("data", 1)
            .assert_json_path("data.0.current", true)
            .assert_json_path("data.0.revoked_at", Value::Null);
        app.put(PUSH_TOKEN)
            .token(&new)
            .json(json!({ "push_token": "fcm" }))
            .await
            .assert_no_content();

        Ok(())
    }
}

mod endpoints {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn guests_are_rejected(app: Application) {
        app.get(DEVICES)
            .await
            .assert_unauthorized()
            .assert_json_path("error.code", "unauthenticated");
    }

    #[laravel::test(app = enabled)]
    async fn the_list_holds_only_the_users_devices(app: Application) -> laravel::Result<()> {
        let phone = phone().await?;
        let other = Device::factory()
            .for_(Device::user, &phone.user)
            .revoked(1)
            .create()
            .await?;
        Device::factory().count(3).create().await?;

        app.get(DEVICES)
            .token(&phone.bearer)
            .await
            .assert_ok()
            .assert_json_count_at("data", 2)
            .assert_json_path("data.0.uuid", other.uuid.to_string())
            .assert_json_path("data.0.current", false)
            .assert_json_path("data.1.current", true)
            .assert_json_structure(json!({ "meta": ["next_cursor", "prev_cursor", "per_page"] }));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn only_the_contract_fields_are_published(app: Application) -> laravel::Result<()> {
        let mut phone = phone().await?;
        phone.device.update().push_token("token-secretisimo").await?;

        app.get(DEVICES).token(&phone.bearer).await.assert_json_matches(|json| {
            json.first("data", |device| {
                device
                    .equals("uuid", phone.device.uuid.to_string())
                    .equals("name", "iPhone de Ada")
                    .equals("platform", json!({ "value": "ios", "label": "iOS" }))
                    .equals("app_version", "2.4.0")
                    .has("last_seen_at")
                    .equals("revoked_at", Value::Null)
                    .equals("current", true)
            })
            .etc()
        });

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn revoking_a_device_deletes_its_token(app: Application) -> laravel::Result<()> {
        let phone = phone().await?;
        let (tablet_token, _) = token(&phone.user, "iPad").await?;
        let tablet = Device::factory()
            .for_(Device::user, &phone.user)
            .create()
            .access_token_id(tablet_token)
            .await?;

        app.delete(format!("{DEVICES}/{}", tablet.uuid))
            .token(&phone.bearer)
            .await
            .assert_no_content();

        assert!(is_revoked(&tablet).await?);
        assert!(!token_exists(tablet_token).await?);
        assert!(token_exists(phone.token_id).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn revoking_the_current_device_closes_the_session(app: Application) -> laravel::Result<()> {
        let phone = phone().await?;

        app.delete(format!("{DEVICES}/{}", phone.device.uuid))
            .token(&phone.bearer)
            .await
            .assert_no_content();
        app.get(DEVICES)
            .token(&phone.bearer)
            .await
            .assert_unauthorized()
            .assert_json_path("error.code", "unauthenticated");

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_foreign_or_missing_device_is_not_found(app: Application) -> laravel::Result<()> {
        let phone = phone().await?;
        let foreign = Device::factory().create().await?;

        for uuid in [
            foreign.uuid.to_string(),
            "00000000-0000-4000-8000-000000000000".into(),
            "7".into(),
        ] {
            app.delete(format!("{DEVICES}/{uuid}"))
                .token(&phone.bearer)
                .await
                .assert_not_found()
                .assert_json_path("error.code", "not_found");
        }
        assert!(!is_revoked(&foreign).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_push_token_is_stored_only_on_the_current_device(app: Application) -> laravel::Result<()> {
        let phone = phone().await?;
        let other = Device::factory()
            .for_(Device::user, &phone.user)
            .create()
            .push_token("el-de-antes")
            .await?;

        app.put(PUSH_TOKEN)
            .token(&phone.bearer)
            .json(json!({ "push_token": "fcm-token-nuevo" }))
            .await
            .assert_no_content();

        let push_token = async |device: &Device| Device::find_or_fail(device.id).await.map(|device| device.push_token);
        assert_eq!(push_token(&phone.device).await?.as_deref(), Some("fcm-token-nuevo"));
        assert_eq!(push_token(&other).await?.as_deref(), Some("el-de-antes"));

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn the_push_token_is_validated(app: Application) -> laravel::Result<()> {
        let phone = phone().await?;

        for body in [json!({}), json!({ "push_token": "x".repeat(1025) })] {
            app.put(PUSH_TOKEN)
                .token(&phone.bearer)
                .json(body)
                .await
                .assert_unprocessable()
                .assert_json_path("error.code", "validation_failed")
                .assert_json_structure(json!({ "error": { "details": ["push_token"] } }));
        }

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn a_token_without_an_active_device_has_no_push_token(app: Application) -> laravel::Result<()> {
        let mut phone = phone().await?;
        let (_, panel) = token(&phone.user, "token del panel").await?;
        phone.device.update().revoked_at(laravel::now()).await?;

        for bearer in [&panel, &phone.bearer] {
            app.put(PUSH_TOKEN)
                .token(bearer)
                .json(json!({ "push_token": "fcm-token-nuevo" }))
                .await
                .assert_not_found()
                .assert_json_path("error.code", "not_found");
        }
        assert_eq!(Device::find_or_fail(phone.device.id).await?.push_token, None);

        Ok(())
    }
}

mod push_tokens {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn come_from_active_devices_without_repeats(_app: Application) -> laravel::Result<()> {
        let user = User::factory().create().await?;
        let device = || Device::factory().for_(Device::user, &user);

        for token in ["vivo-1", "vivo-2", "vivo-2", ""] {
            device().create().push_token(token).await?;
        }
        device().create().await?;
        device().revoked(0).create().push_token("revocado").await?;
        Device::factory().create().push_token("ajeno").await?;

        let directory = laravel::resolve::<dyn PushTokenDirectory>().await?;
        assert_eq!(directory.tokens_for(user.id).await?, ["vivo-1", "vivo-2"]);

        Ok(())
    }
}

mod cleanup {
    use super::*;

    #[laravel::test(app = enabled)]
    async fn a_dry_run_counts_and_writes_nothing(app: Application) -> laravel::Result<()> {
        let mut phone = phone().await?;
        phone
            .device
            .update()
            .last_seen_at(laravel::now() - (200 * 24).hours())
            .await?;
        let old = Device::factory().revoked(120).create().await?;

        app.command("devices:cleanup --dry-run")
            .await
            .assert_successful()
            .assert_error_output_contains("Simulacro (--dry-run)")
            .assert_error_output_contains("se revocarían 1 dispositivo(s)")
            .assert_error_output_contains("se borrarían 1 token(s) y 1 dispositivo(s)");

        assert!(!is_revoked(&phone.device).await?);
        assert!(old.fresh().await?.is_some());
        assert!(token_exists(phone.token_id).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn abandoned_devices_are_revoked_with_their_tokens(app: Application) -> laravel::Result<()> {
        let mut sold = phone().await?;
        sold.device
            .update()
            .last_seen_at(laravel::now() - (400 * 24).hours())
            .await?;
        let alive = phone().await?;
        let never_back = Device::factory()
            .create()
            .last_seen_at(None::<laravel::time::Timestamp>)
            .created_at(laravel::now() - (200 * 24).hours())
            .await?;

        app.command("devices:cleanup")
            .await
            .assert_successful()
            .assert_error_output_contains("2 revocado(s), 1 token(s) borrado(s), 0 dispositivo(s) purgado(s)");

        // Lo recién revocado no se purga en la misma pasada...
        assert!(is_revoked(&sold.device).await?);
        assert!(!token_exists(sold.token_id).await?);
        assert!(is_revoked(&never_back).await?);
        assert!(!is_revoked(&alive.device).await?);
        assert!(token_exists(alive.token_id).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn devices_revoked_long_ago_are_purged(app: Application) -> laravel::Result<()> {
        let old = Device::factory().revoked(120).create().await?;
        let recent = Device::factory().revoked(10).create().await?;

        app.command("devices:cleanup")
            .await
            .assert_error_output_contains("1 dispositivo(s) purgado(s)");

        assert!(old.fresh().await?.is_none());
        assert!(recent.fresh().await?.is_some());

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn an_expired_token_is_deleted_and_the_device_stays(app: Application) -> laravel::Result<()> {
        let phone = phone().await?;
        db::table("personal_access_tokens")
            .update(values! { expires_at: laravel::now() - 1.hour() })
            .await?;

        app.command("devices:cleanup").await.assert_successful();

        assert!(!token_exists(phone.token_id).await?);
        assert!(!is_revoked(&phone.device).await?);

        Ok(())
    }

    fn short_terms() -> Application {
        app::testing::configure()
            .with_envs([
                ("DEVICES_ENABLED", "true"),
                ("DEVICES_STALE_AFTER_DAYS", "30"),
                ("DEVICES_PRUNE_AFTER_DAYS", "10"),
            ])
            .create()
    }

    #[laravel::test(app = short_terms)]
    async fn the_terms_come_from_the_configuration(app: Application) -> laravel::Result<()> {
        let quiet = Device::factory().last_seen(40).create().await?;
        let old = Device::factory().revoked(11).create().await?;

        app.command("devices:cleanup").await.assert_successful();

        assert!(is_revoked(&quiet).await?);
        assert!(old.fresh().await?.is_none());

        Ok(())
    }
}

mod client_version {
    use super::*;

    fn gate(devices: &'static str, minimum: &'static str) -> Application {
        app::testing::configure()
            .with_envs([("DEVICES_ENABLED", devices), ("DEVICES_MIN_APP_VERSION", minimum)])
            .with_routing(|routing, _| {
                routing.api(|route| {
                    route
                        .get("/_test/version", async || "ok")
                        .middleware(minimum_client_version);
                });
            })
            .create()
    }

    fn from_two() -> Application {
        gate("true", "2.0.0")
    }

    fn with_the_default() -> Application {
        gate("true", "0.0.0")
    }

    fn with_the_module_off() -> Application {
        gate("false", "2.0.0")
    }

    #[laravel::test(app = from_two)]
    async fn supported_and_undeclared_versions_pass(app: Application) {
        app.get("/api/_test/version").await.assert_ok();

        for version in ["  ", "2.0.0", "2.10.0"] {
            app.get("/api/_test/version")
                .header("X-App-Version", version)
                .await
                .assert_ok();
        }
    }

    #[laravel::test(app = from_two)]
    async fn an_old_version_must_upgrade(app: Application) {
        app.get("/api/_test/version")
            .header("X-App-Version", "1.9.9")
            .await
            .assert_status(426)
            .assert_exact_json(json!({
                "error": {
                    "code": "upgrade_required",
                    "message": "Tu versión 1.9.9 ya no está soportada. Actualiza la aplicación a la 2.0.0 o superior para continuar.",
                },
            }));
    }

    #[laravel::test(app = with_the_default)]
    async fn the_default_minimum_blocks_nobody(app: Application) {
        app.get("/api/_test/version")
            .header("X-App-Version", "0.0.1")
            .await
            .assert_ok();
    }

    #[laravel::test(app = with_the_module_off)]
    async fn nobody_is_blocked_with_the_module_off(app: Application) {
        app.get("/api/_test/version")
            .header("X-App-Version", "1.0.0")
            .await
            .assert_ok();
    }
}

mod toggle {
    use super::*;

    #[laravel::test]
    async fn off_hides_everything_but_the_table(app: Application) -> laravel::Result<()> {
        let phone = phone().await?;

        app.get(DEVICES).token(&phone.bearer).await.assert_not_found();
        app.put(PUSH_TOKEN).token(&phone.bearer).await.assert_not_found();
        app.delete(format!("{DEVICES}/{}", phone.device.uuid))
            .token(&phone.bearer)
            .await
            .assert_not_found();
        app.command("devices:cleanup").await.assert_failed();
        app.command("schedule:list")
            .await
            .assert_successful()
            .assert_output_missing("devices:cleanup");
        assert!(laravel::resolve::<dyn PushTokenDirectory>().await.is_err());

        issued(&phone.user, 7, Some("otro")).dispatch().await?;
        revoked(&phone.user, None).dispatch().await?;
        assert_eq!(Device::query().count().await?, 1);
        assert!(!is_revoked(&phone.device).await?);

        Ok(())
    }

    #[laravel::test(app = enabled)]
    async fn on_schedules_the_cleanup(app: Application) {
        app.command("schedule:list")
            .await
            .assert_output_contains("devices:cleanup");
    }

    #[laravel::test(app = without_api)]
    async fn without_the_api_only_the_routes_disappear(app: Application) {
        app.get(DEVICES).await.assert_not_found();
        app.command("devices:cleanup").await.assert_successful();
    }

    #[laravel::test]
    async fn the_defaults_are_consistent(app: Application) {
        let config = app.config().section::<Devices>();

        assert_eq!(config.platforms, Platform::ALL.map(Platform::name));
        assert_eq!(config.min_app_version, "0.0.0");
        // Primero se revoca por silencio y después corre la retención...
        assert!(config.stale_after_days > config.prune_after_days);
    }
}
