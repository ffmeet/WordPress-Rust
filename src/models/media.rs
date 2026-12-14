use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "media")]
pub struct Media {
    pub id: u64,
    pub deleted_at: Option<Timestamp>,
    #[default]
    pub version: u64,
    pub name: String,
    pub path: String,
    pub mime: String,
    pub size: u64,
    #[default]
    pub alt: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
