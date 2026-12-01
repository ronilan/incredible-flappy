//! Game screen builder instantiation smoke tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::screens::game::game::{build, build_as};
use incredible_flappy::ui::state::State;

#[test]
fn game_builds_with_the_default_handle() {
    init_tests();

    let game = build();
    assert_eq!(game.get_handle(), "game");
}

#[test]
fn game_build_as_uses_the_given_handle() {
    init_tests();

    let game = build_as("game_shoot");
    assert_eq!(game.get_handle(), "game_shoot");
    let _ = State::default();
}