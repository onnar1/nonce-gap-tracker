use nonce_tracker::parse::ParseError;
use nonce_tracker::{analyze, parse_line, parse_log, TxRecord};

fn record(address: &str, nonce: u64) -> TxRecord {
    TxRecord {
        address: address.to_string(),
        nonce,
    }
}

#[test]
fn parses_a_well_formed_line() {
    let rec = parse_line(r#"{"address":"0xabc","nonce":7,"hash":"0xdead"}"#).unwrap();
    assert_eq!(rec, record("0xabc", 7));
}

#[test]
fn rejects_a_line_without_nonce() {
    let err = parse_line(r#"{"address":"0xabc"}"#).unwrap_err();
    assert_eq!(err, ParseError::MissingField("nonce"));
}

#[test]
fn rejects_a_non_numeric_nonce() {
    let err = parse_line(r#"{"address":"0xabc","nonce":"seven"}"#).unwrap_err();
    assert!(matches!(err, ParseError::BadNonce(_)));
}

#[test]
fn skips_unparsable_lines() {
    let text = "{\"address\":\"0xabc\",\"nonce\":1}\n\nnot json\n";
    let (records, skipped) = parse_log(text);
    assert_eq!(records.len(), 1);
    assert_eq!(skipped, 1);
}

#[test]
fn finds_gaps_between_sorted_nonces() {
    let records = [record("0xabc", 5), record("0xabc", 6), record("0xabc", 9)];
    let report = analyze("0xabc", &records);
    assert_eq!(report.gaps, vec![(6, 2)]);
    assert!(!report.is_clean());
}

#[test]
fn counts_duplicates_and_out_of_order_arrivals() {
    let records = [record("0xabc", 4), record("0xabc", 6), record("0xabc", 4)];
    let report = analyze("0xabc", &records);
    assert_eq!(report.duplicates, vec![4]);
    assert_eq!(report.out_of_order, 1);
}

#[test]
fn ignores_other_accounts() {
    let records = [record("0xabc", 1), record("0xdef", 9)];
    let report = analyze("0xabc", &records);
    assert_eq!(report.seen, 1);
    assert_eq!(report.span, Some((1, 1)));
}

#[test]
fn renders_a_clean_report() {
    let records = [record("0xabc", 1), record("0xabc", 2)];
    let text = analyze("0xabc", &records).render();
    assert!(text.contains("address 0xabc: 2 nonces"));
    assert!(text.contains("gaps: none"));
}
