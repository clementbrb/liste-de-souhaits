use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("conversations", |table| {
            table.id();
            table.foreign_id("gift_id").unique().constrained().cascade_on_delete();
            table.foreign_id("initiator_id").references("users").cascade_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("messages", |table| {
            table.id();
            table.foreign_id("conversation_id").constrained().cascade_on_delete();
            table.foreign_id("sender_id").references("users").cascade_on_delete();
            table.text("body");
            table.timestamp("read_at").nullable();
            table.timestamps();
        })
        .await
}
