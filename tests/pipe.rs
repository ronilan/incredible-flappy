//! Pipe element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::elements::pipe::{Pipe, PipeOptions};

#[test]
fn pipe_default_instantiates() {
    init_tests();

    let pipe = Pipe::<()>::default();
    assert_eq!(pipe.get_handle(), "pipe");
    assert_eq!(pipe.options.height, 10);
    assert_eq!(pipe.options.segments.len(), 6);
    assert_eq!(pipe.elements.len(), 6);
}

#[test]
fn pipe_new_stores_options_and_segments() {
    init_tests();

    let segments = [1u8, 2, 3, 4, 5, 6];
    let pipe = Pipe::<()>::new(PipeOptions {
        background: 42,
        height: 8,
        segments,
    });
    assert_eq!(pipe.get_handle(), "pipe");
    assert_eq!(pipe.options.background, 42);
    assert_eq!(pipe.options.height, 8);
    assert_eq!(pipe.options.segments, segments);
    assert_eq!(pipe.elements.len(), 6);
}

#[test]
fn pipe_default_height_is_pipe_height() {
    init_tests();

    let pipe = Pipe::<()>::default();
    assert_eq!(pipe.options.height, 10);
}
