//! FlyingCat element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::flying_cat::{FlyingCat, FlyingCatOptions};

#[test]
fn flying_cat_default_instantiates() {
    init_tests();

    let cat = FlyingCat::<()>::default();
    assert_eq!(cat.get_handle(), "flying_cat");
    assert_eq!(cat.options.width_cells, 9);
    assert_eq!(cat.options.height_cells, 3);
    assert_eq!(cat.elements.len(), 3);
}

#[test]
fn flying_cat_new_stores_dimensions() {
    init_tests();

    let cat = FlyingCat::<()>::new(FlyingCatOptions {
        width_cells: 7,
        height_cells: 4,
    });
    assert_eq!(cat.get_handle(), "flying_cat");
    assert_eq!(cat.options.width_cells, 7);
    assert_eq!(cat.options.height_cells, 4);
    assert_eq!(cat.elements.len(), 3);
}
