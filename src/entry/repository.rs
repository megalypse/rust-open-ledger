use crate::{common::errors::Error, entry::Entry};

pub trait Repository: Send + Sync {
    fn save_entries(&self, entries: &[Entry]) -> Result<(), Error>;
}
