//! Las dos portadas de Kore Rust. Cómo se reconoce y se aísla a un inquilino lo prueba `kore-tenancy-rust`.

use kore_tenancy::{Domain, Tenant};
use laravel::model::create;
use laravel::testing::prelude::*;

fn enabled() -> Application {
    app::testing::configure()
        .with_envs([
            ("TENANCY_ENABLED", "true"),
            ("TENANCY_CENTRAL_DOMAINS", "localhost,central.test"),
        ])
        .create()
}

async fn acme() -> laravel::Result<Tenant> {
    let tenant = Tenant::factory().create().await?;
    create!(Domain {
        domain: "acme.test",
        tenant_id: tenant.id.clone(),
    })
    .await?;

    Ok(tenant)
}

#[laravel::test(app = enabled)]
async fn each_domain_has_its_own_landing_page(app: Application) -> laravel::Result<()> {
    let tenant = acme().await?;

    app.get("/")
        .header("host", "acme.test")
        .await
        .assert_ok()
        .assert_inertia()
        .component("tenancy/Home")
        .equals("tenant.name", &tenant.name);

    for host in ["localhost", "central.test"] {
        app.get("/")
            .header("host", host)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Welcome");
    }

    // Las pantallas de Kore Rust responden en los dominios conocidos, y en ningún otro...
    app.get("/login").header("host", "acme.test").await.assert_ok();
    for path in ["/", "/login"] {
        app.get(path).header("host", "nadie.test").await.assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn off_every_domain_shows_the_public_landing_page(app: Application) -> laravel::Result<()> {
    acme().await?;

    app.get("/")
        .header("host", "acme.test")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");
    app.command("tenants:create Otra otra.test").await.assert_failed();

    Ok(())
}
