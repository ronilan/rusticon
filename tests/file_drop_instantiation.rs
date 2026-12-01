mod common;
use common::*;

use incredible::*;
use incredible_elements_extra::FileDrop;
use rusticon::ui::file_drop;
use rusticon::ui::state::State;

#[test]
fn file_drop_builds_a_full_size_overlay() {
    init_tests();
    let drop: FileDrop<State> = file_drop::build();

    assert_eq!(drop.get_width(), 80);
    assert_eq!(drop.get_height(), 24);
    assert!(!drop.status().showed.get());
}