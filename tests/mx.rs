use ferrum_mx::{MxPostalCode, MxState};
use laravel::model::create;
use laravel::testing::prelude::*;

fn with_mx() -> Application {
    app::testing::configure().with_env("MX_ENABLED", "true").create()
}

fn without_mx() -> Application {
    app::testing::configure().with_env("MX_ENABLED", "false").create()
}

fn with_mx_but_no_api() -> Application {
    app::testing::configure()
        .with_envs([("MX_ENABLED", "true"), ("API_ENABLED", "false")])
        .create()
}

async fn settlement(postal_code: &str, settlement: &str, kind: &str) -> laravel::Result<MxPostalCode> {
    create!(MxPostalCode {
        postal_code,
        settlement,
        settlement_type: kind,
        municipality: "Álvaro Obregón",
        city: "Ciudad de México",
        state_code: "09",
    })
    .await
}

async fn catalog() -> laravel::Result<()> {
    MxState::seed().await?;
    settlement("01000", "San Ángel", "Colonia").await?;
    settlement("01000", "Axotla", "Pueblo").await?;
    settlement("01000", "Ánimas", "Barrio").await?;

    Ok(())
}

#[laravel::test(app = without_mx)]
async fn turned_off_there_are_tables_but_no_routes_or_command(app: Application) -> laravel::Result<()> {
    catalog().await?;

    for path in [
        "/api/v1/mx/postal-codes/01000",
        "/api/v1/mx/amount-in-words?amount=1",
        "/mx/postal-codes/01000",
    ] {
        app.get(path).await.assert_not_found();
    }

    app.command("list")
        .await
        .assert_output_contains("settings:show")
        .assert_output_missing("mx:sepomex:import");

    Ok(())
}

#[laravel::test(app = with_mx_but_no_api)]
async fn without_the_api_the_form_field_and_the_command_still_work(app: Application) -> laravel::Result<()> {
    catalog().await?;

    app.get("/api/v1/mx/postal-codes/01000").await.assert_not_found();
    app.get("/mx/postal-codes/01000")
        .await
        .assert_ok()
        .assert_json_path("data.postal_code", "01000");
    app.command("list").await.assert_output_contains("mx:sepomex:import");

    Ok(())
}

#[laravel::test(app = with_mx)]
async fn a_postal_code_lists_its_settlements_without_a_session(app: Application) -> laravel::Result<()> {
    catalog().await?;

    app.get("/api/v1/mx/postal-codes/01000")
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "data": {
                "postal_code": "01000",
                "state": { "code": "09", "name": "Ciudad de México" },
                "municipality": "Álvaro Obregón",
                "city": "Ciudad de México",
                "settlements": [
                    { "name": "Ánimas", "type": "Barrio" },
                    { "name": "Axotla", "type": "Pueblo" },
                    { "name": "San Ángel", "type": "Colonia" },
                ],
            },
        }));

    Ok(())
}

#[laravel::test(app = with_mx)]
async fn unknown_and_malformed_codes_are_different_errors(app: Application) {
    app.get("/api/v1/mx/postal-codes/99999")
        .await
        .assert_not_found()
        .assert_json_path("error.code", "not_found")
        .assert_json_missing_path("data");

    for code in ["1000", "abcde", "010000"] {
        app.get(format!("/api/v1/mx/postal-codes/{code}"))
            .await
            .assert_unprocessable()
            .assert_json_path("error.code", "validation_failed")
            .assert_json_path("error.details.postalCode.0", "El código postal son cinco dígitos.");
    }
}

#[laravel::test(app = with_mx)]
async fn clients_revalidate_the_catalog_by_etag(app: Application) -> laravel::Result<()> {
    catalog().await?;
    let path = "/api/v1/mx/postal-codes/01000";

    let response = app.get(path).await;
    response
        .assert_ok()
        .assert_header_contains("cache-control", "private")
        .assert_header_contains("cache-control", "max-age=3600");
    let etag = response.header("etag").expect("an ETag").to_owned();

    let unchanged = app.get(path).header("if-none-match", &etag).await;
    unchanged.assert_status(304);
    assert!(unchanged.bytes().is_empty());

    app.get("/api/v1/mx/postal-codes/99999")
        .await
        .assert_not_found()
        .assert_header_missing("etag");

    Ok(())
}

#[laravel::test(app = with_mx)]
async fn amounts_are_rounded_and_written_in_words(app: Application) {
    app.get("/api/v1/mx/amount-in-words?amount=1234.56")
        .await
        .assert_ok()
        .assert_exact_json(json!({
            "data": {
                "amount": 1234.56,
                "words": "UN MIL DOSCIENTOS TREINTA Y CUATRO PESOS 56/100 M.N.",
            },
        }));

    app.get("/api/v1/mx/amount-in-words?amount=1234.567")
        .await
        .assert_ok()
        .assert_json_path("data.amount", 1234.57)
        .assert_json_path("data.words", "UN MIL DOSCIENTOS TREINTA Y CUATRO PESOS 57/100 M.N.");

    app.get("/api/v1/mx/amount-in-words?amount=1")
        .await
        .assert_json_path("data.words", "UN PESO 00/100 M.N.");
}

#[laravel::test(app = with_mx)]
async fn amounts_out_of_range_are_validation_errors(app: Application) {
    for query in ["", "?amount=", "?amount=mucho", "?amount=1000000000000", "?amount=-1"] {
        app.get(format!("/api/v1/mx/amount-in-words{query}"))
            .await
            .assert_unprocessable()
            .assert_json_path("error.code", "validation_failed")
            .assert_json_path_where("error.details.amount", |errors: Vec<String>| {
                errors[0].contains("importe")
            });
    }
}

/// El seeder es de la librería: sin `seeders.discover("ferrum_mx")` no existiría.
#[laravel::test]
async fn the_states_can_be_seeded_without_the_catalog(app: Application) -> laravel::Result<()> {
    app.command("db:seed mx_states").await.assert_successful();

    assert_eq!(MxState::query().count().await?, 32);

    Ok(())
}
