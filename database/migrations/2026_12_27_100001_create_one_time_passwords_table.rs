use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("one_time_passwords", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("password");
            table.string("ip_address");
            table.text("user_agent").nullable();
            table.timestamp("expires_at");
            table.timestamps();

            table.index(["user_id"]);
        })
        .await
}
