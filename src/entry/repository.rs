use crate::entry::Entry;

pub trait Repository {
    fn save_entries(&self, entries: &[Entry]) -> Result<Vec<Entry>, &'static str>;
}
