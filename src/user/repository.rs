use crate::user::model::{User, };
use crate::common::errors::Error;

pub trait Repository {
    fn save(&self, user: User) -> Result<(), Error>;
    fn get_by_id(&self, id: u64) -> Result<&User, Error>;
}