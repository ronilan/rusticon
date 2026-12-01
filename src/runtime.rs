use crate::ui::app;
use crate::ui::state::State;
use incredible::DeferredValue;

pub fn run() -> DeferredValue<State> {
    let initial_state = app::initial_state();
    app::build().run(initial_state)
}