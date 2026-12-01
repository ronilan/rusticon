mod common;
use common::*;

use incredible::*;
use incredible_elements::Link;
use rusticon::ui::shared::made_with;
use rusticon::ui::state::State;

#[test]
fn made_with_footer_links_to_incredible() {
    init_tests();
    let footer = made_with::build();

    // A label plus a link.
    assert_eq!(footer.elements().len(), 2);

    let links = footer.elements().cot::<Link<State>>();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].get_url(), "https://www.incredible.rs");
}