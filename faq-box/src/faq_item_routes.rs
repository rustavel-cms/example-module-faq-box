//! Faq Item routes, permissions and menu entry under `admin/faq-items`.
use dev_acl::http::middleware::Can;
use dev_base::supports::dashboard_menu::{DashboardMenu, MenuItem, Permissions};
use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::site::faq_box::http::controllers::faq_item_controller as faq_item;

pub fn web(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.middleware(Can(&["faq_item.index"])).group(|route| {
            route.get("/admin/faq-items", faq_item::index);
            route.post("/admin/faq-items", faq_item::index);
        });
        route.middleware(Can(&["faq_item.create"])).group(|route| {
            route.get("/admin/faq-items/new", faq_item::create);
            route.post("/admin/faq-items/new", faq_item::store);
        });
        route.middleware(Can(&["faq_item.edit"])).group(|route| {
            route.get("/admin/faq-items/{id}", faq_item::edit);
            route.post("/admin/faq-items/{id}", faq_item::update);
            route.put("/admin/faq-items/{id}", faq_item::update);
        });
        route.middleware(Can(&["faq_item.destroy"])).group(|route| {
            route.delete("/admin/faq-items/{id}", faq_item::destroy);
        });
    });
}

/// Permissions, dashboard menu entry and list registration; call from the service provider's `register`.
pub fn register() {
    dev_base::supports::permissions::register(
        "modules",
        "faq-box",
        &[
            ("Faq Item", "faq_item.index", Some("publishing")),
            ("Create", "faq_item.create", Some("faq_item.index")),
            ("Edit", "faq_item.edit", Some("faq_item.index")),
            ("Delete", "faq_item.destroy", Some("faq_item.index")),
        ],
    );
    DashboardMenu::register_item(
        MenuItem::make("cms-modules-faq-items")
            .module("faq-box")
            .priority(5)
            .name("modules/faq-box::faq-box.faq_item_menu")
            .icon("ti ti-box")
            .url("/admin/faq-items")
            .permissions(Permissions::Any(vec!["faq_item.index".to_owned()])),
    );
    crate::site::faq_box::tables::faq_item_table::FaqItemTable::register();
}
