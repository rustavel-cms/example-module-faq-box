//! `faq_items` row.
use dev_base::supports::keys::Key;
use laravel::db;

pub const CLASS: &str = "Dev\\FaqBox\\Models\\FaqItem";

/// Removes the translations of deleted rows; the table may not exist when no translation module is on.
pub async fn delete_translations(ids: &[Key]) -> laravel::Result<()> {
    if let Err(error) = db::table("faq_items_translations").filter(db::col("faq_items_id").is_in(ids.to_vec())).delete().await {
        tracing::debug!(%error, "no translations removed");
    }
    Ok(())
}

#[derive(db::FromRow)]
pub struct FaqItem {
    pub id: Key,
    pub name: String,
    pub status: String,
    pub created_at: Option<laravel::time::Timestamp>,
}
