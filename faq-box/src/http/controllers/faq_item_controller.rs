//! Faq Item admin handlers.
use dev_acl::http::controllers::admin_user;
use dev_acl::models::User;
use dev_base::events::{CreatedContentEvent, DeletedContentEvent, UpdatedContentEvent};
use dev_base::i18n::trans;
use dev_base::supports::keys::{Key, KeyedInsert};
use dev_base::views::{Breadcrumb, Page};
use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::http::{Json, Redirect, Request, Response};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;
use serde_json::{Value, json};

use crate::site::faq_box::forms::faq_item_form;
use crate::site::faq_box::http::requests::faq_item_request::FaqItemRequest;
use crate::site::faq_box::models::faq_item::{CLASS as MODEL, FaqItem};
use crate::site::faq_box::tables::faq_item_table::FaqItemTable;

fn breadcrumbs(last: Option<String>) -> Vec<Breadcrumb> {
    let menu = trans("modules/faq-box::faq-box.faq_item_menu", &[]);
    let mut list = vec![Breadcrumb { title: trans("core/base::layouts.dashboard", &[]), url: Some(laravel::url::to("/admin")) }];
    match last {
        Some(title) => {
            list.push(Breadcrumb { title: menu, url: Some(laravel::url::to("/admin/faq-items")) });
            list.push(Breadcrumb { title, url: None });
        }
        None => list.push(Breadcrumb { title: menu, url: None }),
    }
    list
}

pub async fn index(user: Authenticated<User>, request: Request) -> laravel::Result<Response> {
    if request.method() == laravel::http::Method::POST || request.header("x-requested-with").is_some() {
        let input = dev_table::data::input(&request)?;
        let (can_edit, can_destroy) = (user.has_permission("faq_item.edit").await?, user.has_permission("faq_item.destroy").await?);
        return Ok(Json(FaqItemTable::data(&input, can_edit, can_destroy).await?).into_response());
    }
    let title = trans("modules/faq-box::faq-box.faq_item_menu", &[]);
    let table = FaqItemTable::definition(&laravel::url::to("/admin/faq-items"));
    let mut page = Page::new(&title).admin(admin_user(&user).await?, breadcrumbs(None), &request.full_url());
    dev_table::Table::assets(&mut page.assets);
    Ok(page.view("core/table::table", json!({ "table": table.view_data() })).into_response())
}

async fn form_page(actor: &User, request: &Request, title: String, row: Option<FaqItem>) -> laravel::Result<View> {
    let id = row.as_ref().map(|r| r.id);
    let form = faq_item_form::build(row.as_ref());
    let extra = dev_base::supports::form_boxes::collect(MODEL, id, actor.id).await?;
    let mut form = form;
    if let Some(admin) = form.admin.as_mut() {
        admin.cards = extra.iter().map(|b| dev_base::forms::FormCard { raw: true, title: String::new(), actions_include: None, body_include: b.view.to_owned() }).collect();
    }
    let mut page = Page::new(&title).admin(admin_user(actor).await?, breadcrumbs(Some(title.clone())), &request.full_url());
    form.load_assets(&mut page.assets);
    for b in &extra {
        for style in b.styles {
            page.assets.add_styles_directly(style);
        }
        for script in b.scripts {
            page.assets.add_scripts_directly(script, "footer");
        }
    }
    let mut context = json!({ "form": form });
    // Runs the `modify_form` hooks and places the boxes of other modules.
    dev_base::supports::form_boxes::apply(&mut context, extra);
    Ok(page.view("core/base::forms.admin-page", context))
}

pub async fn create(user: Authenticated<User>, request: Request) -> laravel::Result<View> {
    form_page(&user, &request, trans("modules/faq-box::faq-box.faq_item_create", &[]), None).await
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<Key>, request: Request) -> laravel::Result<View> {
    let row: FaqItem = db::table("faq_items").filter(col("id").eq(id)).first().await?.or_abort(404)?;
    let name = dev_base::supports::form_boxes::record_name(MODEL, id, &row.name).await;
    let title = trans("core/base::forms.edit_item", &[("name", name.as_str())]);
    form_page(&user, &request, title, Some(row)).await
}

fn after_save(submitter: Option<&str>, id: Key, message: &str) -> Redirect {
    let to = if submitter == Some("apply") { laravel::url::to(&format!("/admin/faq-items/{id}")) } else { laravel::url::to("/admin/faq-items") };
    Redirect::to(&to).with("success_msg", trans(message, &[]))
}

pub async fn store(actor: Authenticated<User>, valid: ValidRequest<FaqItemRequest>) -> laravel::Result<Redirect> {
    let (mut input, request) = valid.into_parts();
    let mut raw: Value = request.parse()?;
    dev_base::supports::safe_content::clean_body(&mut raw);
    dev_base::supports::safe_content::clean_in_place(&mut input.name);
    let id = db::table("faq_items")
        .insert_keyed(db::values! { name: input.name, status: input.status, created_at: laravel::now(), updated_at: laravel::now() })
        .await?;
    laravel::event::dispatch(CreatedContentEvent { screen: "faq_item".to_owned(), input: raw, data: Some(json!({ "class": MODEL, "id": id })), actor_id: Some(actor.id) }).await?;
    Ok(after_save(input.submitter.as_deref(), id, "core/base::notices.create_success_message"))
}

pub async fn update(actor: Authenticated<User>, Params(id): Params<Key>, valid: ValidRequest<FaqItemRequest>) -> laravel::Result<Redirect> {
    let (mut input, request) = valid.into_parts();
    let mut raw: Value = request.parse()?;
    dev_base::supports::safe_content::clean_body(&mut raw);
    dev_base::supports::safe_content::clean_in_place(&mut input.name);
    if db::table("faq_items").filter(col("id").eq(id)).count().await? == 0 {
        return Err(laravel::abort(404));
    }
    db::table("faq_items").filter(col("id").eq(id)).update(db::values! { name: input.name, status: input.status, updated_at: laravel::now() }).await?;
    laravel::event::dispatch(UpdatedContentEvent { screen: "faq_item".to_owned(), input: raw, data: Some(json!({ "class": MODEL, "id": id })), actor_id: Some(actor.id) }).await?;
    Ok(after_save(input.submitter.as_deref(), id, "core/base::notices.update_success_message"))
}

pub async fn destroy(actor: Authenticated<User>, Params(id): Params<Key>) -> laravel::Result<Json<Value>> {
    if db::table("faq_items").filter(col("id").eq(id)).count().await? == 0 {
        return Err(laravel::abort(404));
    }
    db::table("faq_items").filter(col("id").eq(id)).delete().await?;
    crate::site::faq_box::models::faq_item::delete_translations(&[id]).await?;
    laravel::event::dispatch(DeletedContentEvent { screen: "faq_item".to_owned(), input: Value::Null, data: Some(json!({ "class": MODEL, "id": id })), actor_id: Some(actor.id) }).await?;
    Ok(Json(json!({ "error": false, "data": Value::Null, "message": trans("core/base::notices.delete_success_message", &[]) })))
}
