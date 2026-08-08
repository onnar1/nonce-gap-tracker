//! Nonce sequence analysis for a single account.

use std::collections::BTreeMap;

use crate::parse::TxRecord;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub address: String,
    pub seen: usize,
    pub span: Option<(u64, u64)>,
    pub gaps: Vec<(u64, u64)>,
    pub duplicates: Vec<u64>,
    pub out_of_order: usize,
}

/// Walk the records once, keep only the requested address, then look for holes.
pub fn analyze(address: &str, records: &[TxRecord]) -> Report {
    let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
    let mut highest: Option<u64> = None;
    let mut out_of_order = 0usize;
    let mut seen = 0usize;

    for record in records
        .iter()
        .filter(|r| r.address.eq_ignore_ascii_case(address))
    {
        seen += 1;
        *counts.entry(record.nonce).or_insert(0) += 1;
        if let Some(prev) = highest {
            if record.nonce < prev {
                out_of_order += 1;
            }
        }
        highest = Some(highest.map_or(record.nonce, |prev| prev.max(record.nonce)));
    }

    let keys: Vec<u64> = counts.keys().copied().collect();
    let mut gaps = Vec::new();
    for pair in keys.windows(2) {
        let (low, high) = (pair[0], pair[1]);
        if high > low + 1 {
            gaps.push((low, high - low - 1));
        }
    }

    let duplicates = counts
        .iter()
        .filter(|(_, count)| **count > 1)
        .map(|(nonce, _)| *nonce)
        .collect();

    let span = match (keys.first(), keys.last()) {
        (Some(low), Some(high)) => Some((*low, *high)),
        _ => None,
    };

    Report {
        address: address.to_string(),
        seen,
        span,
        gaps,
        duplicates,
        out_of_order,
    }
}

impl Report {
    pub fn is_clean(&self) -> bool {
        self.gaps.is_empty() && self.duplicates.is_empty() && self.out_of_order == 0
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        match self.span {
            Some((low, high)) => out.push_str(&format!(
                "address {}: {} nonces, span {}..{}\n",
                self.address, self.seen, low, high
            )),
            None => {
                out.push_str(&format!("address {}: no nonces found\n", self.address));
                return out;
            }
        }
        if self.gaps.is_empty() {
            out.push_str("gaps: none\n");
        } else {
            for (after, missing) in &self.gaps {
                out.push_str(&format!("gap after {}: {} missing\n", after, missing));
            }
        }
        if self.duplicates.is_empty() {
            out.push_str("duplicates: none\n");
        } else {
            let list: Vec<String> = self.duplicates.iter().map(|n| n.to_string()).collect();
            out.push_str(&format!("duplicates: {}\n", list.join(", ")));
        }
        out.push_str(&format!("out of order: {}\n", self.out_of_order));
        out
    }
}
