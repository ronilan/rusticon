use crate::{
    core::model::{AppPhase, State},
    ui::{APP_HEIGHT, APP_WIDTH},
};
use incredible::*;
use incredible_elements::{FillKind, Rectangle};

pub fn build() -> Rectangle<State> {
    let wrapper: Rectangle<State> = Rectangle::default();
    wrapper
        .x(0)
        .y(1)
        .width(APP_WIDTH)
        .height(APP_HEIGHT.saturating_sub(1))
        .fill(Some(FillKind::Custom(' ')));

    wrapper
        .on_mouse(|el, state, event| {
            if event.mouse == Mouse::Move && el.status().hovered.get() {
                state.editor.picker_mode = false;
            }
        })
        .on_state(|el, state, _event| {
            el.showed(!state.flow.viewport_too_small && state.flow.phase == AppPhase::Main);
        });

    wrapper.add(crate::ui::screens::editor::canvas_8::build());
    wrapper.add(crate::ui::screens::editor::canvas_16::build());

    wrapper.add(crate::ui::screens::editor::color_picker_16::build());
    wrapper.add(crate::ui::screens::editor::color_picker_216::build());
    wrapper.add(crate::ui::screens::editor::color_picker_gray::build());
    wrapper.add(crate::ui::screens::editor::color_picker_empty::build());
    wrapper.add(crate::ui::screens::editor::color_picker_palette::build());

    wrapper.add(crate::ui::screens::editor::label_color_selected::build());
    wrapper.add(crate::ui::screens::editor::color_selected::build());
    wrapper.add(crate::ui::screens::editor::color_candidate::build());
    wrapper.add(crate::ui::screens::editor::label_color_candidate::build());

    wrapper.add(crate::ui::screens::editor::label_new::build());
    wrapper.add(crate::ui::screens::editor::button_8::build());
    wrapper.add(crate::ui::screens::editor::button_16::build());

    wrapper.add(crate::ui::screens::editor::label_end::build());
    wrapper.add(crate::ui::screens::editor::button_save::build());
    wrapper.add(crate::ui::screens::editor::button_exit::build());

    wrapper.showed(false);

    wrapper
}
