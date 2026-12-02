//! DeadBird element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::dead_bird::{DeadBird, DeadBirdOptions};

#[test]
fn dead_bird_default_instantiates() {
    init_tests();

    let bird = DeadBird::<()>::default();
    assert_eq!(bird.get_handle(), "dead_bird");
    assert_eq!(bird.options.background, None);
}

#[test]
fn dead_bird_new_stores_background() {
    init_tests();

    let bird = DeadBird::<()>::new(DeadBirdOptions {
        background: Some(16),
        ..Default::default()
    });
    assert_eq!(bird.get_handle(), "dead_bird");
    assert_eq!(bird.options.background, Some(16));
}
