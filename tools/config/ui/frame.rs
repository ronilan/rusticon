use incredible::*;
use incredible_elements::{ScrollArea};

use crate::state::State;

pub fn build_frame() -> ScrollArea<State> {
    let frame: ScrollArea<State> = ScrollArea::default();
    frame
        .conf_rounded()
        .width(80)
        .height(22)
        .label("Config")
        .next_combination(Some(KeyCombination::new(Key::Tab, &[])))
        .prev_combination(Some(KeyCombination::new(Key::BackTab, &[])))
        .cycle_next(true);

    frame
}
