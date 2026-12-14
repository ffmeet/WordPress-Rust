use laravel::model::model;
#[model]
pub struct Site {
    pub id: u64,
    pub title: String,
    #[default]
    pub description: String,
    #[default]
    pub default_comments: bool,
    #[default]
    pub version: u64,
    pub admin_id: u64,
}
