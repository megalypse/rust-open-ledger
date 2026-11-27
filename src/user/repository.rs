use crate::user::model::{User, };

pub(crate) trait Repository {
    fn save(&self, user: &User) -> Result<u64, &'static str>;
}