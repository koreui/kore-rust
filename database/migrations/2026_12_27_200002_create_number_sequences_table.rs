use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("number_sequences", |table| {
            table.id();
            table.string("series");
            table.string("scope").nullable();
            table.string("period").nullable();
            table.big_integer("last_number");
            table.timestamps();
        })
        .await?;

    // Sin NULLS NOT DISTINCT, dos contadores globales (scope y period nulos) no chocarían y dos
    // primeras emisiones simultáneas repetirían folio.
    tx.query(
        "CREATE UNIQUE INDEX number_sequences_series_scope_period_unique \
         ON number_sequences (series, scope, period) NULLS NOT DISTINCT",
    )
    .statement()
    .await?;

    Ok(())
}
