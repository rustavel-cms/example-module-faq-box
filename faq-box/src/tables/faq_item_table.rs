//! Faq Item list.
use dev_base::i18n::trans;
use dev_table::data::{self, Action, DataTableInput};
use dev_table::table::icon;
use dev_table::{BulkAction, Button, Column, FilterColumn, Table};
use laravel::db::{self, col};
use serde_json::{Value, json};

use crate::site::faq_box::models::faq_item::{CLASS as MODEL, FaqItem};

pub struct FaqItemTable;

impl FaqItemTable {
    pub const CLASS: &'static str = "Dev\\FaqBox\\Tables\\FaqItemTable";

    fn statuses() -> Vec<(&'static str, String)> {
        ["published", "draft", "pending"].into_iter().map(|s| (s, trans(&format!("core/base::enums.statuses.{s}"), &[]))).collect()
    }

    pub fn definition(ajax_url: &str) -> Table {
        let mut table = Table::new(Self::CLASS);
        table.ajax_url = ajax_url.to_owned();
        table.current_url = ajax_url.to_owned();
        let t = |key: &str| trans(key, &[]);
        table.columns = vec![
            Column::checkbox(),
            Column::make("id").title(&t("core/base::tables.id")).class_name("text-center no-column-visibility").width(20),
            Column::make("name").title(&t("core/base::tables.name")).class_name("text-start"),
            Column::make("created_at").title(&t("core/base::tables.created_at")).width(100).date(),
            Column::make("status").title(&t("core/base::tables.status")).class_name("text-center").width(100),
            Column::operations(&t("core/base::tables.operations")),
        ];
        let name = FilterColumn { key: "name".to_owned(), title: t("core/base::tables.name"), kind: "text".to_owned(), choices: vec![] };
        let status = FilterColumn {
            key: "status".to_owned(),
            title: t("core/base::tables.status"),
            kind: "select".to_owned(),
            choices: Self::statuses().into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
        };
        let created = FilterColumn { key: "created_at".to_owned(), title: t("core/base::tables.created_at"), kind: "datePicker".to_owned(), choices: vec![] };
        table.filters = vec![name.clone(), status.clone(), created.clone()];
        table.bulk_changes = vec![name, status, created];
        table.bulk_actions = vec![BulkAction {
            label: t("core/base::tables.delete"),
            url: laravel::url::to("/admin/_/lists/actions"),
            method: "POST".to_owned(),
            table_target: Self::CLASS.to_owned(),
            target: "Dev\\Table\\BulkActions\\DeleteBulkAction".to_owned(),
            confirmation_title: t("core/table::table.confirm_bulk_action"),
            confirmation_message: t("core/table::table.confirm_bulk_message"),
            confirmation_button: t("core/base::tables.delete"),
            confirmation_cancel_button: t("core/base::tables.cancel"),
        }];
        table.buttons = vec![Button {
            class_name: "action-item btn-primary ".to_owned(),
            text: format!("<span\n    data-action=\"create\"\n    data-href=\"{}\"\n>\n            {}\n        {}\n</span>\n", laravel::url::to("/admin/faq-items/new"), icon("ti ti-plus"), t("core/base::forms.create")),
        }];
        table
    }

    pub fn register() {
        dev_table::registry::register(
            Self::CLASS,
            dev_table::registry::TableEntry {
                definition: || Self::definition(&laravel::url::to("/admin/faq-items")),
                destroy_permission: Some("faq_item.destroy"),
                edit_permission: Some("faq_item.edit"),
                delete: |ids| {
                    Box::pin(async move {
                        db::table("faq_items").filter(col("id").is_in(ids.clone())).delete().await?;
                        crate::site::faq_box::models::faq_item::delete_translations(&ids).await?;
                        dev_base::events::DeletedContentEvent::dispatch_many("faq_item", MODEL, &ids).await?;
                        Ok(())
                    })
                },
                save_bulk_change: |ids, key, value| {
                    Box::pin(async move {
                        match key.as_str() {
                            "name" | "status" | "created_at" => {
                                db::table("faq_items").filter(col("id").is_in(ids)).update(db::Values::new().set(key.as_str(), value)).await?;
                                Ok(())
                            }
                            _ => Err(laravel::Error::msg(trans("core/table::table.something_went_wrong", &[]))),
                        }
                    })
                },
            },
        );
    }

    pub async fn data(input: &DataTableInput, can_edit: bool, can_destroy: bool) -> laravel::Result<Value> {
        let mut query = db::table("faq_items");
        for f in input.filters() {
            let column = match f.column.as_str() {
                "name" | "status" | "created_at" => f.column.as_str(),
                _ => continue,
            };
            query = query.filter(match f.operator.as_str() {
                "<" => col(column).lt(f.value.as_str()),
                ">" => col(column).gt(f.value.as_str()),
                "like" => col(column).contains(f.value.as_str()),
                _ => col(column).eq(f.value.as_str()),
            });
        }
        let (total, filtered, query) = data::paginate("faq_items", query, input, &["name"], &["id", "name", "created_at", "status"], ("id", true)).await?;
        let items: Vec<FaqItem> = query.select(["id", "name", "created_at", "status"]).get().await?;
        let rows = items.iter().map(|r| Self::row(r, can_edit, can_destroy)).collect();
        Ok(data::response(input.draw, total, filtered, rows))
    }

    fn row(item: &FaqItem, can_edit: bool, can_destroy: bool) -> Value {
        let t = |key: &str| trans(key, &[]);
        let edit_url = laravel::url::to(&format!("/admin/faq-items/{}", item.id));
        let all = [
            Action { href: edit_url.clone(), label: t("core/table::table.edit_entry"), icon: "ti ti-edit".into(), color: "primary".into(), method: None, confirm: false },
            Action {
                href: laravel::url::to(&format!("/admin/faq-items/{}", item.id)),
                label: t("core/table::table.delete_entry"),
                icon: "ti ti-trash".into(),
                color: "danger".into(),
                method: Some("DELETE".into()),
                confirm: true,
            },
        ];
        let actions: Vec<Action> = all.into_iter().zip([can_edit, can_destroy]).filter_map(|(a, ok)| ok.then_some(a)).collect();
        let (label, color) = match item.status.as_str() {
            "published" => (t("core/base::enums.statuses.published"), "success"),
            "draft" => (t("core/base::enums.statuses.draft"), "secondary"),
            _ => (t("core/base::enums.statuses.pending"), "warning"),
        };
        json!({
            "id": item.id.to_string(),
            "name": format!("<a href=\"{edit_url}\" title=\"{0}\">{0}</a>", data::escape(&item.name)),
            "created_at": item.created_at.map(|t| dev_base::helpers::base_helper::local(t).strftime("%Y-%m-%d").to_string()),
            "status": data::status_badge(&item.status, &label, color),
            "row_actions": data::row_actions(&actions),
            "checkbox": data::checkbox_cell(item.id),
        })
    }
}
