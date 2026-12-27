use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notifications", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("category");
            table.string("title");
            table.text("body");
            table.text("url").nullable();
            table.jsonb("data");
            table.timestamp("read_at").nullable().index();
            table.timestamps();

            table.index(["user_id", "read_at"]);
            table.index(["user_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("notification_preferences", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("category");
            table.boolean("in_app");
            table.boolean("mail");
            table.boolean("push");
            table.timestamps();

            table.unique(["user_id", "category"]);
        })
        .await
}
