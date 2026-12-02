//! Pavement element visual tests.

mod common;
use common::*;

use incredible::flatten;
use incredible_flappy::ui::elements::pavement::{Pavement, PavementOptions};


#[test]
fn visual_pavement_segments() {
    init_tests();

    let pavement = Pavement::<()>::new(PavementOptions {
        background: 34,
        width: 10,
        step: 6,
    });

    let look = flatten(&pavement);
    assert_eq!(look.width(), 10);
    assert_eq!(look.height(), 1);
    assert_eq!(pavement.elements.len(), 10);
}