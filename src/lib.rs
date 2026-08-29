pub mod errors;
pub mod log;

use crate::errors::NonceError;
use crate::log::TxRecord;

/// One missing nonce range: every value between `from` and `to` inclusive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub from: u64,
    pub to: u64,
}

impl Gap {
    /// Number of nonces covered by this range.
    pub fn len(&self) -> u64 {
        self.to - self.from + 1
    }
}

/// Summary of the nonce sequence observed for a single account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub address: String,
    pub total: usize,
    pub first: u64,
    pub last: u64,
    pub gaps: Vec<Gap>,
    pub duplicates: Vec<u64>,
    pub regressions: usize,
}

/// Analyse every record for `address` and describe the nonce series.
pub fn analyze(records: &[TxRecord], address: &str) -> Result<Report, NonceError> {
    let mine: Vec<&TxRecord> = records.iter().filter(|r| r.address == address).collect();
    if mine.is_empty() {
        return Err(NonceError::NoRecords { address: address.to_string() });
    }

    let mut regressions = 0;
    for pair in mine.windows(2) {
        if pair[1].nonce < pair[0].nonce {
            regressions += 1;
        }
    }

    let mut nonces: Vec<u64> = mine.iter().map(|r| r.nonce).collect();
    nonces.sort_unstable();

    let mut duplicates: Vec<u64> = Vec::new();
    let mut unique: Vec<u64> = Vec::with_capacity(nonces.len());
    for nonce in nonces {
        match unique.last() {
            Some(&prev) if prev == nonce => {
                if !duplicates.contains(&nonce) {
                    duplicates.push(nonce);
                }
            }
            _ => unique.push(nonce),
        }
    }

    let mut gaps = Vec::new();
    for pair in unique.windows(2) {
        if pair[1] > pair[0] + 1 {
            gaps.push(Gap { from: pair[0] + 1, to: pair[1] - 1 });
        }
    }

    Ok(Report {
        address: address.to_string(),
        total: mine.len(),
        first: *unique.first().unwrap(),
        last: *unique.last().unwrap(),
        gaps,
        duplicates,
        regressions,
    })
}

impl Report {
    /// True when at least one nonce range is missing.
    pub fn has_gaps(&self) -> bool {
        !self.gaps.is_empty()
    }

    /// Render the report as plain text, one fact per line.
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("address {}\n", self.address));
        out.push_str(&format!("transactions {}\n", self.total));
        out.push_str(&format!("range {}..={}\n", self.first, self.last));
        if self.gaps.is_empty() {
            out.push_str("gaps none\n");
        } else {
            for gap in &self.gaps {
                out.push_str(&format!(
                    "gap {}..={} missing {}\n",
                    gap.from,
                    gap.to,
                    gap.len()
                ));
            }
        }
        if !self.duplicates.is_empty() {
            let list: Vec<String> = self.duplicates.iter().map(|n| n.to_string()).collect();
            out.push_str(&format!("duplicates {}\n", list.join(",")));
        }
        if self.regressions > 0 {
            out.push_str(&format!("regressions {}\n", self.regressions));
        }
        out
    }
}
