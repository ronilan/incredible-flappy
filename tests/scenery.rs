//! Scenery element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::scenery::{Scenery, SceneryOptions};

#[test]
fn scenery_default_instantiates() {
    init_tests();

    let scenery = Scenery::<()>::default();
    assert_eq!(scenery.get_handle(), "scenery");
}

#[test]
fn scenery_new_stores_colors_and_children() {
    init_tests();

    let scenery = Scenery::<()>::new(SceneryOptions {
        floor_background: 22,
        bush_background: 34,
        bush_color: 40,
        building_color: 244,
    });
    assert_eq!(scenery.get_handle(), "scenery");
    assert_eq!(scenery.options.floor_background, 22);
    assert_eq!(scenery.options.bush_background, 34);
    assert_eq!(scenery.options.bush_color, 40);
    assert_eq!(scenery.options.building_color, 244);
    assert_eq!(scenery.elements.len(), 3);
}
