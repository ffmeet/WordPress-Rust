use crate::models::{Site, User};
use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::prelude::*;

pub(super) async fn owner(user: &User) -> laravel::Result<()> {
    super::admin::authorize(user).await?;
    laravel::abort_if(Site::find_or_fail(1).await?.admin_id != user.id, 403)
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    super::admin::authorize(&user).await?;
    Ok(Json(
        serde_json::json!({"user": user, "owner": Site::find_or_fail(1).await?.admin_id == user.id}),
    ))
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    owner(&user).await?;
    let users = User::query().order_by(User::id.asc()).limit(100).get().await?;
    Ok(Json(serde_json::json!({"data": users})))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(min_value(1))]
    version: u64,
}

pub async fn profile(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<Profile>,
) -> laravel::Result<Json<User>> {
    super::admin::authorize(&user).await?;
    let affected = update!(User::query().filter(User::id.eq(user.id) & User::version.eq(input.version)) {
        name: input.name, version += 1
    })
    .await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(User::find_or_fail(user.id).await?))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Account {
    #[validate(required, max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254), unique(User::email))]
    email: String,
    #[validate(required, min_length(12))]
    password: Password,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<Account>,
) -> laravel::Result<Json<User>> {
    owner(&user).await?;
    Ok(Json(
        create!(User {
            name: input.name,
            email: input.email,
            password: input.password,
            role: "editor"
        })
        .await?,
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Access {
    disabled: bool,
    #[validate(min_value(1))]
    version: u64,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    account: User,
    Valid(input): Valid<Access>,
) -> laravel::Result<Json<User>> {
    owner(&user).await?;
    laravel::abort_if(account.id == Site::find_or_fail(1).await?.admin_id, 403)?;
    let affected = update!(User::query().filter(User::id.eq(account.id) & User::version.eq(input.version)) {
        disabled: input.disabled, version += 1
    })
    .await?;
    laravel::abort_if(affected == 0, 409)?;
    Ok(Json(User::find_or_fail(account.id).await?))
}
