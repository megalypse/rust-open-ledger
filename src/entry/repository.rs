use crate::{common::errors::ErrorBase, entry::Entry};

pub trait Repository {
    fn save_entries(&self, entries: &[Entry]) -> Result<Vec<Entry>, ErrorBase>;
}
