//! Floor element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::floor::{Floor, FloorOptions};

#[test]
fn floor_default_instantiates() {
    init_tests();

    let floor = Floor::<()>::default();
    assert_eq!(floor.get_handle(), "floor");
    assert_eq!(floor.options.background, 0);
}

#[test]
fn floor_new_stores_background() {
    init_tests();

    let floor = Floor::<()>::new(FloorOptions { background: 34 });
    assert_eq!(floor.get_handle(), "floor");
    assert_eq!(floor.options.background, 34);
}
