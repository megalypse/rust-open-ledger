use crate::{common::errors::Error, entry::Entry};

pub trait Repository: Send + Sync {
    async fn save_entries(&self, entries: &[Entry]) -> Result<(), Error>;
}
