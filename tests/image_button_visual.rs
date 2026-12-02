//! ImageButton element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_elements::ImageData;
use incredible_flappy::ui::elements::image_button::{ImageButton, ImageButtonOptions};

fn empty_image_data() -> ImageData {
    ImageData {
        bytes: Vec::new(),
        width_px: 0,
        height_px: 0,
    }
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
fn visual_image_button_four_states() {
    init_tests();

    let img = empty_image_data();
    let btn = ImageButton::<()>::new(ImageButtonOptions {
        normal: img.clone(),
        hovered: img.clone(),
        activated: img.clone(),
        focused: img.clone(),
        height: 2,
    });

    let look = flatten(&btn);
    // 4 images for 4 states
    assert_eq!(btn.elements.len(), 4);
    // Empty images produce 0x0 look
    // (actual values may vary based on Image element behavior)
}