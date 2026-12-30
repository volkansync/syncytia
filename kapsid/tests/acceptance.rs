//! The table in ACCEPTANCE.md. The number in a test name is its row.

use kapsid::{Kind, mask, scan};

fn found(text: &str) -> Vec<(Kind, &str)> {
    scan(text)
        .into_iter()
        .map(|f| (f.kind, &text[f.range]))
        .collect()
}

#[test]
fn a01_tr_id() {
    assert_eq!(
        found("ID number 10000000146, thanks"),
        [(Kind::TrId, "10000000146")]
    );
}

#[test]
fn a02_tr_id_wrong_last_digit() {
    assert_eq!(found("ID number 10000000147, thanks"), []);
}

#[test]
fn a03_tr_id_negative_intermediate() {
    assert_eq!(found("18050306294"), [(Kind::TrId, "18050306294")]);
}

#[test]
fn a04_tr_id_never_starts_with_zero() {
    assert_eq!(found("00000000146"), []);
}

#[test]
fn a05_part_of_a_longer_number() {
    assert_eq!(found("Order 1000000014699 has shipped"), []);
}

#[test]
fn a06_iban() {
    let iban = "TR400006200000000000000001";
    assert_eq!(found(iban), [(Kind::Iban, iban)]);
}

#[test]
fn a07_iban_with_spaces() {
    let iban = "TR40 0006 2000 0000 0000 0000 01";
    assert_eq!(found(iban), [(Kind::Iban, iban)]);
}

#[test]
fn a08_iban_wrong_checksum() {
    assert_eq!(found("TR400006200000000000000002"), []);
}

#[test]
fn a09_card() {
    assert_eq!(
        found("Card 4242 4242 4242 4242"),
        [(Kind::Card, "4242 4242 4242 4242")]
    );
}

#[test]
fn a10_card_wrong_checksum() {
    assert_eq!(found("Card 4242 4242 4242 4241"), []);
}

#[test]
fn a11_positions_are_bytes() {
    let findings = scan("Zoë’s café 10000000146");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].kind, Kind::TrId);
    assert_eq!(findings[0].range, 15..26);
}

#[test]
fn a12_empty_text() {
    assert_eq!(found(""), []);
}

#[test]
fn expiry_date_is_not_part_of_the_card() {
    assert_eq!(
        found("4242 4242 4242 4242 12/28"),
        [(Kind::Card, "4242 4242 4242 4242")]
    );
}

#[test]
fn card_unbroken_hyphenated_and_amex() {
    for card in [
        "4242424242424242",
        "4242-4242-4242-4242",
        "3782 822463 10005",
    ] {
        assert_eq!(found(card), [(Kind::Card, card)]);
    }
}

#[test]
fn iban_does_not_start_inside_a_word() {
    assert_eq!(found("éTR400006200000000000000001"), []);
}

#[test]
fn mask_changes_only_the_findings() {
    assert_eq!(
        mask("Zoë 10000000146, tr400006200000000000000001; pay 4242424242424242 now"),
        "Zoë [TR_ID], [IBAN]; pay [CARD] now"
    );
}
