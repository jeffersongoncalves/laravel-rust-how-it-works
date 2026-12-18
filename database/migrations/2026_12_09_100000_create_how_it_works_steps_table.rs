use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("how_it_works_steps", |table| {
            table.id();
            table.string("icon").nullable();
            table.json("title");
            table.json("description");
            table.integer("order").unsigned().default(0);
            table.boolean("is_active").default(true).index();
            table.timestamps();
        })
        .await
}
