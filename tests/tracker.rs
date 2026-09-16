use nonces::analyze;
use nonces::errors::NonceError;
use nonces::log::{parse_line, parse_log, TxRecord};

fn tx(address: &str, nonce: u64) -> TxRecord {
    TxRecord { address: address.to_string(), nonce }
}

#[test]
fn parses_line_with_extra_fields() {
    let line = r#"{"hash":"0x1","address":"0xabc","nonce":12}"#;
    assert_eq!(parse_line(line, 1).unwrap(), tx("0xabc", 12));
}

#[test]
fn skips_blank_lines() {
    let text = "\n{\"address\":\"0xabc\",\"nonce\":1}\n\n";
    assert_eq!(parse_log(text).unwrap().len(), 1);
}

#[test]
fn reports_missing_nonce_range() {
    let records = [tx("0xabc", 4), tx("0xabc", 5), tx("0xabc", 8)];
    let report = analyze(&records, "0xabc").unwrap();
    assert!(report.has_gaps());
    assert_eq!(report.gaps.len(), 1);
    assert_eq!(report.gaps[0].from, 6);
    assert_eq!(report.gaps[0].to, 7);
    assert_eq!(report.gaps[0].len(), 2);
}

#[test]
fn duplicate_nonces_reported_once() {
    let records = [tx("0xabc", 1), tx("0xabc", 1), tx("0xabc", 1), tx("0xabc", 2)];
    let report = analyze(&records, "0xabc").unwrap();
    assert_eq!(report.duplicates, vec![1]);
    assert!(!report.has_gaps());
}

#[test]
fn counts_regressions() {
    let records = [tx("0xabc", 5), tx("0xabc", 4), tx("0xabc", 3)];
    let report = analyze(&records, "0xabc").unwrap();
    assert_eq!(report.regressions, 2);
    assert_eq!(report.first, 3);
    assert_eq!(report.last, 5);
}

#[test]
fn unknown_address_is_an_error() {
    let records = [tx("0xabc", 1)];
    let err = analyze(&records, "0xdef").unwrap_err();
    assert_eq!(err, NonceError::NoRecords { address: "0xdef".to_string() });
}

#[test]
fn rejects_non_numeric_nonce() {
    let line = r#"{"address":"0xabc","nonce":"one"}"#;
    let err = parse_line(line, 3).unwrap_err();
    assert!(matches!(err, NonceError::BadNumber { line: 3, .. }));
}
