use app::models::{MxPostalCode, MxState};
use laravel::http::client;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sepomex-sample.txt");
/// Las 20 filas del fixture, menos la repetida.
const SETTLEMENTS: u64 = 19;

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

async fn import(app: &Application) {
    app.command_args(["mx:sepomex:import", FIXTURE])
        .await
        .assert_successful()
        .assert_error_output_contains("19 asentamiento(s), 1 repetido(s), 0 línea(s) saltada(s)");
}

async fn named(settlement: &str) -> laravel::Result<MxPostalCode> {
    MxPostalCode::query()
        .filter(MxPostalCode::settlement.eq(settlement))
        .first_or_fail()
        .await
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
async fn lookups_are_cached_including_the_ones_that_find_nothing(app: Application) -> laravel::Result<()> {
    catalog().await?;

    app.get("/api/v1/mx/postal-codes/01000").await.assert_ok();
    app.get("/api/v1/mx/postal-codes/88888").await.assert_not_found();

    MxPostalCode::query().delete().await?;
    settlement("88888", "Centro", "Colonia").await?;

    app.get("/api/v1/mx/postal-codes/01000")
        .await
        .assert_ok()
        .assert_json_count_at("data.settlements", 3);
    app.get("/api/v1/mx/postal-codes/88888").await.assert_not_found();

    Ok(())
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

#[laravel::test]
async fn the_states_are_seeded_once_with_their_sat_code(app: Application) -> laravel::Result<()> {
    for _ in 0..2 {
        app.command("db:seed mx_states").await.assert_successful();
    }

    let states = MxState::query().order_by(MxState::code.asc()).get().await?;

    assert_eq!(states.len(), 32);
    assert!(states.iter().all(|state| state.code.len() == 2));
    assert_eq!(
        (states[0].code.as_str(), states[0].name.as_str()),
        ("01", "Aguascalientes")
    );
    assert_eq!(states[27].abbreviation, "TAMPS");
    assert_eq!(
        (states[31].code.as_str(), states[31].name.as_str()),
        ("32", "Zacatecas")
    );

    Ok(())
}

#[laravel::test(app = with_mx)]
async fn the_official_file_is_imported_clean(app: Application) -> laravel::Result<()> {
    import(&app).await;

    assert_eq!(MxState::query().count().await?, 32);
    assert_eq!(MxPostalCode::query().count().await?, SETTLEMENTS);

    // ISO-8859-1 a UTF-8, ceros a la izquierda, tipo vacío y ciudad vacía.
    assert_eq!(named("San Ángel").await?.municipality, "Álvaro Obregón");
    assert_eq!(named("Tlacopac").await?.postal_code, "01000");
    assert_eq!(named("Mitras Centro").await?.settlement_type, "Colonia");
    assert_eq!(named("Ojocaliente").await?.city, None);
    assert_eq!(named("Americana").await?.city.as_deref(), Some("Guadalajara"));

    Ok(())
}

#[laravel::test(app = with_mx)]
async fn importing_again_updates_instead_of_duplicating(app: Application) -> laravel::Result<()> {
    import(&app).await;

    let mut americana = named("Americana").await?;
    update!(americana {
        municipality: "Valor viejo"
    })
    .await?;

    import(&app).await;

    assert_eq!(named("Americana").await?.municipality, "Guadalajara");
    assert_eq!(MxPostalCode::query().count().await?, SETTLEMENTS);

    Ok(())
}

#[laravel::test(app = with_mx)]
async fn a_dry_run_writes_nothing(app: Application) -> laravel::Result<()> {
    app.command_args(["mx:sepomex:import", FIXTURE, "--dry-run"])
        .await
        .assert_successful()
        .assert_error_output_contains("19 asentamiento(s)");

    assert_eq!(MxState::query().count().await?, 0);
    assert_eq!(MxPostalCode::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = with_mx)]
async fn a_copy_in_utf8_with_commas_is_also_accepted(app: Application) -> laravel::Result<()> {
    let contents: String = std::fs::read(FIXTURE)?.into_iter().map(char::from).collect();
    let http = client::fake().with("example.test/*", contents.replace('|', ","));

    app.command("mx:sepomex:import --url=https://example.test/copia.csv")
        .await
        .assert_successful();

    http.assert_sent_count(1);
    assert_eq!(MxPostalCode::query().count().await?, SETTLEMENTS);
    assert_eq!(named("San Ángel").await?.postal_code, "01000");

    Ok(())
}

#[laravel::test(app = with_mx)]
async fn a_bad_source_fails_without_touching_the_database(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("example.test/caido.txt", 500)
        .with("example.test/otro.csv", "columna_a,columna_b\n1,2\n")
        .with("example.test/incompleto.csv", "d_codigo,d_asenta\n01000,Centro\n");
    let both = format!("mx:sepomex:import {FIXTURE} --url=https://example.test/caido.txt");

    for (command, message) in [
        ("mx:sepomex:import", "Falta la ruta"),
        ("mx:sepomex:import /no/existe.txt", "No se puede leer /no/existe.txt"),
        (both.as_str(), "no las dos"),
        (
            "mx:sepomex:import --url=https://example.test/caido.txt",
            "La descarga devolvió 500",
        ),
        (
            "mx:sepomex:import --url=https://example.test/otro.csv",
            "falta d_codigo",
        ),
        (
            "mx:sepomex:import --url=https://example.test/incompleto.csv",
            "d_tipo_asenta, d_mnpio, c_estado",
        ),
    ] {
        app.command(command)
            .await
            .assert_failed()
            .assert_error_output_contains(message);
    }

    assert_eq!(MxState::query().count().await?, 0);
    assert_eq!(MxPostalCode::query().count().await?, 0);

    Ok(())
}
