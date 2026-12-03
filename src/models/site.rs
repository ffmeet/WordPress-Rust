use laravel::model::model;
#[model]
pub struct Site {
    pub id: u64,
    pub title: String,
    pub admin_id: u64,
}
