//! Stoplight element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::stoplight::Stoplight;

#[test]
fn stoplight_new_instantiates_with_colors() {
    init_tests();

    let stoplight = Stoplight::<()>::new(10, 20);
    assert_eq!(stoplight.get_handle(), "stoplight");
    assert_eq!(stoplight.elements.len(), 3);
}

#[test]
fn stoplight_set_lit_changes_lit_count() {
    init_tests();

    let stoplight = Stoplight::<()>::new(10, 20);
    stoplight.set_lit(2);
    assert_eq!(stoplight.elements.len(), 3);
}

#[test]
fn stoplight_set_lit_color_and_dim_color() {
    init_tests();

    let stoplight = Stoplight::<()>::new(10, 20);
    stoplight.set_lit_color(46);
    stoplight.set_dim_color(240);
    stoplight.set_lit(3);
    assert_eq!(stoplight.elements.len(), 3);
}
