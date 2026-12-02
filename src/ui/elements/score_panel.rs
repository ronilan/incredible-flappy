use std::cell::Cell;

use incredible::*;
use incredible_elements::{Frame, FrameKind, FrameStyle, Image, ImageData, Label, LabelOptions};
use incredible_helpers_styling::*;
use incredible_macros_decl::element;

const SCORE_FRAME_PNG: &[u8] = include_bytes!("../../../assets/score_frame.png");

pub const SCORE_PANEL_WIDTH: usize = 16;
pub const SCORE_PANEL_HEIGHT: usize = 5;
/// Resting row, game-relative, for the slid-in score panel.
pub const SCORE_PANEL_REST_Y: isize = 8;
/// Parked row, game-relative, below the 24-row screen for the slide-in.
pub const SCORE_PANEL_PARK_Y: isize = 24;

const MEDALS: [&str; 3] = ["🥇", "🥈", "🥉"];

#[derive(Clone, Debug, Default)]
pub struct ScorePanelState {
    pub score: Cell<u32>,
    pub best: Cell<u32>,
    pub medal: Cell<Option<usize>>,
}

#[derive(Clone, Debug)]
pub struct ScorePanelOptions {
    pub background: Color,
    pub text_color: Color,
    pub label_background: (u8, u8, u8),
    pub frame_image: ImageData,
}

impl Default for ScorePanelOptions {
    fn default() -> Self {
        Self {
            background: Color::Ansi(0),
            text_color: Color::Ansi(0),
            label_background: (0, 0, 0),
            frame_image: ImageData {
                bytes: Vec::new(),
                width_px: 0,
                height_px: 0,
            },
        }
    }
}

element! {
  pub struct ScorePanel<S> {
      options: ScorePanelOptions = ScorePanelOptions::default(),
      internal_state: ScorePanelState = ScorePanelState::default(),
  }
}

impl<S: Clone + PartialEq> ScorePanel<S> {
    pub fn new(options: ScorePanelOptions) -> Self {
        let mut el = Self::blank();
        el.options = options;

        el.look(Look::from((
            SCORE_PANEL_WIDTH,
            SCORE_PANEL_HEIGHT,
            ' ',
        )))
        .background(Some(el.options.background))
        .handle("score_panel");

        let frame_style = FrameStyle::default();
        frame_style.base.kind.set(Some(FrameKind::Double));
        let frame = Frame::<S>::new();
        frame
            .width(SCORE_PANEL_WIDTH)
            .height(SCORE_PANEL_HEIGHT)
            .frame_style(frame_style)
            .color(Some(el.options.text_color))
            .x(el.get_x())
            .y(el.get_y())
            .capture(Capture::all())
            .fused(true);
        frame.handle("score_panel_frame");
        el.add(frame);

        // Kitty-mode image frame over the same box.
        let image = Image::<S>::new();
        image
            .width(SCORE_PANEL_WIDTH)
            .height(SCORE_PANEL_HEIGHT)
            .data(el.options.frame_image.clone())
            .x(el.get_x())
            .y(el.get_y())
            .capture(Capture::all())
            .fused(true);
        image.handle("score_panel_image");
        image.showed(false);
        el.add(image);

        el.refresh();

        el
    }

    /// Rebuilds the score, best and medal rows.
    pub fn refresh(&self) {
        let _ = self.elements.saot::<Label<S>>();
        let rows = [
            format!("Score: {}", self.internal_state.score.get()),
            format!("Best: {}", self.internal_state.best.get()),
            match self.internal_state.medal.get() {
                Some(rank) => format!("Medal: {}", MEDALS[rank.min(2)]),
                None => "Medal: 💩".to_string(),
            },
        ];
        for (i, row) in rows.iter().enumerate() {
            let label = Label::<S>::new(LabelOptions::default());
            let (r, g, b) = self.options.label_background;
            // Must set background when above image as there is nothing but
            // the terminal background to "transparent into".
            label
                .text(row.as_str())
                .color(Some(self.options.text_color))
                .background(Some(Color::rgb(r, g, b)))
                .x(2)
                .y(1 + i as isize)
                .capture(Capture::all().set_style(false))
                .fused(true);
            self.add(label);
        }
        self.draw();
    }
}

impl<S: Clone + PartialEq> ScorePanel<S> {
    /// Sets the run result: this score, the recorded best, and the
    /// medal rank (0 gold, 1 silver, 2 bronze), if any.
    pub fn set_result(&self, score: u32, best: u32, medal: Option<usize>) -> &Self {
        self.internal_state.score.set(score);
        self.internal_state.best.set(best);
        self.internal_state.medal.set(medal);
        self.refresh();
        self
    }
}

impl<S: Clone + PartialEq> Default for ScorePanel<S> {
    fn default() -> Self {
        Self::new(ScorePanelOptions::default())
    }
}
