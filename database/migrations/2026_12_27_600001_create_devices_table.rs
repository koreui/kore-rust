use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("devices", |table| {
            table.id();
            table.uuid("uuid").unique();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("device_id").length(191);
            table.string("name").nullable();
            table.string("platform").length(20).nullable();
            table.string("app_version").length(32).nullable();
            table.text("push_token").nullable();
            // Sin clave foránea: el token se borra antes de anunciar `ApiTokenRevoked`, y con
            // `null_on_delete` ya no se sabría qué dispositivo revocar...
            table.big_integer("access_token_id").nullable().index();
            table.timestamp("last_seen_at").nullable().index();
            table.timestamp("revoked_at").nullable().index();
            table.timestamps();

            table.unique(["user_id", "device_id"]);
        })
        .await
}
