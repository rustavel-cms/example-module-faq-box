//! Faq Item create and edit form.
use dev_base::forms::{AdminFormLayout, FormField, FormView, MetaSelect, SubmitAction};
use dev_base::i18n::trans;

use crate::site::faq_box::models::faq_item::FaqItem;

pub fn build(row: Option<&FaqItem>) -> FormView {
    let t = |key: &str| trans(key, &[]);
    let id = row.map(|r| r.id);
    let mut name = FormField::text("name").label(t("core/base::forms.name")).placeholder(t("core/base::forms.name_placeholder")).required().attr("data-counter", "250");
    if let Some(r) = row {
        name = name.value(r.name.clone());
    }
    let mut form = FormView {
        id: FormView::id_from_class("Dev\\FaqBox\\Forms\\FaqItemForm"),
        url: match id {
            Some(id) => laravel::url::to(&format!("/admin/faq-items/{id}")),
            None => laravel::url::to("/admin/faq-items/new"),
        },
        classes: "js-base-form dirty-check".to_owned(),
        method_override: id.map(|_| "PUT".to_owned()),
        ..FormView::default()
    }
    .add(name);
    form.admin = Some(AdminFormLayout {
        publish_title: t("core/base::forms.publish"),
        actions: vec![
            SubmitAction { label: t("core/base::forms.save_and_continue"), icon: "ti ti-device-floppy".to_owned(), value: "apply".to_owned(), primary: true },
            SubmitAction { label: t("core/base::forms.save"), icon: "ti ti-transfer-in".to_owned(), value: "save".to_owned(), primary: false },
        ],
        metaboxes: vec![MetaSelect {
            name: "status".to_owned(),
            id: "status".to_owned(),
            label: t("core/base::tables.status"),
            placeholder: String::new(),
            options: ["published", "draft", "pending"].iter().map(|s| ((*s).to_owned(), t(&format!("core/base::enums.statuses.{s}")))).collect(),
            selected: row.map(|r| r.status.clone()),
            required: true,
        }],
        cards: vec![],
        side_boxes: vec![],
        extra_actions: vec![],
    });
    form
}
