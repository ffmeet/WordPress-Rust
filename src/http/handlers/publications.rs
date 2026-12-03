use super::admin::authorize;
use crate::models::{Post, User};
use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

#[laravel::input]
#[validate(authenticated)]
pub struct Input {
    version: u64,
    status: String,
    published_at: Option<Timestamp>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    post: Post,
    Valid(input): Valid<Input>,
) -> laravel::Result<Json<Post>> {
    authorize(&user).await?;
    laravel::abort_if(
        !["draft", "pending", "private", "published", "scheduled"].contains(&input.status.as_str()),
        422,
    )?;
    let (workflow, date) = match input.status.as_str() {
        "scheduled" => {
            let Some(date) = input.published_at else {
                laravel::abort_if(true, 422)?;
                unreachable!()
            };
            laravel::abort_if(date <= laravel::now().into(), 422)?;
            ("published", Some(date))
        }
        "published" => ("published", Some(laravel::now().into())),
        "pending" => ("pending", None),
        "private" => ("private", None),
        _ => ("draft", None),
    };
    let affected = update!(Post::query().filter(Post::id.eq(post.id) & Post::version.eq(input.version) & Post::deleted_at.is_null()) {
        workflow: workflow, published_at: date, version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Post::find_or_fail(post.id).await?))
}
