//! U16Image element instantiation tests.

mod common;
use common::*;

use incredible::*;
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

#[test]
fn u16_image_new_instantiates_with_default_options() {
    init_tests();

    let image = U16Image::<()>::new(U16ImageOptions::default());
    assert!(image.get_handle().is_empty());
    assert_eq!(image.get_value(), 0);
    assert_eq!(image.elements.len(), 1);
}

#[test]
fn u16_image_new_stores_options() {
    init_tests();

    let image = U16Image::<()>::new(U16ImageOptions {
        digit_width: 5,
        digit_height: 4,
        digit_images: empty_images(),
    });
    assert!(image.get_handle().is_empty());
    assert_eq!(image.options.digit_width, 5);
    assert_eq!(image.options.digit_height, 4);
    assert_eq!(image.options.digit_images.len(), 10);
    assert_eq!(image.get_value(), 0);
}

#[test]
fn u16_image_set_value_updates() {
    init_tests();

    let image = U16Image::<()>::new(U16ImageOptions {
        digit_width: 3,
        digit_height: 3,
        digit_images: empty_images(),
    });
    image.value(123);
    assert_eq!(image.get_value(), 123);
}
