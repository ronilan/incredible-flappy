//! Score element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::score::{Score, ScoreOptions};

#[test]
fn score_default_instantiates() {
    init_tests();

    let score = Score::<()>::default();
    assert_eq!(score.get_handle(), "score");
    assert_eq!(score.get_value(), 0);
    assert_eq!(score.elements.len(), 1);
}

#[test]
fn score_new_stores_value_and_colors() {
    init_tests();

    let score = Score::<()>::new(ScoreOptions {
        value: 42,
        background: 16,
        foreground: 15,
    });
    assert_eq!(score.get_handle(), "score");
    assert_eq!(score.get_value(), 42);
    assert_eq!(score.options.background, 16);
    assert_eq!(score.options.foreground, 15);
    assert_eq!(score.elements.len(), 1);
}

#[test]
fn score_set_value_updates_value() {
    init_tests();

    let score = Score::<()>::new(ScoreOptions {
        value: 0,
        background: 16,
        foreground: 15,
    });
    score.set_value(7);
    assert_eq!(score.get_value(), 7);
}
