//! Kitty hint mouse-toggle test.
//!
//! Isolated binary: the closure under test reads the platform's image
//! capability, so it installs an image-capable output provider and
//! redirects HOME to a temp dir so persisting settings stays sandboxed.

#![allow(dead_code)] // common helpers unused by this single-test binary

mod common;
use common::*;

use incredible::*;
use incredible_flappy::ui::screens::splash::hint::build_kitty_hint;
use incredible_flappy::ui::state::State;

struct ImagesOutput;

impl PlatformOutput for ImagesOutput {
    fn output_platform(&self) -> OutputPlatform {
        OutputPlatform::Terminal
    }

    fn is_true_color(&self) -> bool {
        false
    }

    fn images(&self) -> bool {
        true
    }

    fn size(&self) -> (usize, usize) {
        (80, 24)
    }

    fn draw_blocks(&self, _x: isize, _y: isize, _blocks: &[Vec<Block>]) {}
}

#[test]
fn kitty_hint_click_toggles_kitty() {
    Platform::set_now(|| 0.0);
    Platform::set_output_provider(ImagesOutput);

    let home = std::env::temp_dir().join(format!("flappy-kitty-{}", std::process::id()));
    // SAFETY: single test in this binary; no other thread reads the environment.
    unsafe { std::env::set_var("HOME", &home) };

    let label = build_kitty_hint();
    let mut state = State::default();
    assert!(!state.kitty);

    label.trigger_on_mouse(&mut state, &click(label.get_x(), label.get_y()));
    assert!(state.kitty);

    let _ = std::fs::remove_dir_all(&home);
}