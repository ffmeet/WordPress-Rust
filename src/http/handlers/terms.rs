use super::admin::authorize;
use crate::models::{Term, User};
use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;

pub async fn validate_content(kind: &str, ids: &[u64]) -> laravel::Result<()> {
    laravel::abort_if(
        !["post", "page"].contains(&kind) || ids.len() > 50 || (kind == "page" && !ids.is_empty()),
        422,
    )?;
    for id in ids {
        laravel::abort_if(Term::find(*id).await?.is_none(), 422)?;
    }
    Ok(())
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Term>>> {
    authorize(&user).await?;
    Ok(Json(Term::query().order_by(Term::name).order_by(Term::id).get().await?))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Input {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, max_length(100), regex(r"^[a-z0-9]+(?:-[a-z0-9]+)*$"), unique(Term::slug))]
    slug: String,
    kind: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<Input>,
) -> laravel::Result<Json<Term>> {
    authorize(&user).await?;
    laravel::abort_if(!["category", "tag"].contains(&input.kind.as_str()), 422)?;
    Ok(Json(
        create!(Term {
            name: input.name,
            slug: input.slug,
            kind: input.kind
        })
        .await?,
    ))
}
