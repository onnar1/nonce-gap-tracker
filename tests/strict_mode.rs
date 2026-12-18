use nonce_tracker::{analyze, TxRecord};

fn record(nonce: u64) -> TxRecord {
    TxRecord {
        address: "0xabc".to_string(),
        nonce,
    }
}

#[test]
fn gap_makes_the_report_unclean() {
    let records = [record(1), record(3)];
    let report = analyze("0xabc", &records);
    assert!(!report.is_clean());
    assert_eq!(report.gaps, vec![(1, 1)]);
}

#[test]
fn contiguous_nonces_stay_clean() {
    let records = [record(1), record(2), record(3)];
    assert!(analyze("0xabc", &records).is_clean());
}
