use app::core::tenancy::tenant_id;
use app::models::{Domain, Tenant};
use laravel::model::create;
use laravel::testing::prelude::*;

fn enabled() -> Application {
    app::testing::configure()
        .with_envs([
            ("TENANCY_ENABLED", "true"),
            ("TENANCY_CENTRAL_DOMAINS", "localhost,central.test"),
        ])
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/_test/tenant", async || {
                    tenant_id().unwrap_or_else(|| "central".into())
                });
            });
        })
        .create()
}

fn in_a_temporary_folder() -> Application {
    let folder = std::env::temp_dir().join(format!("ferrum-tenancy-{}", std::process::id()));

    app::testing::configure()
        .with_env("APP_BASE_PATH", folder.to_string_lossy())
        .create()
}

async fn tenant_at(domain: &str) -> laravel::Result<Tenant> {
    let tenant = Tenant::factory().create().await?;
    create!(Domain {
        domain,
        tenant_id: tenant.id.clone(),
    })
    .await?;

    Ok(tenant)
}

#[laravel::test(app = enabled)]
async fn the_domain_decides_the_tenant(app: Application) -> laravel::Result<()> {
    let acme = tenant_at("acme.test").await?;
    let globex = tenant_at("shop.globex.example").await?;

    for (host, tenant) in [("acme.test", &acme), ("SHOP.globex.example:8443", &globex)] {
        app.get("/")
            .header("host", host)
            .await
            .assert_ok()
            .assert_inertia()
            .component("tenancy/Home")
            .equals("tenant.name", &tenant.name);
        app.get("/_test/tenant")
            .header("host", host)
            .await
            .assert_see(&tenant.id);
    }

    Ok(())
}

#[laravel::test(app = enabled)]
async fn central_domains_have_no_tenant(app: Application) {
    for host in ["localhost", "central.test"] {
        app.get("/")
            .header("host", host)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Welcome");
        app.get("/_test/tenant")
            .header("host", host)
            .await
            .assert_see("central");
    }
}

#[laravel::test(app = enabled)]
async fn an_unknown_domain_is_not_found(app: Application) {
    for path in ["/", "/login", "/_test/tenant"] {
        app.get(path).header("host", "nadie.test").await.assert_not_found();
    }
}

#[laravel::test(app = enabled)]
async fn tenants_are_created_from_the_console(app: Application) -> laravel::Result<()> {
    app.command("tenants:create Acme ACME.test --id=acme --plan=pro")
        .await
        .assert_successful();

    let tenant = Tenant::find_or_fail("acme".to_owned()).await?;
    assert_eq!((tenant.name.as_str(), tenant.plan.as_deref()), ("Acme", Some("pro")));
    app.get("/").header("host", "acme.test").await.assert_ok();

    for arguments in [
        "Otra acme.test",
        "Otra otra.test --id=acme",
        "Otra central.test",
        "Otra https://otra.test",
        "Otra otra.test --id=../otra",
    ] {
        app.command(&format!("tenants:create {arguments}"))
            .await
            .assert_failed();
    }

    assert_eq!(Tenant::query().count().await?, 1);
    assert_eq!(Domain::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn off_ignores_the_domain(app: Application) -> laravel::Result<()> {
    tenant_at("acme.test").await?;

    app.get("/")
        .header("host", "acme.test")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");
    app.command("tenants:create Otra otra.test").await.assert_failed();

    Ok(())
}

#[laravel::test(app = in_a_temporary_folder)]
async fn enabling_works_with_the_module_off(app: Application) -> laravel::Result<()> {
    let folder = app.config().app.base_path.clone();
    std::fs::create_dir_all(&folder)?;

    app.command("tenancy:enable").await.assert_failed();

    std::fs::write(folder.join(".env"), "APP_NAME=Ferrum\nTENANCY_ENABLED=false\n")?;
    app.command("tenancy:enable").await.assert_successful();
    let content = std::fs::read_to_string(folder.join(".env"))?;
    std::fs::remove_dir_all(&folder)?;

    assert_eq!(content, "APP_NAME=Ferrum\nTENANCY_ENABLED=true\n");

    Ok(())
}
