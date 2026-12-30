//! Finds sensitive numbers in text by their checksums. No model, no network.
//!
//! Positions are byte offsets, so `&text[finding.range.clone()]` is always valid.

mod checksum;

use std::fmt;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Turkish national ID number.
    TrId,
    Iban,
    Card,
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Kind::TrId => "TR_ID",
            Kind::Iban => "IBAN",
            Kind::Card => "CARD",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: Kind,
    /// Byte range within the text.
    pub range: Range<usize>,
}

/// Returns the findings in order, without overlaps.
pub fn scan(text: &str) -> Vec<Finding> {
    let b = text.as_bytes();
    let mut findings = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if let Some((kind, end)) = match_at(text, i) {
            findings.push(Finding {
                kind,
                range: i..end,
            });
            i = end;
        } else if b[i].is_ascii_digit() {
            // Skip the whole run so no match starts in the middle of a longer number.
            i = digits_end(b, i);
        } else {
            i += 1;
        }
    }
    findings
}

/// Replaces each finding with a label such as `[CARD]`.
pub fn mask(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for finding in scan(text) {
        out.push_str(&text[last..finding.range.start]);
        out.push_str(&format!("[{}]", finding.kind));
        last = finding.range.end;
    }
    out.push_str(&text[last..]);
    out
}

fn match_at(text: &str, i: usize) -> Option<(Kind, usize)> {
    let b = text.as_bytes();
    match b[i] {
        b'T' | b't' => iban(text, i).map(|end| (Kind::Iban, end)),
        b'0'..=b'9' => tr_id(b, i)
            .map(|end| (Kind::TrId, end))
            .or_else(|| card(b, i).map(|end| (Kind::Card, end))),
        _ => None,
    }
}

fn digits_end(b: &[u8], start: usize) -> usize {
    b[start..]
        .iter()
        .position(|c| !c.is_ascii_digit())
        .map_or(b.len(), |n| start + n)
}

fn digits(b: &[u8]) -> Vec<u32> {
    b.iter()
        .filter(|c| c.is_ascii_digit())
        .map(|c| u32::from(c - b'0'))
        .collect()
}

fn tr_id(b: &[u8], start: usize) -> Option<usize> {
    let end = digits_end(b, start);
    checksum::tr_id(&digits(&b[start..end])).then_some(end)
}

/// `TR` and 24 digits, with at most one space or hyphen between digits.
fn iban(text: &str, start: usize) -> Option<usize> {
    let b = text.as_bytes();
    if !b.get(start + 1)?.eq_ignore_ascii_case(&b'R')
        || text[..start]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
    {
        return None;
    }
    let mut i = start + 2;
    for _ in 0..24 {
        if matches!(b.get(i), Some(b' ' | b'-')) {
            i += 1;
        }
        if !b.get(i)?.is_ascii_digit() {
            return None;
        }
        i += 1;
    }
    let ends_here = !b.get(i).is_some_and(u8::is_ascii_digit);
    (ends_here && checksum::iban_tr(&digits(&b[start + 2..i]))).then_some(i)
}

/// How cards are printed. Longer layouts are tried first.
const CARD_GROUPS: [&[usize]; 3] = [&[4, 4, 4, 4, 3], &[4, 4, 4, 4], &[4, 6, 5]];

fn card(b: &[u8], start: usize) -> Option<usize> {
    // Payment cards start with 2 to 6. Millisecond timestamps start with 1.
    if !(b'2'..=b'6').contains(&b[start]) {
        return None;
    }
    let run_end = digits_end(b, start);
    if (13..=19).contains(&(run_end - start)) {
        return checksum::luhn(&digits(&b[start..run_end])).then_some(run_end);
    }
    CARD_GROUPS.iter().find_map(|groups| {
        let end = grouped_end(b, start, groups)?;
        checksum::luhn(&digits(&b[start..end])).then_some(end)
    })
}

/// Where the number ends, if it is written in exactly these groups with one repeated separator.
fn grouped_end(b: &[u8], start: usize, groups: &[usize]) -> Option<usize> {
    let separator = *b.get(start + groups[0])?;
    if !matches!(separator, b' ' | b'-') {
        return None;
    }
    let mut i = start;
    for (n, &len) in groups.iter().enumerate() {
        if n > 0 {
            if b.get(i) != Some(&separator) {
                return None;
            }
            i += 1;
        }
        if digits_end(b, i) != i + len {
            return None;
        }
        i += len;
    }
    Some(i)
}
