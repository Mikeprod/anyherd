use crate::log::{FileLog, LogError, Record};

/// Where records go. The file log syncs each one; tests use a `Vec`.
pub trait Journal {
    fn append(&mut self, record: &Record) -> Result<(), LogError>;
}

impl Journal for FileLog {
    fn append(&mut self, record: &Record) -> Result<(), LogError> {
        FileLog::append(self, record)
    }
}

impl Journal for Vec<Record> {
    fn append(&mut self, record: &Record) -> Result<(), LogError> {
        self.push(record.clone());
        Ok(())
    }
}
