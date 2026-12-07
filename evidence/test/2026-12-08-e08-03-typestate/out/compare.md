# Typestate vs run-time check (E08-03)

## TS-1: code size (non-blank, non-comment lines)

| item | typestate (`src/procedure.rs`) | run-time check (`tests/runtime_check_variant/procedure.rs`) |
|---|---|---|
| order handling (stages, procedure, operations) | 74 | 92 |
| shared `DeadlineConfig` and its error (not counted above) | 34 | (reuses the library type) |
| tests of the forbidden operations | 9 compile-fail cases, 56 lines (+ `.stderr` files) | 4 test functions for F1-F4 in `tests/runtime_check.rs` (61 lines incl. the valid sequence) |

## TS-1: run-time variant message when unwrapped

compile exit 0; run exit 101; panic line: `called `Result::unwrap()` on an `Err` value: NotStarted`

## TS-2: sketches (decide -> notify -> execute)

| sketch | lines | compiles | `notify` removed: compiles? | first error |
|---|---|---|---|---|
| `ts2_typestate` | 68 | yes (exit 0) | no (exit 1) | `error[E0599]: no method named `execute` found for struct `EventStep<Decided>` in the current scope` |
| `ts2_plain` | 35 | yes (exit 0) | yes (exit 0) | `-` |

Compiler output for `ts2_typestate` with `notify` removed:

```text
error[E0599]: no method named `execute` found for struct `EventStep<Decided>` in the current scope
  --> target/e08-03-compare/ts2_typestate_skip_notify.rs:82:39
   |
38 | pub struct EventStep<S> {
   | ----------------------- method `execute` not found for this struct
...
82 |         let step = step.decide(event).execute(output);
   |                                       ^^^^^^^ method not found in `EventStep<Decided>`
   |
   = note: the method was found for `EventStep<Notified>`

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0599`.
```


All sketches compiled: True
