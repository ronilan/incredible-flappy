//! BoxedTextFont element visual tests.

mod common;
use common::*;

use incredible::{flatten, Look};
use incredible_flappy::ui::elements::boxed_text_font::{BoxedTextFont, BoxedTextFontOptions};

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
fn visual_boxed_text_font() {
    init_tests();

    let font = BoxedTextFont::<()>::new(BoxedTextFontOptions {
        background: 16,
        foreground: 15,
    });
    font.text("Hi");

    let look = flatten(&font);
    assert_eq!(look.height(), 3);
    assert!(look.width() > 0);
    let mut found_h = false;
    let mut found_i = false;
    for row in look.blocks().iter() {
        for block in row.iter() {
            if let Some(bc) = block.content.get() {
                if bc.as_str() == "H" { found_h = true; }
                if bc.as_str() == "i" { found_i = true; }
            }
        }
    }
    assert!(found_h);
    assert!(found_i);
}