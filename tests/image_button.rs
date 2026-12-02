//! ImageButton element instantiation tests.

mod common;
use common::*;

use incredible::*;
use incredible_elements::ImageData;
use incredible_flappy::ui::elements::image_button::{ImageButton, ImageButtonOptions};

fn empty_image_data() -> ImageData {
    ImageData {
        bytes: Vec::new(),
        width_px: 0,
        height_px: 0,
    }
}

#[test]
fn image_button_default_instantiates() {
    init_tests();

    let btn = ImageButton::<()>::default();
    assert_eq!(btn.get_handle(), "image_button");
    assert_eq!(btn.elements.len(), 4);
}

#[test]
fn image_button_new_stores_options() {
    init_tests();

    let img = empty_image_data();
    let btn = ImageButton::<()>::new(ImageButtonOptions {
        normal: img.clone(),
        hovered: img.clone(),
        activated: img.clone(),
        focused: img.clone(),
        height: 3,
    });
    assert_eq!(btn.get_handle(), "image_button");
    assert_eq!(btn.options.height, 3);
    assert_eq!(btn.elements.len(), 4);
}
