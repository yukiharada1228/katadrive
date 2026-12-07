| mutant | defect | cargo test exit | failing tests | result |
|---|---|---|---|---|
| M1 | CMD(t) rule 1 removed: a pending command no longer blocks a new one (LGT-005.2) | 101 | golden_decision_scenarios_match, lgt_005_2_no_command_while_pending | detected |
| M2 | CMD(t) rule 2 removed: an equal confirmed output still issues a command | 101 | golden_decision_scenarios_match | detected |
| M3 | FAULT accepts REQ_MANUAL (LGT-003.1) | 101 | golden_decision_scenarios_match, lgt_003_fault_rules | detected |
| M4 | recovery condition accepts an unknown confirmed output (LGT-003.2) | 101 | golden_decision_scenarios_match, lgt_003_fault_rules | detected |
| M5 | INPUT_TIMEOUT keeps the last ambient light (LGT-004.1) | 101 | golden_decision_scenarios_match, lgt_004_1_input_timeout_targets_off | detected |
| M6 | failure acknowledgement keeps the confirmed output (LGT-005.4) | 101 | golden_decision_scenarios_match, lgt_003_3_fault_entry | detected |
| M7 | FAULT re-issues OFF on a failed OFF command (LGT-003.4, RT-01) | 101 | golden_decision_scenarios_match, lgt_003_fault_rules | detected |
| M8 | range check of the command ID truncates modulo 65536 (LGT-005.5) | 101 | golden_decision_scenarios_match, lgt_004_4_error_rejected_ignored_change_nothing | detected |
