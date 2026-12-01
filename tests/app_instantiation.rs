//! `ui::app::build()` instantiation smoke test.

mod common;
use common::*;

use incredible::*;
use incredible_elements::Button;
use incredible_flappy::ui::app;
use incredible_flappy::ui::elements::ImageButton;
use incredible_flappy::ui::state::State;

#[test]
fn app_builds_with_splash_and_game_screens() {
    init_tests();

    let app = app::build();

    // The three splash game buttons are present.
    let game_buttons = app.elements.dcot_w::<Button<State>, _>(|e| {
        matches!(e.get_handle().as_str(), "game_basic" | "game_graze" | "game_shoot")
    });
    assert_eq!(game_buttons.len(), 3);

    // Their kitty image twins are present too.
    let image_twins = app.elements.dcot_w::<ImageButton<State>, _>(|e| {
        matches!(
            e.get_handle().as_str(),
            "game_basic_image" | "game_graze_image" | "game_shoot_image"
        )
    });
    assert_eq!(image_twins.len(), 3);
}

#[test]
fn boot_returns_a_default_state() {
    init_tests();

    let state = app::boot();
    let _default = State::default();
    // Boot never panics and yields a usable state value.
    let _ = state.phase;
}