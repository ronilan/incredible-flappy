//! FlowerStem element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::flower_stem::{FlowerStem, FlowerStemOptions};

#[test]
fn flower_stem_default_instantiates() {
    init_tests();

    let stem = FlowerStem::<()>::default();
    assert_eq!(stem.get_handle(), "flower_stem");
    assert_eq!(stem.options.height, 6);
}

#[test]
fn flower_stem_new_stores_colors() {
    init_tests();

    let stem = FlowerStem::<()>::new(FlowerStemOptions {
        height: 4,
        stem_color: 34,
        leaf_color: 40,
    });
    assert_eq!(stem.get_handle(), "flower_stem");
    assert_eq!(stem.options.height, 4);
    assert_eq!(stem.options.stem_color, 34);
    assert_eq!(stem.options.leaf_color, 40);
}
