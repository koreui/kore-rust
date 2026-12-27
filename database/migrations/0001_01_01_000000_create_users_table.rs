use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.text("two_factor").nullable();
            table.string("account_status").default("active").index();
            table.timestamp("activated_at").nullable();
            table.string("role").index();
            table.jsonb("permissions").default("[]");
            table.timestamps();
        })
        .await
}
