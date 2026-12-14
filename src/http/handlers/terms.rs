use super::admin::authorize;
use crate::models::{Post, Term, User};
use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;

pub async fn validate_content(kind: &str, ids: &[u64]) -> laravel::Result<()> {
    laravel::abort_if(
        !["post", "page"].contains(&kind) || ids.len() > 50 || (kind == "page" && !ids.is_empty()),
        422,
    )?;
    for id in ids {
        laravel::abort_if(
            !Term::query()
                .filter(Term::id.eq(*id) & Term::deleted_at.is_null())
                .exists()
                .await?,
            422,
        )?;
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

#[laravel::input]
#[validate(authenticated)]
pub struct Changes {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, max_length(100), regex(r"^[a-z0-9]+(?:-[a-z0-9]+)*$"))]
    slug: String,
    #[validate(min_value(1))]
    version: u64,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    term: Term,
    Valid(input): Valid<Changes>,
) -> laravel::Result<Json<Term>> {
    authorize(&user).await?;
    laravel::abort_if(
        Term::query()
            .filter(Term::slug.eq(&input.slug) & Term::id.ne(term.id))
            .exists()
            .await?,
        409,
    )?;
    let affected = update!(Term::query().filter(Term::id.eq(term.id) & Term::version.eq(input.version) & Term::deleted_at.is_null()) {
        name: input.name, slug: input.slug, version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Term::find_or_fail(term.id).await?))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Version {
    #[validate(min_value(1))]
    version: u64,
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    term: Term,
    Valid(input): Valid<Version>,
) -> laravel::Result<Json<Term>> {
    authorize(&user).await?;
    laravel::db::transaction(async |_| {
        if Post::query().filter(Post::term_ids.json_contains(term.id)).exists().await? {
            laravel::validation::invalid!(term => "该条目仍被内容使用（含内容回收站），请先解除关联。");
        }
        let affected = update!(Term::query().filter(Term::id.eq(term.id) & Term::version.eq(input.version) & Term::deleted_at.is_null()) {
            deleted_at: laravel::now(), version += 1
        }).await?;
        laravel::abort_if(affected == 0, 409)
    }).await?;
    Ok(Json(Term::find_or_fail(term.id).await?))
}

pub async fn restore(
    Authenticated(user): Authenticated<User>,
    term: Term,
    Valid(input): Valid<Version>,
) -> laravel::Result<Json<Term>> {
    authorize(&user).await?;
    let affected = update!(Term::query().filter(Term::id.eq(term.id) & Term::version.eq(input.version) & Term::deleted_at.is_not_null()) {
        deleted_at: None::<laravel::time::Timestamp>, version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Term::find_or_fail(term.id).await?))
}
