use incredible_elements::{ScrollArea};

use crate::state::State;

pub fn build_frame(height: usize) -> ScrollArea<State> {
    let frame: ScrollArea<State> = ScrollArea::default();
    frame
        .conf_rounded()
        .width(38)
        .height(height)
        .label("Run");

    frame
}
