use statig::prelude::*;

#[derive(Default)]
struct M;
struct E;

#[state_machine(
    initial = "State::a()",
    state(derive(Debug)),
    before_transition = "Self::before",
    after_transition = "Self::after"
)]
impl M {
    #[state]
    fn a(event: &E) -> Outcome<State> {
        let _ = event;
        Transition(State::b())
    }
    #[state]
    fn b(event: &E) -> Outcome<State> {
        let _ = event;
        Handled
    }
}

impl M {
    fn before(&mut self, source: &State, target: &State, _c: &mut ()) {
        println!("before_transition source={source:?} target={target:?}");
    }
    fn after(&mut self, source: &State, target: &State, _c: &mut ()) {
        println!("after_transition source={source:?} target={target:?}");
    }
}

fn main() {
    let mut sm = M.state_machine();
    sm.handle(&E);
}
