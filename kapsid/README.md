# kapsid

Finds sensitive numbers in text, or masks them, before the text leaves your machine. Named after the capsid, the protein shell that protects a virus's genome.

```sh
kapsid message.txt           # list the findings
kapsid --mask < message.txt  # print the masked text
```

Findings are listed as `file:line:column` and show only the last two digits. The exit code is 0 when nothing is found, 1 when something is, and 2 on error. A file that cannot be read never counts as clean.

It uses no model, opens no connection and has no dependencies.

## What it recognizes

| Type | Written as | Check |
|---|---|---|
| Turkish national ID | 11 unbroken digits | Digits 10 and 11 |
| Turkish IBAN | Unbroken, or split by spaces or hyphens | Mod 97 |
| Card | 13 to 19 unbroken digits, or groups of 4-4-4-4, 4-4-4-4-3 or 4-6-5 | Luhn |

## What it misses

- API keys, phone numbers, email addresses, names and postal addresses
- IBANs from other countries
- National IDs split by spaces
- Files that are not UTF-8

## False positives

A random number can pass a checksum by luck. The rate follows from the arithmetic: two fixed digits let 1 in 100 through, mod 97 lets 1 in 97 through, and Luhn lets 1 in 10 through. The measurement agrees:

```console
$ cargo run --release -p kapsid --example false_positives
TR_ID  expected 1.000%  measured 0.999%
IBAN   expected 1.031%  measured 1.030%
CARD   expected 10.000%  measured 10.007%
```

These rates apply only to numbers that already have the right length and first digits.

Expected behavior is listed in [ACCEPTANCE.md](ACCEPTANCE.md), and each row has a test.

Licensed under [Apache-2.0](LICENSE).
