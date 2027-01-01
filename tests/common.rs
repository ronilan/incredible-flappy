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
    Platform::set_now(|| 0.0);
}

#[allow(dead_code)] // only some test binaries build key events
pub fn key_event(key: Key) -> EventKey {
    EventKey {
        loop_count: 0,
        key,
        modifiers: vec![],
        repeated: 0,
        timestamp: 0.0,
    }
}

#[allow(dead_code)] // only some test binaries drive change events
pub fn change_event(changes: &[Change]) -> EventChange {
    EventChange {
        loop_count: 0,
        changes: changes.to_vec(),
        timestamp: 0.0,
    }
}

#[allow(dead_code)] // only some test binaries build mouse events
pub fn click(x: isize, y: isize) -> EventMouse {
    EventMouse {
        loop_count: 0,
        mouse: Mouse::Click,
        modifiers: vec![],
        x,
        y,
        timestamp: 0.0,
        source: PointerSource::Mouse,
        click_count: 1,
    }
}