//! Splash screen builder instantiation smoke tests.

mod common;
use common::*;

use incredible::*;
use incredible_elements::{Button, FramedText, Label};
use incredible_elements_text_fonts::BlockCharsStr;
use incredible_flappy::ui::screens::splash::buttons::build_buttons;
use incredible_flappy::ui::screens::splash::fluffy::build_fluffy;
use incredible_flappy::ui::screens::splash::hint::{build_hint, build_kitty_hint};
use incredible_flappy::ui::screens::splash::image_buttons::build_image_buttons;
use incredible_flappy::ui::screens::splash::kicker::build_kicker;
use incredible_flappy::ui::screens::splash::scenery::build_scenery;
use incredible_flappy::ui::screens::splash::splash::build;
use incredible_flappy::ui::screens::splash::title::build_title;
use incredible_flappy::ui::state::State;

#[test]
fn splash_builds_with_its_handle() {
    init_tests();

    let splash = build();
    assert_eq!(splash.get_handle(), "splash");
}

#[test]
fn title_builds_the_flappy_wordmark() {
    init_tests();

    let title = build_title();
    assert_eq!(title.get_text(), "Flappy");
    assert_eq!(title.get_handle(), "flappy_title");
}

#[test]
fn kicker_builds_the_and_link_pair() {
    init_tests();

    let (the, link) = build_kicker();
    assert_eq!(the.get_text(), "The ");
    assert_eq!(link.get_text(), "Incredible");
}

#[test]
fn buttons_builds_three_game_buttons() {
    init_tests();

    let buttons = build_buttons();
    let handles: Vec<String> = buttons.iter().map(|b| b.get_handle()).collect();
    assert_eq!(handles, vec!["game_basic", "game_graze", "game_shoot"]);
}

#[test]
fn image_buttons_builds_three_twins() {
    init_tests();

    let buttons = build_image_buttons();
    let handles: Vec<String> = buttons.iter().map(|b| b.get_handle()).collect();
    assert_eq!(
        handles,
        vec!["game_basic_image", "game_graze_image", "game_shoot_image"]
    );
}

#[test]
fn hint_builds_the_default_hint_box() {
    init_tests();

    let hint = build_hint();
    assert_eq!(hint.get_handle(), "game_hint");
    let _ = hint.get_text();
}

#[test]
fn kitty_hint_builds_its_label() {
    init_tests();

    let label = build_kitty_hint();
    assert_eq!(label.get_handle(), "kitty_hint");
    let _ = label.get_text();
}

#[test]
fn scenery_builds_its_tile() {
    init_tests();

    let scenery = build_scenery();
    assert_eq!(scenery.get_handle(), "scenery");
}

#[test]
fn fluffy_builds_the_kitty_title() {
    init_tests();

    let fluffy = build_fluffy(20);
    assert_eq!(fluffy.get_handle(), "fluffy_title");
}

#[test]
fn splash_builds_child_labels_and_title() {
    init_tests();

    let splash = build();
    let titles = splash.elements.dcot::<BlockCharsStr<State>>();
    assert_eq!(titles.len(), 1);
    let hints = splash.elements.dcot::<FramedText<State>>();
    assert!(!hints.is_empty());
    let labels = splash.elements.dcot::<Label<State>>();
    assert!(!labels.is_empty());
    let _ = Button::<State>::default();
}