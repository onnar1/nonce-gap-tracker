//! Offline nonce tracking for a single EVM account.

pub mod parse;
pub mod report;

pub use parse::{parse_line, ParseError, TxRecord};
pub use report::{analyze, Report};

/// Split a JSONL log into parsed records and a count of unparsable lines.
pub fn parse_log(text: &str) -> (Vec<TxRecord>, usize) {
    let mut records = Vec::new();
    let mut skipped = 0usize;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        match parse_line(trimmed) {
            Ok(record) => records.push(record),
            Err(_) => skipped += 1,
        }
    }
    (records, skipped)
}
