//! DeadCat element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::dead_cat::{DeadCat, DeadCatOptions};

#[test]
fn dead_cat_default_instantiates() {
    init_tests();

    let cat = DeadCat::<()>::default();
    assert_eq!(cat.get_handle(), "dead_cat");
    assert_eq!(cat.options.width_cells, 9);
    assert_eq!(cat.options.height_cells, 3);
    assert_eq!(cat.elements.len(), 1);
}

#[test]
fn dead_cat_new_stores_dimensions() {
    init_tests();

    let cat = DeadCat::<()>::new(DeadCatOptions {
        width_cells: 5,
        height_cells: 2,
    });
    assert_eq!(cat.get_handle(), "dead_cat");
    assert_eq!(cat.options.width_cells, 5);
    assert_eq!(cat.options.height_cells, 2);
    assert_eq!(cat.elements.len(), 1);
}
