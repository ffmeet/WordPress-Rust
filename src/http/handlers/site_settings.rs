use crate::models::{Site, User};
use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Site>> {
    super::users::owner(&user).await?;
    Ok(Json(Site::find_or_fail(1).await?))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Settings {
    #[validate(required, max_length(200))]
    title: String,
    #[validate(max_length(1000))]
    description: Option<String>,
    default_comments: bool,
    #[validate(min_value(1))]
    version: u64,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<Settings>,
) -> laravel::Result<Json<Site>> {
    super::users::owner(&user).await?;
    let affected = update!(Site::query().filter(Site::id.eq(1_u64) & Site::version.eq(input.version)) {
        title: input.title, description: input.description.unwrap_or_default(), default_comments: input.default_comments, version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Site::find_or_fail(1).await?))
}

pub async fn public() -> laravel::Result<Json<serde_json::Value>> {
    let site = Site::find_or_fail(1).await?;
    Ok(Json(
        serde_json::json!({"title":site.title,"description":site.description}),
    ))
}
