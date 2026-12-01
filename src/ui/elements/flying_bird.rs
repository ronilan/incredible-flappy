use incredible::*;
use incredible_elements::{FillKind, Rectangle};
use incredible_helpers_styling::*;
use incredible_macros_decl::element;

pub const FLYING_BIRD_WIDTH: usize = 5;
pub const FLYING_BIRD_HEIGHT: usize = 2;

#[derive(Clone, Debug)]
pub struct FlyingBirdOptions {
    pub background: Option<u8>,
    pub dark: u8,
    pub light: u8,
    pub wing_background: u8,
    pub body_background: u8,
    pub belly_background: u8,
}

impl Default for FlyingBirdOptions {
    fn default() -> Self {
        Self {
            background: None,
            dark: 0,
            light: 0,
            wing_background: 0,
            body_background: 0,
            belly_background: 0,
        }
    }
}


element! {
  pub struct FlyingBird<S> {
      options: FlyingBirdOptions = FlyingBirdOptions::default(),
  }
}

impl<S: Clone + PartialEq> FlyingBird<S> {
    pub fn new(options: FlyingBirdOptions) -> Self {
        let mut el = Self::blank();
        el.options = options;

        el.look(Look::from((FLYING_BIRD_WIDTH, FLYING_BIRD_HEIGHT, ' ')))
            .handle("flying_bird");
        if let Some(bg) = el.options.background {
            el.background(Some(Color::Ansi(bg)));
        }

        // Eye.
        let eye = Rectangle::<S>::new();
        eye.width(1)
            .height(1)
            .fill(Some(FillKind::Custom('.')))
            .color(Some(Color::Ansi(el.options.dark)))
            .background(Some(Color::Ansi(el.options.light)))
            .x(3)
            .y(0);
        el.add(eye);

        // Wing.
        let wing = Rectangle::<S>::new();
        wing.width(2)
            .height(1)
            .fill(Some(FillKind::Custom('─')))
            .color(Some(Color::Ansi(el.options.dark)))
            .background(Some(Color::Ansi(el.options.wing_background)))
            .x(3)
            .y(1);
        el.add(wing);

        // Body.
        let body = Rectangle::<S>::new();
        body.width(3)
            .height(1)
            .fill(Some(FillKind::Custom(' ')))
            .background(Some(Color::Ansi(el.options.body_background)))
            .x(0)
            .y(0);
        el.add(body);

        // Belly patch.
        let belly = Rectangle::<S>::new();
        belly
            .width(1)
            .height(1)
            .fill(Some(FillKind::Custom(' ')))
            .background(Some(Color::Ansi(el.options.belly_background)))
            .x(2)
            .y(1);
        el.add(belly);

        // Beak.
        let beak = Rectangle::<S>::new();
        beak.width(2)
            .height(1)
            .fill(Some(FillKind::Custom('>')))
            .color(Some(Color::Ansi(el.options.light)))
            .background(Some(Color::Ansi(el.options.belly_background)))
            .x(0)
            .y(1);
        el.add(beak);


        el
    }
}

impl<S: Clone + PartialEq> Default for FlyingBird<S> {
    fn default() -> Self {
        Self::new(FlyingBirdOptions::default())
    }
}
