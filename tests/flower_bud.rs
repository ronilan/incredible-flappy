//! FlowerBud element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::flower_bud::{FlowerBud, FlowerBudOptions};

#[test]
fn flower_bud_default_instantiates() {
    init_tests();

    let bud = FlowerBud::<()>::default();
    assert_eq!(bud.get_handle(), "flower_bud");
    assert_eq!(bud.options.width, 5);
    assert_eq!(bud.options.height, 5);
    assert_eq!(bud.base_color(), 0);
}

#[test]
fn flower_bud_new_stores_dimensions_and_color() {
    init_tests();

    let bud = FlowerBud::<()>::new(FlowerBudOptions {
        width: 7,
        height: 9,
        color: Some(129),
        ..Default::default()
    });
    assert_eq!(bud.get_handle(), "flower_bud");
    assert_eq!(bud.options.width, 7);
    assert_eq!(bud.options.height, 9);
    assert_eq!(bud.base_color(), 129);
}

#[test]
fn flower_bud_resolves_color_from_options_colors() {
    init_tests();

    let colors = [10, 20, 30, 40];
    let bud = FlowerBud::<()>::new(FlowerBudOptions {
        color: None,
        colors,
        ..Default::default()
    });
    assert!(colors.contains(&bud.base_color()));
}
