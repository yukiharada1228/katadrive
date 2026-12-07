# Deliberate defects (E08-03)

Unmutated run before: exit 0. Unmutated run after restoring: exit 0.

`exit`: `cargo test -p kd-lighting-app --locked --no-fail-fast`.

| mutant | defect | exit | detected | failing test functions | trybuild cases not ok |
|---|---|---|---|---|---|
| `M1-copyable-stages` | F3/F4: the procedure and its stages become Copy | 101 | yes | compile_fail | test tests/compile_fail/ts1_f3_configure_same_value_twice.rs [should fail to compile] ... error<br>test tests/compile_fail/ts1_f4_start_copied_value.rs [should fail to compile] ... error<br>test tests/compile_fail/ts1_f4_start_same_value_twice.rs [should fail to compile] ... error |
| `M2-handle-when-configured` | F2: `handle` is also offered before start | 101 | yes | compile_fail | test tests/compile_fail/ts1_f1_handle_before_configure.rs [should fail to compile] ... mismatch<br>test tests/compile_fail/ts1_f2_handle_before_start.rs [should fail to compile] ... error |
| `M3-handle-when-unconfigured` | F1: `handle` is also offered before configuration | 101 | yes | compile_fail | test tests/compile_fail/ts1_f1_handle_before_configure.rs [should fail to compile] ... error<br>test tests/compile_fail/ts1_f2_handle_before_start.rs [should fail to compile] ... mismatch |
| `M4-configure-by-reference` | F3: `configure` borrows instead of consuming | 101 | yes | compile_fail | test tests/compile_fail/ts1_f3_configure_same_value_twice.rs [should fail to compile] ... error |
| `M5-running-public-fields` | F1/F2: a running stage can be built directly | 101 | yes | compile_fail | test tests/compile_fail/ts1_running_stage_literal.rs [should fail to compile] ... error |
| `M6-stderr-drift` | toolchain update: one expected message differs | 101 | yes | compile_fail | test tests/compile_fail/ts1_f1_handle_before_configure.rs [should fail to compile] ... mismatch |
| `M7-wrong-declared-code` | a case declares a code its .stderr does not have | 101 | yes | case_headers_cover_adr_and_match_stderr | - |
| `M8-f2-uncovered` | no case declares TS1-F2 | 101 | yes | case_headers_cover_adr_and_match_stderr | - |

All detected: True
