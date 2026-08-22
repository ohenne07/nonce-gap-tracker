use crate::errors::NonceError;

/// One transaction entry read from the JSONL log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxRecord {
    pub address: String,
    pub nonce: u64,
}

fn field_start(line: &str, key: &str) -> Option<usize> {
    let needle = format!("\"{key}\"");
    line.find(needle.as_str()).map(|i| i + needle.len())
}

fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn after_colon(
    bytes: &[u8],
    i: usize,
    key: &'static str,
    line_no: usize,
) -> Result<usize, NonceError> {
    let i = skip_ws(bytes, i);
    if i >= bytes.len() || bytes[i] != b':' {
        return Err(NonceError::MissingField { field: key, line: line_no });
    }
    Ok(skip_ws(bytes, i + 1))
}

fn string_field(line: &str, key: &'static str, line_no: usize) -> Result<String, NonceError> {
    let bytes = line.as_bytes();
    let start = field_start(line, key)
        .ok_or(NonceError::MissingField { field: key, line: line_no })?;
    let i = after_colon(bytes, start, key, line_no)?;
    if i >= bytes.len() || bytes[i] != b'"' {
        return Err(NonceError::MissingField { field: key, line: line_no });
    }
    let rest = &line[i + 1..];
    let end = rest
        .find('"')
        .ok_or(NonceError::UnterminatedString { line: line_no })?;
    Ok(rest[..end].to_string())
}

fn number_field(line: &str, key: &'static str, line_no: usize) -> Result<u64, NonceError> {
    let bytes = line.as_bytes();
    let start = field_start(line, key)
        .ok_or(NonceError::MissingField { field: key, line: line_no })?;
    let i = after_colon(bytes, start, key, line_no)?;
    let mut end = i;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end == i {
        let value: String = line[i..].chars().take(12).collect();
        return Err(NonceError::BadNumber { line: line_no, value });
    }
    line[i..end]
        .parse::<u64>()
        .map_err(|_| NonceError::BadNumber { line: line_no, value: line[i..end].to_string() })
}

/// Parse a single JSONL line into a transaction record.
pub fn parse_line(line: &str, line_no: usize) -> Result<TxRecord, NonceError> {
    Ok(TxRecord {
        address: string_field(line, "address", line_no)?,
        nonce: number_field(line, "nonce", line_no)?,
    })
}

/// Parse every non-blank line of a JSONL document.
pub fn parse_log(text: &str) -> Result<Vec<TxRecord>, NonceError> {
    let mut out = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        out.push(parse_line(line, idx + 1)?);
    }
    Ok(out)
}
