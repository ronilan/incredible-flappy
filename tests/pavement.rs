//! Pavement element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::pavement::{Pavement, PavementOptions};

#[test]
fn pavement_default_instantiates() {
    init_tests();

    let pavement = Pavement::<()>::default();
    assert_eq!(pavement.get_handle(), "pavement");
    assert_eq!(pavement.options.width, 81);
}

#[test]
fn pavement_new_stores_options() {
    init_tests();

    let pavement = Pavement::<()>::new(PavementOptions {
        background: 34,
        width: 40,
        step: 6,
    });
    assert_eq!(pavement.get_handle(), "pavement");
    assert_eq!(pavement.options.background, 34);
    assert_eq!(pavement.options.width, 40);
    assert_eq!(pavement.options.step, 6);
    assert_eq!(pavement.elements.len(), 40);
}
