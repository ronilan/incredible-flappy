//! Sparkle element instantiation tests.

mod common;
use common::*;

use incredible_flappy::ui::elements::sparkle::{Sparkle, SparkleOptions};

#[test]
fn sparkle_default_instantiates_and_is_live() {
    init_tests();

    let sparkle = Sparkle::<()>::default();
    assert!(sparkle.is_live());
}

#[test]
fn sparkle_new_stores_color_and_is_live() {
    init_tests();

    let sparkle = Sparkle::<()>::new(SparkleOptions { color: 231 });
    assert_eq!(sparkle.options.color, 231);
    assert!(sparkle.is_live());
}
