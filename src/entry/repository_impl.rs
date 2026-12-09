use crate::entry;

pub struct RepositoryImpl {}

impl entry::Repository for RepositoryImpl {
    fn save_entries(&self, entries: &[entry::Entry]) -> Result<(), crate::common::errors::Error> {
        todo!()
    }
}