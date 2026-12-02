//! Bushing element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::bushing::{Bushing, BushingOptions};

#[test]
fn bushing_default_instantiates() {
    init_tests();

    let bushing = Bushing::<()>::default();
    assert_eq!(bushing.get_handle(), "bushing");
    assert_eq!(bushing.options.segments.len(), 8);
    assert_eq!(bushing.elements.len(), 8);
}

#[test]
fn bushing_new_stores_options_and_segments() {
    init_tests();

    let segments = [9u8; 8];
    let bushing = Bushing::<()>::new(BushingOptions {
        background: 17,
        segments,
    });
    assert_eq!(bushing.get_handle(), "bushing");
    assert_eq!(bushing.options.background, 17);
    assert_eq!(bushing.options.segments, segments);
    assert_eq!(bushing.elements.len(), 8);
}
