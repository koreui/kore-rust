use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invitation_codes", |table| {
            table.id();
            table.string("code").length(32).unique();
            table.string("role");
            table.integer("max_uses").nullable();
            table.integer("uses").default(0);
            table.timestamp("expires_at").nullable();
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.string("note").nullable();
            table.timestamps();
        })
        .await
}
