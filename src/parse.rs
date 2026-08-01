//! Minimal JSONL field extraction, no serde and no allocations beyond the fields we keep.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxRecord {
    pub address: String,
    pub nonce: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingField(&'static str),
    BadNonce(String),
}

/// Pull `address` and `nonce` out of one line of a transaction log.
pub fn parse_line(line: &str) -> Result<TxRecord, ParseError> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    let address = string_field(trimmed, "address").ok_or(ParseError::MissingField("address"))?;
    let raw_nonce = raw_field(trimmed, "nonce").ok_or(ParseError::MissingField("nonce"))?;
    let nonce = raw_nonce
        .trim()
        .parse::<u64>()
        .map_err(|_| ParseError::BadNonce(raw_nonce.to_string()))?;
    Ok(TxRecord { address, nonce })
}

fn raw_field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let colon = rest.find(':')? + 1;
    let tail = &rest[colon..];
    let end = tail.find([',', '}']).unwrap_or(tail.len());
    Some(tail[..end].trim())
}

fn string_field(line: &str, key: &str) -> Option<String> {
    let raw = raw_field(line, key)?;
    let unquoted = raw.trim_matches('"');
    if unquoted.is_empty() {
        None
    } else {
        Some(unquoted.to_string())
    }
}
