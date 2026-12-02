use incredible::*;
use incredible_elements::{FillKind, Rectangle};
use incredible_helpers_styling::*;
use incredible_macros_decl::element;
use rand::rng;
use rand::seq::IndexedRandom;

pub const FLOWER_BUD_WIDTH: usize = 5;
pub const FLOWER_BUD_HEIGHT: usize = 5;

#[derive(Clone, Debug)]
pub struct FlowerBudOptions {
    pub width: usize,
    pub height: usize,
    pub color: Option<u8>,
    pub colors: [u8; 4],
    pub fg: u8,
}

impl Default for FlowerBudOptions {
    fn default() -> Self {
        Self {
            width: FLOWER_BUD_WIDTH,
            height: FLOWER_BUD_HEIGHT,
            color: None,
            colors: [0; 4],
            fg: 0,
        }
    }
}

element! {
  pub struct FlowerBud<S> {
      options: FlowerBudOptions = FlowerBudOptions::default(),
  }
}

impl<S: Clone + PartialEq> FlowerBud<S> {
    /// The bud's base color, resolved at construction.
    pub fn base_color(&self) -> u8 {
        self.options
            .color
            .unwrap_or(self.options.colors[0])
    }

    pub fn new(options: FlowerBudOptions) -> Self {
        let mut el = Self::blank();
        el.options = options;

        let width = el.options.width;
        let height = el.options.height;
        let base = el.options.color.unwrap_or_else(|| {
            *el.options.colors
                .choose(&mut rng())
                .unwrap_or(&el.options.colors[0])
        });
        el.options.color = Some(base);
        let color = base as i16;

        el.look(Look::from((width, height, ' ')))
            .handle("flower_bud");

        for index in 0..width {
            let h = height - index % 2;
            let col_h = h - usize::from(index == 0 || index == width - 1);
            let bg = (color - (index as i16 - (width - 1) as i16 / 2).abs() * 36).max(0) as u8;
            let fill = if index == width / 2 {
                '.'
            } else if index % 2 == 1 {
                '^'
            } else {
                '*'
            };
            let col = Rectangle::<S>::new();
            col.width(1)
                .height(col_h)
                .fill(Some(FillKind::Custom(fill)))
                .color(Some(Color::Ansi(el.options.fg)))
                .background(Some(Color::Ansi(bg)))
                .x(el.get_x() + index as isize)
                .y(el.get_y() + (height - h) as isize);
            el.add(col);
        }

        el
    }
}

impl<S: Clone + PartialEq> Default for FlowerBud<S> {
    fn default() -> Self {
        Self::new(FlowerBudOptions::default())
    }
}
