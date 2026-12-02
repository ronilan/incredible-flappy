//! Bushes element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::bushes::{Bushes, BushesOptions};

#[test]
fn bushes_default_instantiates() {
    init_tests();

    let bushes = Bushes::<()>::default();
    assert_eq!(bushes.get_handle(), "bushes");
    assert_eq!(bushes.options.width, 80);
    assert_eq!(bushes.elements.len(), 80);
}

#[test]
fn bushes_new_stores_options_and_children() {
    init_tests();

    let bushes = Bushes::<()>::new(BushesOptions {
        width: 10,
        bush_background: 34,
        bush_color: 40,
    });
    assert_eq!(bushes.get_handle(), "bushes");
    assert_eq!(bushes.options.width, 10);
    assert_eq!(bushes.options.bush_background, 34);
    assert_eq!(bushes.options.bush_color, 40);
    assert_eq!(bushes.elements.len(), 10);
}
