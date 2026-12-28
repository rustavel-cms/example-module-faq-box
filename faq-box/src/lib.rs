//! FaqBox module (`crate::site::faq_box`).
pub mod models;
pub mod http;
pub mod forms;
pub mod tables;
pub mod faq_item_routes;
use laravel::config::Env;
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use dev_base::traits::LoadAndPublishDataTrait;

pub struct FaqBoxServiceProvider;

impl ServiceProvider for FaqBoxServiceProvider {
    fn config(&self, _config: &mut laravel::config::Config, _env: &Env) {}

    fn register(&self, app: &mut Registrar) {
        LoadAndPublishDataTrait::new(app).set_namespace("modules/faq-box").load_views(laravel::embed!("modules/faq-box/resources/views"))
            .load_routes(crate::site::faq_box::faq_item_routes::web)
            .load_migrations(crate::site::faq_box::migrations());
        dev_base::i18n::register("modules/faq-box", "en", "faq-box", include_str!("../resources/lang/en/faq-box.json"));
        crate::site::faq_box::faq_item_routes::register();
    }
}
laravel::db::migrations!(fn migrations = "modules/faq-box/database/migrations");
