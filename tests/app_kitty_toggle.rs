//! App `on_key` kitty-toggle coverage test.
//!
//! Isolated binary: the `k`/`K` handler inside `app::build()` gates on
//! `Platform::output_provider().images()`, so this test installs an
//! image-capable provider and redirects HOME to a temp dir so
//! `settings::persist_now` stays sandboxed.

use incredible::*;
use incredible_flappy::ui::app;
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

#[allow(dead_code)]
fn key_event_k() -> EventKey {
    EventKey {
        loop_count: 0,
        key: Key::Char('k'),
        modifiers: vec![],
        repeated: 0,
        timestamp: 0.0,
    }
}

#[test]
fn app_key_k_toggles_kitty() {
    Platform::set_now(|| 0.0);
    Platform::set_output_provider(ImagesOutput);

    let home = std::env::temp_dir().join(format!("flappy-app-{}-{}", std::process::id(), 1));
    unsafe {
        std::env::set_var("HOME", &home);
    }

    let app = app::build();
    let mut state = State::default();

    assert!(!state.kitty);

    app.trigger_on_key(&mut state, &key_event_k());
    assert!(state.kitty);

    // Pressing again toggles back off.
    app.trigger_on_key(&mut state, &key_event_k());
    assert!(!state.kitty);

    let _ = std::fs::remove_dir_all(&home);
}
