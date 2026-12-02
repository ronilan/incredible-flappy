//! ScorePanel element visual tests.

mod common;
use common::*;

use incredible::flatten;
use incredible_elements::ImageData;
use incredible_flappy::ui::elements::score_panel::{ScorePanel, ScorePanelOptions};

fn empty_image_data() -> ImageData {
    ImageData {
        bytes: Vec::new(),
        width_px: 0,
        height_px: 0,
    }
}


#[test]
fn visual_score_panel() {
    init_tests();

    let panel = ScorePanel::<()>::new(ScorePanelOptions {
        background: 229.into(),
        text_color: 16.into(),
        label_background: (219, 218, 150),
        frame_image: empty_image_data(),
    });

    let look = flatten(&panel);
    assert_eq!(look.width(), 16);
    assert_eq!(look.height(), 5);
    // Frame + image + 3 labels = 5 elements
    assert_eq!(panel.elements.len(), 5);
}