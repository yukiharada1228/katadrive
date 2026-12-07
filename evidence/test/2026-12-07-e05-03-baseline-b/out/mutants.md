| mutant | defect | cargo test | failing tests (count: first names) | golden |
|---|---|---|---|---|
| (none) | unmodified | passed | - | passed |
| cmd-rule2 | CMD(t) rule 2 removed (re-issues when output already confirmed) | failed | 10: every_table_row_has_exactly_one_case_with_the_table_kind_and_reason, lgt_001_2_mode_parameters, lgt_002_4_auto_brightness_conversion, lgt_004_1_input_timeout_targets_off ... | failed: S01 S02 S03 S04 S05 S06 S07 S08 S09 S11 S12 S13 |
| reset-ignores-pending | recovery condition ignores the pending command (LGT-003.2) | failed | 2: lgt_003_2_recovery_condition_boundaries, single_decision_invariants | passed |
| fault-timeout-issues-off | INPUT_TIMEOUT in FAULT issues OFF (LGT-003.4) | failed | 2: lgt_003_4_fault_off_failure_then_input_timeout_issues_nothing, single_decision_invariants | failed: S07 |
| brightness-101 | brightness 101 accepted (LGT-002.1) | failed | 7: every_table_row_has_exactly_one_case_with_the_table_kind_and_reason, lgt_002_1_brightness_accepted_only_in_range, lgt_002_1_brightness_all_octet_values, lgt_002_1_brightness_boundaries ... | failed: S02 S04 S06 |
| id-mod-65536 | command ID truncated modulo 65536 (LGT-005.5) | failed | 4: every_table_row_has_exactly_one_case_with_the_table_kind_and_reason, lgt_004_4_error_is_not_safe_side, lgt_005_5_command_id_boundaries, lgt_005_5_command_id_range | failed: S13 |
| fail-keeps-confirmed | matching failure keeps the confirmed output (LGT-005.4) | failed | 5: every_table_row_has_exactly_one_case_with_the_table_kind_and_reason, lgt_003_3_fault_entered_by_matching_failure_or_timeout, lgt_005_4_failure_makes_output_unknown, lgt_005_6_every_command_is_resolved ... | failed: S08 S09 |
| input-deadline-strict | input deadline needs > 500 ms (LGT-004.2) | failed | 5: lgt_004_2_error_does_not_restart_input_deadline, lgt_004_2_input_deadline_boundary_and_once, lgt_004_2_other_events_do_not_restart_input_deadline, lgt_004_3_no_relighting_after_input_timeout ... | failed: M01 M02 M03 |

| negative case of check.sh step 5 | detected |
|---|---|
| uses-alloc | yes |
| normal-dependency | yes |
