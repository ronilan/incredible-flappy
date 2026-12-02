//! Floor element visual tests.

mod common;
use common::*;

use incredible::flatten;
use incredible_flappy::ui::elements::floor::{Floor, FloorOptions};


#[test]
fn visual_floor() {
    init_tests();

    let floor = Floor::<()>::new(FloorOptions { background: 34 });

    let look = flatten(&floor);
    assert_eq!(look.width(), 80);
    assert_eq!(look.height(), 2);
    // Floor should have background color
    assert_eq!(look.blocks()[0][0].decor.background.get(), Some(34.into()));
}