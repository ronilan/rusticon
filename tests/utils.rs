use incredible::{Block, Element};
use rusticon::ui::screens::editor::utils;
use rusticon::ui::state::State;

#[test]
fn ideal_palette_index_picks_first_empty_slot() {
    let palette = vec![Some(1), None, Some(3)];
    assert_eq!(utils::ideal_palette_index(0, &palette), 1);
}

#[test]
fn ideal_palette_index_stays_when_full() {
    let palette = vec![Some(1), Some(2)];
    assert_eq!(utils::ideal_palette_index(0, &palette), 0);
    assert_eq!(utils::ideal_palette_index(1, &palette), 1);
}

#[test]
fn set_palette_in_state_updates_slot_and_moves_index() {
    let mut state = State::default();
    state.editor.palette_index = 2;
    state.editor.palette_colors = vec![None, None, None, None];

    utils::set_palette_in_state(&mut state, Some(9));

    assert_eq!(state.editor.palette_colors[2], Some(9));
    // ideal_palette_index moves to the first empty slot (index 0)
    assert_eq!(state.editor.palette_index, 0);
}

#[test]
fn set_palette_in_state_last_slot_stays() {
    let mut state = State::default();
    state.editor.palette_index = 7;
    state.editor.palette_colors = vec![None; 8];

    utils::set_palette_in_state(&mut state, Some(4));

    assert_eq!(state.editor.palette_colors[7], Some(4));
    assert_eq!(state.editor.palette_index, 0);
}

#[test]
fn canvas_look_from_data_renders_colored_and_transparent_cells() {
    let data = vec![Some(1), None, Some(2), None];
    let look = utils::canvas_look_from_data(2, &data);

    let blocks = look.blocks().to_vec();
    assert_eq!(blocks.len(), 2);
    // each row has size*2 columns (char cells are double-width)
    assert_eq!(blocks[0].len(), 4);
    fn ch(b: &Block) -> String {
        b.content.get().map(|c| c.as_str()).unwrap_or_default()
    }
    // colored cells are ' ', transparent cells are ':'. Two screen columns
    // share one logical cell (double width).
    assert_eq!(&ch(&blocks[0][0]), " "); // data[0] = Some(1)
    assert_eq!(&ch(&blocks[0][1]), " "); // data[0] = Some(1)
    assert_eq!(&ch(&blocks[0][2]), ":"); // data[1] = None
    assert_eq!(&ch(&blocks[0][3]), ":"); // data[1] = None
}

#[test]
fn flood_fill_replaces_contiguous_region() {
    let mut data = vec![
        Some(1), Some(1), Some(2),
        Some(1), Some(1), Some(2),
        Some(3), Some(3), Some(3),
    ];

    utils::flood_fill(&mut data, 3, 0, 0, Some(1), Some(7));

    assert_eq!(data[0], Some(7));
    assert_eq!(data[1], Some(7));
    assert_eq!(data[3], Some(7));
    assert_eq!(data[4], Some(7));
    assert_eq!(data[2], Some(2));
    assert_eq!(data[5], Some(2));
    assert_eq!(data[6], Some(3));
}

#[test]
fn canvas_data_from_click_paints_cell() {
    let el = Element::<State>::default();
    let mut data = vec![None; 4 * 4];
    let mut prev = None;

    // mouse at (x=2, y=1) over a 4x4 canvas whose visual origin is (0,0)
    utils::canvas_data_from_click(
        &el,
        4,
        &mut data,
        Some(5),
        2,
        1,
        &mut prev,
        false,
    );

    let row = 1;
    let col = 2 / 2;
    assert_eq!(data[row * 4 + col], Some(5));
    assert_eq!(prev, None);
}

#[test]
fn canvas_data_from_click_remembers_old_before_overwrite() {
    let el = Element::<State>::default();
    let mut data = vec![Some(3); 4 * 4];
    let mut prev = None;

    utils::canvas_data_from_click(
        &el,
        4,
        &mut data,
        Some(5),
        0,
        0,
        &mut prev,
        false,
    );

    assert_eq!(prev, Some(3));
    assert_eq!(data[0], Some(5));
}

#[test]
fn canvas_data_from_click_double_click_flood_fills() {
    let el = Element::<State>::default();
    let mut data = vec![Some(1), Some(1), Some(2), Some(2)];
    let mut prev = Some(2);

    // second click of a double-click restores the prior color then flood-fills
    utils::canvas_data_from_click(
        &el,
        2,
        &mut data,
        Some(9),
        0,
        0,
        &mut prev,
        true,
    );

    // the prior color was written at (0,0), then flood-fill replaced only the
    // cells matching `target` (Some(2)) with the brush (Some(9)); Some(1)
    // cells are left untouched.
    assert_eq!(data, vec![Some(9), Some(1), Some(9), Some(9)]);
    assert_eq!(prev, Some(2));
}
