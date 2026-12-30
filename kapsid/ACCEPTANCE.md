# Acceptance cases

What must be found and what must not. The numbers are made up, with correctly computed checksums. Rows 1 to 12 are tested in `tests/acceptance.rs`, and the exit code in `tests/cli.rs`.

| # | Input | Expected |
|---|---|---|
| 1 | `ID number 10000000146, thanks` | National ID, one finding |
| 2 | `ID number 10000000147, thanks` | Nothing, the last digit is wrong |
| 3 | `18050306294` | National ID. An intermediate value goes negative |
| 4 | `00000000146` | Nothing, the first digit cannot be zero |
| 5 | `Order 1000000014699 has shipped` | Nothing, part of a 13-digit number |
| 6 | `TR400006200000000000000001` | IBAN |
| 7 | `TR40 0006 2000 0000 0000 0000 01` | IBAN, written with spaces |
| 8 | `TR400006200000000000000002` | Nothing, the checksum fails |
| 9 | `Card 4242 4242 4242 4242` | Card, a well-known test number |
| 10 | `Card 4242 4242 4242 4241` | Nothing |
| 11 | `Zoë’s café 10000000146` | National ID. The library reports bytes (15–26), the command counts characters (column 12) |
| 12 | Empty file | Nothing, exit code 0 |
