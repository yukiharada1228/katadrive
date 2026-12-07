# Deliberate defects (E07-02)

Unmutated run before: exit 0. Unmutated run after restoring: exit 0.

`exit`: `cargo test -p kd-lighting-domain --locked --no-fail-fast`. `compile_fail exit`: the same with `--test compile_fail` only.

| mutant | defect | exit | detected | failing test functions | compile_fail exit | trybuild cases not ok |
|---|---|---|---|---|---|---|
| `brightness-pub-field` | LGT-002.1: the brightness field becomes public | 101 | yes | compile_fail | 101 | test tests/compile_fail/brightness_field_write.rs [should fail to compile] ... error<br>test tests/compile_fail/brightness_literal_out_of_range.rs [should fail to compile] ... error<br>test tests/compile_fail/mode_manual_with_raw_integer.rs [should fail to compile] ... mismatch |
| `brightness-accepts-101` | LGT-002.1: TryFrom<u8> accepts 101 | 101 | yes | lgt_002_brightness_all_u8 | 0 | - |
| `brightness-u32-truncates` | LGT-002.2: TryFrom<u32> truncates modulo 256 | 101 | yes | lgt_002_brightness_u32_boundaries | 0 | - |
| `auto-range-widened` | lighting.md §4: AutoBrightness accepts 81 | 101 | yes | lgt_001_auto_brightness_all_u8 | 0 | - |
| `command-id-u32-truncates` | LGT-005.5: TryFrom<u32> for CommandId truncates modulo 65536 | 101 | yes | lgt_005_command_id_boundaries | 0 | - |
| `auto-takes-brightness` | LGT-001.2: AUTO carries a plain Brightness (as in baseline B) | 101 | yes | (a test target did not compile) | 101 | test tests/compile_fail/mode_auto_with_unchecked_brightness.rs [should fail to compile] ... error<br>test tests/compile_fail/pass/valid_construction.rs [should pass] ... error |
| `set-takes-brightness` | ADR-0008 D-6: SET carries a plain Brightness (as in baseline B) | 101 | yes | (a test target did not compile) | 101 | test tests/compile_fail/command_set_with_zero_brightness.rs [should fail to compile] ... error<br>test tests/compile_fail/pass/valid_construction.rs [should pass] ... error |
| `state-pub-mode` | ADR-0008 S-8: the requested mode field of the state becomes public | 101 | yes | compile_fail | 101 | test tests/compile_fail/state_field_write.rs [should fail to compile] ... error<br>test tests/compile_fail/state_struct_literal.rs [should fail to compile] ... mismatch |

All detected: True
