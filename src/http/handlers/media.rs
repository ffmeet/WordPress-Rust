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
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Json<serde_json::Value>> {
    authorize(&user).await?;
    let mut query = Media::query();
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
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut media: Media,
    Valid(input): Valid<Metadata>,
) -> laravel::Result<Json<Media>> {
    authorize(&user).await?;
    update!(media {
        name: input.name,
        alt: input.alt.unwrap_or_default()
    })
    .await?;
    Ok(Json(media))
}
