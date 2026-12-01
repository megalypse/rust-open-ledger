use crate::{common::errors::Error, entry::Entry};

pub trait Repository {
    fn save_entries(&self, entries: &[Entry]) -> Result<(), Error>;
}
