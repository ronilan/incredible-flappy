//! FlyingBird element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::flying_bird::{FlyingBird, FlyingBirdOptions};

#[test]
fn flying_bird_default_instantiates() {
    init_tests();

    let bird = FlyingBird::<()>::default();
    assert_eq!(bird.get_handle(), "flying_bird");
    assert_eq!(bird.options.background, None);
}

#[test]
fn flying_bird_new_stores_colors() {
    init_tests();

    let bird = FlyingBird::<()>::new(FlyingBirdOptions {
        background: Some(16),
        dark: 16,
        light: 231,
        wing_background: 160,
        body_background: 220,
        belly_background: 214,
    });
    assert_eq!(bird.get_handle(), "flying_bird");
    assert_eq!(bird.options.background, Some(16));
    assert_eq!(bird.options.dark, 16);
    assert_eq!(bird.options.light, 231);
    assert_eq!(bird.options.wing_background, 160);
    assert_eq!(bird.options.body_background, 220);
    assert_eq!(bird.options.belly_background, 214);
}
