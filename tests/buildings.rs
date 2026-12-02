//! Buildings element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::buildings::{Buildings, BuildingsOptions};

#[test]
fn buildings_default_instantiates() {
    init_tests();

    let buildings = Buildings::<()>::default();
    assert_eq!(buildings.get_handle(), "buildings");
    assert_eq!(buildings.options.width, 80);
}

#[test]
fn buildings_new_stores_color_and_width() {
    init_tests();

    let buildings = Buildings::<()>::new(BuildingsOptions {
        color: 244,
        width: 40,
    });
    assert_eq!(buildings.get_handle(), "buildings");
    assert_eq!(buildings.options.color, 244);
    assert_eq!(buildings.options.width, 40);
}
