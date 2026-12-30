//! Checksum rules. Input is the digits themselves.

/// Turkish national ID: digits 10 and 11 are computed from the ones before them.
pub fn tr_id(d: &[u32]) -> bool {
    if d.len() != 11 || d[0] == 0 {
        return false;
    }
    let odd: u32 = d[..9].iter().step_by(2).sum();
    let even: u32 = d[1..8].iter().step_by(2).sum();
    // `7 * odd - even` can go negative. Modulo 10, `9 * even` equals `-even`.
    (7 * odd + 9 * even) % 10 == d[9] && d[..10].iter().sum::<u32>() % 10 == d[10]
}

/// Mod 97 (ISO 13616) for the 24 digits after `TR`.
pub fn iban_tr(d: &[u32]) -> bool {
    if d.len() != 24 {
        return false;
    }
    let (check, account) = d.split_at(2);
    // The country code moves to the end and becomes digits: T = 29, R = 27.
    let remainder = account
        .iter()
        .chain(&[2, 9, 2, 7])
        .chain(check)
        .fold(0, |rem, digit| (rem * 10 + digit) % 97);
    remainder == 1
}

/// Luhn, for card numbers.
pub fn luhn(d: &[u32]) -> bool {
    let sum: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &digit)| match (i % 2, digit) {
            (0, _) => digit,
            (_, 0..=4) => digit * 2,
            _ => digit * 2 - 9,
        })
        .sum();
    sum.is_multiple_of(10)
}
