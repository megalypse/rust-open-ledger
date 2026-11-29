use crate::{common::errors::ErrorBase, statement::model::Model};

pub(crate) trait Repository {
    fn get_latest_open_statement(&self) -> Result<Model, ErrorBase>;
    fn get_or_create_statements_open_asc(&self, amount: usize) -> Result<Vec<Model>, ErrorBase>;
}