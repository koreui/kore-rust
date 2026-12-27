use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("key").unique();
            // Una fila con null («guardado y vacío») tapa el valor por defecto; sin fila, manda él.
            table.json("value").nullable();
            table
                .foreign_id("changed_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.timestamps();
        })
        .await
}
