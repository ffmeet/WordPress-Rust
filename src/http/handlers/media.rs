use super::admin::authorize;
use crate::models::{Media, User};
use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;

#[laravel::query]
pub struct Filters {
    #[default = 1]
    #[validate(min_value(1), max_value(1000000))]
    page: u32,
    #[validate(max_length(200))]
    search: Option<String>,
    status: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Json<serde_json::Value>> {
    authorize(&user).await?;
    let trash = match filters.status.as_deref() {
        None | Some("active") => false,
        Some("trash") => true,
        _ => return Err(laravel::abort(422)),
    };
    let mut query = if trash {
        Media::query().filter(Media::deleted_at.is_not_null())
    } else {
        Media::query().filter(Media::deleted_at.is_null())
    };
    if let Some(search) = filters.search.filter(|s| !s.is_empty()) {
        query = query.filter(Media::name.like(format!("%{search}%")));
    }
    let total = query.clone().count().await?;
    let data = query
        .order_by(Media::id.desc())
        .offset(u64::from(filters.page - 1) * 24)
        .limit(24)
        .get()
        .await?;
    Ok(Json(
        serde_json::json!({"data":data,"total":total,"page":filters.page,"per_page":24}),
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Upload {
    #[validate(required, mimes("png", "jpg", "gif", "webp", "pdf"), max_kilobytes(1024))]
    file: UploadedFile,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<Upload>,
) -> laravel::Result<Json<Media>> {
    authorize(&user).await?;
    let name = input.file.client_name().chars().take(200).collect::<String>();
    let mime = input
        .file
        .content_type()
        .unwrap_or("application/octet-stream")
        .to_owned();
    let size = input.file.size();
    let path = input.file.store("media").disk("public").await?;
    let result = create!(Media {
        name: name,
        path: &path,
        mime: mime,
        size: size
    })
    .await;
    match result {
        Ok(media) => Ok(Json(media)),
        Err(error) => {
            laravel::storage::disk("public")?.delete(&path).await?;
            Err(error)
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct Metadata {
    #[validate(required, max_length(200))]
    name: String,
    #[validate(max_length(1000))]
    alt: Option<String>,
    #[validate(min_value(1))]
    version: u64,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    media: Media,
    Valid(input): Valid<Metadata>,
) -> laravel::Result<Json<Media>> {
    authorize(&user).await?;
    let affected = update!(Media::query().filter(Media::id.eq(media.id) & Media::version.eq(input.version) & Media::deleted_at.is_null()) {
        name: input.name, alt: input.alt.unwrap_or_default(), version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Media::find_or_fail(media.id).await?))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Version {
    #[validate(min_value(1))]
    version: u64,
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    media: Media,
    Valid(input): Valid<Version>,
) -> laravel::Result<Json<Media>> {
    authorize(&user).await?;
    let affected = update!(Media::query().filter(Media::id.eq(media.id) & Media::version.eq(input.version) & Media::deleted_at.is_null()) {
        deleted_at: laravel::now(), version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Media::find_or_fail(media.id).await?))
}

pub async fn restore(
    Authenticated(user): Authenticated<User>,
    media: Media,
    Valid(input): Valid<Version>,
) -> laravel::Result<Json<Media>> {
    authorize(&user).await?;
    let affected = update!(Media::query().filter(Media::id.eq(media.id) & Media::version.eq(input.version) & Media::deleted_at.is_not_null()) {
        deleted_at: None::<laravel::time::Timestamp>, version += 1
    }).await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(Media::find_or_fail(media.id).await?))
}
