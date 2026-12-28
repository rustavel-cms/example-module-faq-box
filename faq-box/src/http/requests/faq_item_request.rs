//! Validation for the Faq Item form.

#[laravel::input]
#[validate(anyone)]
pub struct FaqItemRequest {
    #[validate(required, max_length(250))]
    pub name: String,
    #[validate(required, one_of(["published", "draft", "pending"]))]
    pub status: String,
    pub submitter: Option<String>,
}
