//! Bushes element visual tests.

mod common;
use common::*;

use incredible::flatten;
use incredible_flappy::ui::elements::bushes::{Bushes, BushesOptions};


#[test]
fn visual_bushes_children() {
    init_tests();

    let bushes = Bushes::<()>::new(BushesOptions {
        width: 10,
        bush_background: 34,
        bush_color: 40,
    });

    let look = flatten(&bushes);
    assert_eq!(look.width(), 10);
    assert_eq!(look.height(), 2);
    assert_eq!(bushes.elements.len(), 10);
}