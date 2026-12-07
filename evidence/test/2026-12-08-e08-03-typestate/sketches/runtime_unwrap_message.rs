// What a caller sees when the run-time-check variant reports an order error
// and the caller unwraps it (E08-03 comparison). The enum is a copy of
// `SequenceError` in examples/cabin-lighting/app/tests/runtime_check_variant/.
#[allow(dead_code)]
#[derive(Debug)]
enum SequenceError {
    NotConfigured,
    NotStarted,
    AlreadyConfigured,
    AlreadyStarted,
}

fn handle_before_start() -> Result<(), SequenceError> {
    Err(SequenceError::NotStarted)
}

fn main() {
    handle_before_start().unwrap();
}
