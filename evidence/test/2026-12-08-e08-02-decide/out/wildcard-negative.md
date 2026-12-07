| case | change | clippy exit | expected lint | result |
|---|---|---|---|---|
| W1 | `_ =>` replaces the OFF/MANUAL/AUTO arm of RESET (covers 3 variants) | 101 | wildcard_enum_match_arm | detected |
| W2 | `_ =>` replaces the FAULT arm of REQ_AUTO (covers 1 variant) | 101 | match_wildcard_for_single_variants | detected |
| W3 | `_ =>` replaces the RESET arm of validate (event enum, covers 1 variant) | 101 | match_wildcard_for_single_variants | detected |
| C0 | unmodified src/decide.rs (control) | 0 | - | passed |
