use crate::statement::model::Model;

pub(crate) trait Repository {
    fn get_latest_open_statement(&self) -> Result<Model, &'static str>;
}