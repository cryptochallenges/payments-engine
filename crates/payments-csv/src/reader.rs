use crate::CsvError;
use crate::records::InputRecord;
use payments_domain::Command;
use std::io::Read;

/// Reads commands as the caller advances the iterator.
pub struct CsvInput<R: Read> {
    reader: csv::Reader<R>,
    record: csv::StringRecord,
    finished: bool,
}

impl<R: Read> CsvInput<R> {
    /// Validates the ordered CSV header before reading commands.
    pub fn new(reader: R) -> Result<Self, CsvError> {
        let mut reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .flexible(true)
            .from_reader(reader);
        let headers = reader.headers()?;
        if !headers.iter().eq(["type", "client", "tx", "amount"]) {
            return Err(CsvError::InvalidHeader {
                line: headers.position().map(csv::Position::line),
            });
        }
        Ok(Self {
            reader,
            record: csv::StringRecord::new(),
            finished: false,
        })
    }
}

impl<R: Read> Iterator for CsvInput<R> {
    type Item = Result<Command, CsvError>;
    /// Reads and checks the next command.
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        let result = match self.reader.read_record(&mut self.record) {
            Ok(true) => InputRecord::command(&self.record),
            Ok(false) => {
                self.finished = true;
                return None;
            }
            Err(error) => Err(error.into()),
        };
        if result.is_err() {
            self.finished = true;
        }
        Some(result)
    }
}
