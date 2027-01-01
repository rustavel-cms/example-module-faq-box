use dev_base::supports::keys::KeyColumns;
use laravel::db::Transaction;

/// Creates the `faq_items` table and its translations table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("faq_items").await? {
        tx.schema()
            .create("faq_items", |table| {
                table.primary_key();
                table.string("name").length(255);
                table.string("status").length(60).default("published");
                table.timestamps();
            })
            .await?;
    }
    if !tx.schema().has_table("faq_items_translations").await? {
        tx.schema()
            .create("faq_items_translations", |table| {
                table.string("lang_code");
                table.key_column("faq_items_id");
                table.string("name").length(255).nullable();
                table.primary(["lang_code", "faq_items_id"]);
            })
            .await?;
    }
    Ok(())
}
