use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gifts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.text("url").nullable();
            table.string("condition").nullable();
            table.string("price").nullable();
            table.tiny_integer("desire_level");
            table.string("status").default("available");
            table.foreign_id("purchased_by").nullable().references("users").null_on_delete();
            table.timestamp("purchased_at").nullable();
            table.timestamp("received_at").nullable();
            table.timestamps();
        })
        .await
}
