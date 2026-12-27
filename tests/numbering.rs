use std::collections::BTreeMap;

use app::config::numbering::{Numbering, Reset, Series};
use app::core::contracts::numbering::{IssuedNumber, NumberSeries};
use app::core::errors::Conflict;
use app::core::numbered::HasIssuedNumber;
use async_trait::async_trait;
use laravel::db;
use laravel::model::{create, model, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn app_with_series() -> Application {
    app::testing::configure()
        .with_config(|config, _| {
            let never = |prefix, start| Series {
                prefix,
                start,
                reset: Reset::Never,
                ..Series::default()
            };

            config.set(Numbering {
                series: BTreeMap::from([
                    (
                        "receipt",
                        Series {
                            prefix: "REC",
                            ..Series::default()
                        },
                    ),
                    ("invoice", never("FAC", 1)),
                    ("legacy", never("LEG", 1500)),
                    ("big", never("BIG", 1_000_000)),
                    (
                        "ticket",
                        Series {
                            format: "{PREFIX}/{SCOPE}/{YEAR}{MONTH}-{NUMBER:4}-{NUMBER}",
                            ..never("TCK", 1)
                        },
                    ),
                ]),
            });
        })
        .create()
}

async fn series() -> laravel::Result<Inject<dyn NumberSeries>> {
    laravel::resolve::<dyn NumberSeries>().await
}

async fn counters() -> laravel::Result<u64> {
    db::table("number_sequences").count().await
}

fn at(time: &str) -> laravel::Result<Timestamp> {
    Ok(time.parse()?)
}

#[laravel::test(app = app_with_series)]
async fn the_first_number_carries_its_format(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-03-01T10:00:00Z")?);

    let issued = series().await?.next("receipt", None).await?;

    assert_eq!(issued.number, 1);
    assert_eq!(issued.formatted, "REC-2026-000001");
    assert_eq!(issued.series, "receipt");
    assert_eq!(issued.scope, None);
    assert_eq!(issued.issued_at, at("2026-03-01T10:00:00Z")?);

    Ok(())
}

#[laravel::test(app = app_with_series)]
async fn a_yearly_series_restarts_and_a_permanent_one_does_not(app: Application) -> laravel::Result<()> {
    let series = series().await?;

    app.travel_to(at("2026-12-31T23:59:00Z")?);
    assert_eq!(series.next("receipt", None).await?.formatted, "REC-2026-000001");
    assert_eq!(series.next("invoice", None).await?.number, 1);

    app.travel_to(at("2027-01-01T00:01:00Z")?);
    assert_eq!(series.next("receipt", None).await?.formatted, "REC-2027-000001");
    assert_eq!(series.next("invoice", None).await?.number, 2);

    assert_eq!(counters().await?, 3);

    Ok(())
}

#[laravel::test(app = app_with_series)]
async fn each_scope_has_its_own_counter() -> laravel::Result<()> {
    let series = series().await?;

    series.next("receipt", Some("CDMX")).await?;

    assert_eq!(series.next("receipt", Some("CDMX")).await?.number, 2);
    assert_eq!(series.next("receipt", Some("GDL")).await?.number, 1);
    assert_eq!(series.next("receipt", None).await?.number, 1);
    assert_eq!(counters().await?, 3);

    Ok(())
}

#[laravel::test(app = app_with_series)]
async fn formats_replace_every_mark(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-07-09T08:00:00Z")?);
    let series = series().await?;

    assert_eq!(
        series.next("ticket", Some("MX")).await?.formatted,
        "TCK/MX/202607-0001-1"
    );
    assert_eq!(series.next("lo-que-sea", None).await?.formatted, "DOC-2026-000001");
    // Truncar serían dos folios con el mismo texto.
    assert_eq!(series.next("big", None).await?.formatted, "BIG-2026-1000000");

    Ok(())
}

#[laravel::test(app = app_with_series)]
async fn peeking_does_not_consume() -> laravel::Result<()> {
    let series = series().await?;

    assert_eq!(series.peek("receipt", None).await?, 1);
    assert_eq!(series.peek("legacy", None).await?, 1500);
    assert_eq!(counters().await?, 0);

    assert_eq!(series.next("legacy", None).await?.number, 1500);
    assert_eq!(series.next("legacy", None).await?.number, 1501);
    assert_eq!(series.peek("legacy", None).await?, 1502);

    Ok(())
}

/// `refresh_database` mete todo el test en una sola transacción, donde nada compite con nada. Aquí
/// cada emisión tiene su conexión y confirma de verdad, en un esquema aparte que se borra al final.
fn app_with_real_transactions() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_ENV", "testing"), ("CACHE_STORE", "memory")])
        .with_config(|config, _| {
            for connection in config.database.connections.values_mut() {
                *connection = connection.clone().initialize("SET search_path TO numbering_race");
            }
        })
        .create()
}

/// Todas estrenan el contador a la vez y sin scope: dos nulos no deben crear dos filas.
#[laravel::test(app = app_with_real_transactions)]
async fn simultaneous_issues_leave_no_gaps_or_duplicates(app: Application) -> laravel::Result<()> {
    db::query!("DROP SCHEMA IF EXISTS numbering_race CASCADE")
        .statement()
        .await?;
    db::query!("CREATE SCHEMA numbering_race").statement().await?;
    app.command("migrate --force").await.assert_successful();

    let issues: Vec<_> = (0..40)
        .map(|index| {
            laravel::task::spawn(async move {
                let series = series().await?;

                let issue = db::transaction(async |_| {
                    let issued = series.next("receipt", None).await?;
                    // Mantiene abierta la transacción para que las demás tengan que esperar.
                    tokio::time::sleep(std::time::Duration::from_millis(5)).await;

                    // Una de cada cuatro se revierte: su folio lo toma la siguiente.
                    if index % 4 == 0 {
                        return Err(laravel::Error::msg("el documento no se guardó"));
                    }

                    Ok(issued.number)
                });

                Ok::<_, laravel::Error>(issue.await.ok())
            })
        })
        .collect();
    let mut numbers = Vec::with_capacity(issues.len());

    for issue in issues {
        numbers.extend(issue.await??);
    }

    numbers.sort_unstable();
    let counters = counters().await?;
    db::query!("DROP SCHEMA numbering_race CASCADE").statement().await?;

    assert_eq!(numbers, (1..=30).collect::<Vec<u64>>());
    assert_eq!(counters, 1);

    Ok(())
}

#[model]
struct NumberedThing {
    id: u64,
    number: Option<String>,
    number_issued_at: Option<Timestamp>,
}

#[async_trait]
impl HasIssuedNumber for NumberedThing {
    fn number(&self) -> Option<&str> {
        self.number.as_deref()
    }

    async fn save_number(&mut self, issued: &IssuedNumber) -> laravel::Result<()> {
        update!(self {
            number: issued.formatted.clone(),
            number_issued_at: issued.issued_at,
        })
        .await?;

        Ok(())
    }
}

async fn create_things_table() -> laravel::Result<()> {
    db::query!(
        "CREATE TABLE numbered_things (
            id bigint GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY,
            number text UNIQUE,
            number_issued_at timestamptz
        )"
    )
    .statement()
    .await?;

    Ok(())
}

#[laravel::test(app = app_with_series)]
async fn a_document_is_numbered_only_once(app: Application) -> laravel::Result<()> {
    create_things_table().await?;
    app.travel_to(at("2026-03-01T10:00:00Z")?);

    let mut thing = create!(NumberedThing {}).await?;
    assert!(!thing.has_issued_number());

    thing.issue_number("receipt", None).await?;

    let mut thing = NumberedThing::find_or_fail(thing.id).await?;
    assert_eq!(thing.number.as_deref(), Some("REC-2026-000001"));
    assert_eq!(thing.number_issued_at, Some(at("2026-03-01T10:00:00Z")?));

    let error = thing.issue_number("receipt", None).await.expect_err("it has a number");
    assert!(error.downcast_ref::<Conflict>().is_some());
    assert_eq!(series().await?.peek("receipt", None).await?, 2);

    Ok(())
}

#[laravel::test(app = app_with_series)]
async fn the_number_rolls_back_with_its_document() -> laravel::Result<()> {
    create_things_table().await?;

    let result: laravel::Result<()> = db::transaction(async |_| {
        create!(NumberedThing {}).await?.issue_number("receipt", None).await?;

        Err(laravel::Error::msg("algo falló después de emitir"))
    })
    .await;

    assert!(result.is_err());
    assert_eq!(NumberedThing::query().count().await?, 0);
    assert_eq!(counters().await?, 0);

    Ok(())
}
