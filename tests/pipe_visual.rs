//! Pipe element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::pipe::{Pipe, PipeOptions};

fn cell(look: &Look, x: usize, y: usize) -> String {
    match look.blocks()[y][x].content.get() {
        Some(bc) => bc.as_str().as_str().to_string(),
        None => String::new(),
    }
}

#[test]
fn visual_pipe_default_height_10() {
    init_tests();

    let pipe = Pipe::<()>::new(PipeOptions {
        background: 34,
        height: 10,
        segments: [34, 35, 35, 35, 34, 34],
    });

    let look = flatten(&pipe);
    assert_eq!(look.width(), 6);
    assert_eq!(look.height(), 10);
    // Each segment should have background color
    for y in 0..10 {
        assert_eq!(look.blocks()[y][0].decor.background.get(), Some(34.into()));
    }
}

#[test]
fn visual_pipe_custom_height() {
    init_tests();

    let pipe = Pipe::<()>::new(PipeOptions {
        background: 42,
        height: 5,
        segments: [42; 6],
    });

    let look = flatten(&pipe);
    assert_eq!(look.width(), 6);
    assert_eq!(look.height(), 5);
}