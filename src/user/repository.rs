use crate::user::model::{User, };

pub(crate) trait Repository {
    fn save(&self, user: &User) -> Result<&User, &'static str>;
    fn get_by_id(&self, id: u64) -> Result<&User, &'static str>;
}