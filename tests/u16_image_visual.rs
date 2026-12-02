//! U16Image element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_elements::ImageData;
use incredible_flappy::ui::elements::u16_image::{U16Image, U16ImageOptions};

fn empty_images() -> [ImageData; 10] {
    let empty = ImageData {
        bytes: Vec::new(),
        width_px: 0,
        height_px: 0,
    };
    [
        empty.clone(), empty.clone(), empty.clone(), empty.clone(), empty.clone(),
        empty.clone(), empty.clone(), empty.clone(), empty.clone(), empty,
    ]
}

fn cell(look: &Look, x: usize, y: usize) -> String {
    let blocks = look.blocks();
    if y >= blocks.len() || x >= blocks[y].len() {
        return String::new();
    }
    match blocks[y][x].content.get() {
        Some(bc) => bc.as_str().as_str().to_string(),
        None => String::new(),
    }
}

#[test]
fn visual_u16_image_empty() {
    init_tests();

    let image = U16Image::<()>::new(U16ImageOptions {
        digit_width: 3,
        digit_height: 3,
        digit_images: empty_images(),
    });

    let look = flatten(&image);
    // With empty images, look is sized by digit_width * 1 (for "0") = 3
    assert_eq!(look.width(), 3);
    assert_eq!(look.height(), 3);
}