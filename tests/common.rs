//! Shared test helpers.
//!
//! Only `common.rs` is allowed as a shared module. Each test binary imports it
//! with `mod common; use common::*;`.

use incredible::*;

/// Deterministic output backend so rendering never touches a real terminal.
pub struct MockOutput;

impl PlatformOutput for MockOutput {
    fn output_platform(&self) -> OutputPlatform {
        OutputPlatform::Terminal
    }

    fn is_true_color(&self) -> bool {
        false
    }

    fn size(&self) -> (usize, usize) {
        (80, 24)
    }

    fn draw_blocks(&self, _x: isize, _y: isize, _blocks: &[Vec<Block>]) {}
}

/// Installs the mock platform and pins time for a deterministic test.
pub fn init_tests() {
    Platform::set_output_provider(MockOutput);
    Globals::set_now(|| 0.0);
}