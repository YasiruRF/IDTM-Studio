//! The window *is* the scroll: a torn, stained parchment strung between two
//! wooden rollers, plus the ember "veil" that makes panels assemble out of
//! (and crumble into) drifting motes of light.
//!
//! Everything here is stateless and deterministic: every frame is a pure
//! function of (bounds, progress, seed), so no particle simulation is stored.

use std::time::{Duration, Instant};

use iced::mouse;
use iced::widget::canvas::fill::Rule;
use iced::widget::canvas::{self, Canvas, Event, Fill, Frame, Geometry, Path, Stroke, gradient};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

use crate::theme::{DISPLAY_FONT, PARCH, PARCH_DEEP, TENGWAR_FONT};

/// Roller radius in logical pixels.
pub const ROLLER_R: f32 = 17.0;
/// Gap between the window edge and the roller rod.
const ROLLER_INSET: f32 = 4.0;
/// Height reserved for each roller band in the content layout.
pub const ROLLER_BAND: f32 = ROLLER_INSET + ROLLER_R * 2.0 + 6.0;
/// Horizontal inset of the parchment sheet (the finials stick out past it).
const SHEET_X: f32 = 30.0;

// ---------------------------------------------------------------------------
// Tiny deterministic noise
// ---------------------------------------------------------------------------

fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

/// Uniform 0..1 from integer coordinates and a seed.
fn h01(a: i32, b: i32, seed: u32) -> f32 {
    let v = hash(
        (a as u32).wrapping_mul(73_856_093) ^ (b as u32).wrapping_mul(19_349_663) ^ hash(seed),
    );
    (v & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// Smooth value noise in 0..1.
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(fx), s(fy));
    let a = h01(xi, yi, seed);
    let b = h01(xi + 1, yi, seed);
    let c = h01(xi, yi + 1, seed);
    let d = h01(xi + 1, yi + 1, seed);
    let top = a + (b - a) * u;
    let bot = c + (d - c) * u;
    top + (bot - top) * v
}

fn rgba(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

// ---------------------------------------------------------------------------
// Fade: show/hide state that keeps a panel alive while it crumbles away
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Fade {
    pub shown: bool,
    since: Option<Instant>,
    dur: Duration,
}

impl Fade {
    pub fn new(shown: bool, millis: u64) -> Self {
        Self {
            shown,
            since: None,
            dur: Duration::from_millis(millis),
        }
    }

    fn progress(&self, now: Instant) -> f32 {
        self.since.map_or(1.0, |s| {
            (now.saturating_duration_since(s).as_secs_f32() / self.dur.as_secs_f32()).min(1.0)
        })
    }

    /// Retarget; reversing mid-animation continues from the current reveal.
    pub fn set(&mut self, shown: bool, now: Instant) {
        if self.shown == shown {
            return;
        }
        let p = self.progress(now);
        self.shown = shown;
        let back = self.dur.mul_f32(1.0 - p);
        self.since = Some(now.checked_sub(back).unwrap_or(now));
    }

    pub fn animating(&self, now: Instant) -> bool {
        self.progress(now) < 1.0
    }

    /// 0 = fully hidden, 1 = fully revealed.
    pub fn reveal(&self, now: Instant) -> f32 {
        let p = self.progress(now);
        if self.shown { p } else { 1.0 - p }
    }

    pub fn appearing(&self) -> bool {
        self.shown
    }
}

// ---------------------------------------------------------------------------
// Scroll frame (parchment + rollers). Base layer of the whole window.
// ---------------------------------------------------------------------------

pub struct ScrollFrame<M> {
    /// 0 = rolled shut in the middle, 1 = fully open.
    pub unroll: f32,
    pub title: String,
    pub on_drag: M,
    pub on_maximize: M,
}

impl<M: Clone> ScrollFrame<M> {
    pub fn view<'a>(self) -> Element<'a, M>
    where
        M: 'a,
    {
        Canvas::new(self)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[derive(Default)]
pub struct FrameState {
    last_press: Option<Instant>,
}

fn roller_centres(h: f32, unroll: f32) -> (f32, f32) {
    let mid = h * 0.5;
    let top_final = ROLLER_INSET + ROLLER_R;
    let bot_final = h - ROLLER_INSET - ROLLER_R;
    let top_start = mid - ROLLER_R;
    let bot_start = mid + ROLLER_R;
    (
        top_start + (top_final - top_start) * unroll,
        bot_start + (bot_final - bot_start) * unroll,
    )
}

/// The torn outline of the sheet between two y positions (absolute window y keyed,
/// so tears stay put as the sheet unrolls).
fn sheet_outline(w: f32, y0: f32, y1: f32) -> Vec<Point> {
    let step = 7.0;
    let tear = |y: f32, side: u32| -> f32 {
        let base =
            noise(y * 0.045, side as f32 * 9.1, 11) * 5.0 + noise(y * 0.21, side as f32, 5) * 2.2;
        // a couple of deep bites out of the edges
        let bite_y = if side == 0 { 0.63 } else { 0.27 };
        let d = (y / 900.0 - bite_y).abs() * 900.0;
        let bite = if d < 22.0 {
            (1.0 - d / 22.0).powf(1.6) * 13.0
        } else {
            0.0
        };
        base + bite
    };
    let mut pts = Vec::new();
    let mut y = y0;
    while y < y1 {
        pts.push(Point::new(SHEET_X + tear(y, 0), y));
        y += step;
    }
    pts.push(Point::new(SHEET_X + tear(y1, 0), y1));
    let mut y = y1;
    while y > y0 {
        pts.push(Point::new(w - SHEET_X - tear(y, 1), y));
        y -= step;
    }
    pts.push(Point::new(w - SHEET_X - tear(y0, 1), y0));
    pts
}

fn draw_roller(frame: &mut Frame, w: f32, cy: f32, phase: f32, title: Option<&str>) {
    let r = ROLLER_R;
    let wood = [
        (0.00, Color::from_rgb(0.10, 0.055, 0.03)),
        (0.22, Color::from_rgb(0.33, 0.19, 0.10)),
        (0.42, Color::from_rgb(0.56, 0.36, 0.19)),
        (0.55, Color::from_rgb(0.43, 0.26, 0.13)),
        (0.80, Color::from_rgb(0.22, 0.12, 0.06)),
        (1.00, Color::from_rgb(0.08, 0.045, 0.025)),
    ];
    let mut g = gradient::Linear::new(Point::new(0.0, cy - r), Point::new(0.0, cy + r));
    for (o, c) in wood {
        g = g.add_stop(o, c);
    }
    let rod_x0 = 16.0;
    let rod_x1 = w - 16.0;
    frame.fill(
        &Path::rounded_rectangle(
            Point::new(rod_x0, cy - r),
            Size::new(rod_x1 - rod_x0, r * 2.0),
            6.0.into(),
        ),
        g,
    );

    // Grain lines that sweep around the cylinder as it turns.
    for k in 0..9 {
        let th = phase + k as f32 * 0.71;
        let facing = th.cos();
        if facing <= 0.05 {
            continue;
        }
        let y = cy + r * th.sin() * 0.92;
        let a = 0.22 * facing;
        let wobble = noise(k as f32 * 3.3, 0.0, 3) * 40.0;
        frame.stroke(
            &Path::new(|b| {
                b.move_to(Point::new(rod_x0 + 30.0 + wobble, y));
                b.bezier_curve_to(
                    Point::new(w * 0.33, y - 1.2),
                    Point::new(w * 0.66, y + 1.2),
                    Point::new(rod_x1 - 30.0 - wobble, y),
                );
            }),
            Stroke::default()
                .with_color(Color::from_rgba(0.06, 0.03, 0.01, a))
                .with_width(1.0),
        );
    }
    // Specular sheen.
    frame.fill_rectangle(
        Point::new(rod_x0 + 40.0, cy - r * 0.42),
        Size::new(rod_x1 - rod_x0 - 80.0, 1.6),
        Color::from_rgba(1.0, 0.86, 0.62, 0.16),
    );

    // Gilt collars and finials.
    let gold = |y0: f32, y1: f32| {
        gradient::Linear::new(Point::new(0.0, y0), Point::new(0.0, y1))
            .add_stop(0.0, Color::from_rgb(0.36, 0.24, 0.07))
            .add_stop(0.35, Color::from_rgb(0.93, 0.78, 0.43))
            .add_stop(0.55, Color::from_rgb(0.72, 0.53, 0.20))
            .add_stop(1.0, Color::from_rgb(0.28, 0.17, 0.05))
    };
    for &x in &[SHEET_X - 8.0, w - SHEET_X] {
        frame.fill(
            &Path::rounded_rectangle(
                Point::new(x, cy - r - 2.0),
                Size::new(8.0, r * 2.0 + 4.0),
                2.0.into(),
            ),
            gold(cy - r - 2.0, cy + r + 2.0),
        );
    }
    for &x in &[13.0, w - 13.0] {
        let kr = r * 0.78;
        frame.fill(&Path::circle(Point::new(x, cy), kr), gold(cy - kr, cy + kr));
        frame.stroke(
            &Path::circle(Point::new(x, cy), kr),
            Stroke::default()
                .with_color(Color::from_rgba(0.2, 0.11, 0.03, 0.7))
                .with_width(1.0),
        );
        frame.fill(
            &Path::circle(Point::new(x - 2.5, cy - 3.5), 2.4),
            Color::from_rgba(1.0, 0.95, 0.8, 0.55),
        );
    }

    if let Some(title) = title {
        let txt = |dy: f32, color: Color| canvas::Text {
            content: title.to_string(),
            position: Point::new(w * 0.5, cy + dy),
            color,
            size: 13.0.into(),
            font: DISPLAY_FONT,
            horizontal_alignment: iced::alignment::Horizontal::Center,
            vertical_alignment: iced::alignment::Vertical::Center,
            ..canvas::Text::default()
        };
        frame.fill_text(txt(1.0, Color::from_rgba(0.0, 0.0, 0.0, 0.55)));
        frame.fill_text(txt(0.0, Color::from_rgb(0.90, 0.76, 0.46)));
    }
}

impl<M: Clone> canvas::Program<M> for ScrollFrame<M> {
    type State = FrameState;

    fn update(
        &self,
        state: &mut FrameState,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<M>) {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && let Some(p) = cursor.position_in(bounds)
        {
            let (top, bot) = roller_centres(bounds.height, self.unroll);
            let on_roller =
                (p.y - top).abs() <= ROLLER_R + 3.0 || (p.y - bot).abs() <= ROLLER_R + 3.0;
            if on_roller {
                let now = Instant::now();
                let double = state
                    .last_press
                    .is_some_and(|t| now.duration_since(t) < Duration::from_millis(380));
                state.last_press = Some(now);
                let msg = if double {
                    self.on_maximize.clone()
                } else {
                    self.on_drag.clone()
                };
                return (canvas::event::Status::Captured, Some(msg));
            }
        }
        (canvas::event::Status::Ignored, None)
    }

    fn draw(
        &self,
        _state: &FrameState,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let (w, h) = (bounds.width, bounds.height);
        let (top, bot) = roller_centres(h, self.unroll);
        let phase = (bot - top) / ROLLER_R; // radians turned ≈ arc length / radius

        if bot - top > ROLLER_R * 2.0 + 1.0 {
            let y0 = top + ROLLER_R * 0.4;
            let y1 = bot - ROLLER_R * 0.4;
            let outline = sheet_outline(w, y0, y1);
            let edge = Path::new(|b| {
                b.move_to(outline[0]);
                for p in &outline[1..] {
                    b.line_to(*p);
                }
                b.close();
            });

            // Drop shadow on the desktop.
            for (off, a, wid) in [(6.0, 0.10, 14.0), (3.0, 0.14, 6.0)] {
                frame.with_save(|f| {
                    f.translate(Vector::new(0.0, off));
                    f.stroke(
                        &edge,
                        Stroke::default()
                            .with_color(Color::from_rgba(0.05, 0.02, 0.0, a))
                            .with_width(wid),
                    );
                });
            }

            // Sheet with a burnt hole punched through (even-odd fill).
            let hole_c = Point::new(SHEET_X + 21.0, y0 + (y1 - y0) * 0.42);
            let hole_pts: Vec<Point> = (0..18)
                .map(|i| {
                    let a = i as f32 / 18.0 * std::f32::consts::TAU;
                    let rr = 4.0 + noise(a * 1.7, 2.0, 77) * 3.5;
                    Point::new(hole_c.x + a.cos() * rr * 0.8, hole_c.y + a.sin() * rr * 1.5)
                })
                .collect();
            let show_hole = hole_c.y > y0 + 30.0 && hole_c.y < y1 - 30.0;
            let sheet = Path::new(|b| {
                b.move_to(outline[0]);
                for p in &outline[1..] {
                    b.line_to(*p);
                }
                b.close();
                if show_hole {
                    b.move_to(hole_pts[0]);
                    for p in &hole_pts[1..] {
                        b.line_to(*p);
                    }
                    b.close();
                }
            });
            frame.fill(
                &sheet,
                Fill {
                    style: canvas::Style::Solid(PARCH),
                    rule: Rule::EvenOdd,
                },
            );

            // Age: darkened, scorched edges.
            for (wid, a) in [(46.0, 0.05), (26.0, 0.07), (12.0, 0.11), (4.0, 0.30)] {
                frame.stroke(
                    &edge,
                    Stroke::default()
                        .with_color(rgba(PARCH_DEEP, a))
                        .with_width(wid),
                );
            }
            frame.stroke(
                &edge,
                Stroke::default()
                    .with_color(Color::from_rgba(0.18, 0.08, 0.02, 0.55))
                    .with_width(1.2),
            );
            if show_hole {
                let hole = Path::new(|b| {
                    b.move_to(hole_pts[0]);
                    for p in &hole_pts[1..] {
                        b.line_to(*p);
                    }
                    b.close();
                });
                frame.stroke(
                    &hole,
                    Stroke::default()
                        .with_color(rgba(PARCH_DEEP, 0.25))
                        .with_width(10.0),
                );
                frame.stroke(
                    &hole,
                    Stroke::default()
                        .with_color(Color::from_rgba(0.14, 0.06, 0.01, 0.85))
                        .with_width(1.6),
                );
            }

            // Stains (coffee-ring blooms), scaled to the sheet.
            let sw = w - SHEET_X * 2.0;
            let sh = y1 - y0;
            for i in 0..11 {
                let fx = h01(i, 1, 404);
                let fy = h01(i, 2, 404);
                // keep the heavy ones toward the margins
                let fx = if i % 3 == 0 {
                    fx
                } else if fx < 0.5 {
                    fx * 0.22
                } else {
                    0.78 + fx * 0.22
                };
                let c = Point::new(SHEET_X + fx * sw, y0 + fy * sh);
                let rad = 26.0 + h01(i, 3, 404) * 70.0;
                for k in 0..4 {
                    frame.fill(
                        &Path::circle(c, rad * (1.0 - k as f32 * 0.18)),
                        Color::from_rgba(0.45, 0.28, 0.10, 0.018),
                    );
                }
                frame.stroke(
                    &Path::circle(c, rad),
                    Stroke::default()
                        .with_color(Color::from_rgba(0.42, 0.25, 0.08, 0.05))
                        .with_width(2.0),
                );
            }
            // Foxing.
            for i in 0..90 {
                let fx = h01(i, 5, 909);
                let edge_bias = if fx < 0.5 {
                    fx.powf(2.2)
                } else {
                    1.0 - (1.0 - fx).powf(2.2)
                };
                let c = Point::new(
                    SHEET_X + 10.0 + edge_bias * (sw - 20.0),
                    y0 + h01(i, 6, 909) * sh,
                );
                let r = 0.6 + h01(i, 7, 909) * 1.9;
                frame.fill(
                    &Path::circle(c, r),
                    Color::from_rgba(0.40, 0.22, 0.07, 0.10 + h01(i, 8, 909) * 0.18),
                );
            }

            // Curl shading where the sheet wraps into each roller.
            let band = 28.0;
            let shade_top = gradient::Linear::new(Point::new(0.0, y0), Point::new(0.0, y0 + band))
                .add_stop(0.0, Color::from_rgba(0.16, 0.08, 0.02, 0.42))
                .add_stop(1.0, Color::from_rgba(0.16, 0.08, 0.02, 0.0));
            frame.fill_rectangle(
                Point::new(SHEET_X - 4.0, y0),
                Size::new(w - SHEET_X * 2.0 + 8.0, band),
                shade_top,
            );
            let shade_bot = gradient::Linear::new(Point::new(0.0, y1), Point::new(0.0, y1 - band))
                .add_stop(0.0, Color::from_rgba(0.16, 0.08, 0.02, 0.42))
                .add_stop(1.0, Color::from_rgba(0.16, 0.08, 0.02, 0.0));
            frame.fill_rectangle(
                Point::new(SHEET_X - 4.0, y1 - band),
                Size::new(w - SHEET_X * 2.0 + 8.0, band),
                shade_bot,
            );
        }

        let open = self.unroll > 0.98;
        draw_roller(
            &mut frame,
            w,
            top,
            phase,
            open.then_some(self.title.as_str()),
        );
        draw_roller(&mut frame, w, bot, -phase, None);
        if open {
            // A Tengwar inscription burned into the lower rod.
            frame.fill_text(canvas::Text {
                content: "\u{E000}\u{E055}\u{E011}      \u{E000}\u{E055}\u{E011}      \u{E000}\u{E055}\u{E011}".to_string(),
                position: Point::new(w * 0.5, bot),
                color: Color::from_rgba(0.90, 0.72, 0.40, 0.75),
                size: 15.0.into(),
                font: TENGWAR_FONT,
                horizontal_alignment: iced::alignment::Horizontal::Center,
                vertical_alignment: iced::alignment::Vertical::Center,
                shaping: iced::widget::text::Shaping::Advanced,
                ..canvas::Text::default()
            });
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _s: &FrameState,
        _b: Rectangle,
        _c: mouse::Cursor,
    ) -> mouse::Interaction {
        mouse::Interaction::None
    }
}

// ---------------------------------------------------------------------------
// Veil: ember dissolve that reveals / buries whatever it is stacked over
// ---------------------------------------------------------------------------

pub struct Veil {
    /// 0 = fully covered (hidden), 1 = fully revealed.
    pub reveal: f32,
    /// true: motes converge and ignite; false: cells burn out and ash rises.
    pub appearing: bool,
    pub seed: u32,
}

impl Veil {
    pub fn view<'a, M: 'a>(self) -> Element<'a, M> {
        Canvas::new(self)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Stack `content` under a veil. The stack is always present so the
    /// content's widget state (scroll offsets, focus) survives animations.
    pub fn over<'a, M: 'a>(
        content: Element<'a, M>,
        reveal: f32,
        appearing: bool,
        seed: u32,
    ) -> Element<'a, M> {
        iced::widget::stack![
            content,
            Veil {
                reveal,
                appearing,
                seed
            }
            .view()
        ]
        .into()
    }
}

const CELL: f32 = 9.0;
const GLOW: f32 = 0.09;
const MOTE_LIFE: f32 = 0.16;
const FEATHER: f32 = 0.05;

/// Draw an ember dissolve over `area` of an existing frame. With `with_cover`
/// false only the glow and motes are drawn (a burst of ash, nothing hidden).
pub fn draw_veil(
    frame: &mut Frame,
    area: Rectangle,
    reveal: f32,
    appearing: bool,
    seed: u32,
    with_cover: bool,
) {
    if reveal >= 1.0 {
        return;
    }
    frame.with_save(|frame| {
        frame.translate(Vector::new(area.x, area.y));
        let (w, h) = (area.width, area.height);
        let cols = (w / CELL).ceil() as i32;
        let rows = (h / CELL).ceil() as i32;
        // Over-run the reveal slightly so the glow finishes before we stop drawing.
        let r = reveal * (1.0 + GLOW + FEATHER) - FEATHER;

        let threshold = |cx: i32, cy: i32| -> f32 {
            let x = cx as f32 / cols.max(1) as f32;
            let y = cy as f32 / rows.max(1) as f32;
            let n = noise(cx as f32 * 0.11, cy as f32 * 0.11, seed);
            let sweep = if appearing { x } else { 1.0 - y };
            (0.58 * n + 0.34 * sweep + 0.08 * h01(cx, cy, seed ^ 0x55)).clamp(0.0, 0.999)
        };

        // Cover levels: 0 = clear, 1 = thin smoke, 2 = thick smoke, 3 = solid sheet.
        let mut cover = [
            canvas::path::Builder::new(),
            canvas::path::Builder::new(),
            canvas::path::Builder::new(),
        ];
        let mut glow_hot = canvas::path::Builder::new();
        let mut glow_warm = canvas::path::Builder::new();
        let mut glow_dim = canvas::path::Builder::new();
        let mut char_rim = canvas::path::Builder::new();
        let mut motes: Vec<(Point, f32, f32)> = Vec::new(); // pos, radius, alpha
        let level = |t: f32| -> usize {
            let ahead = t - r;
            if ahead < 0.0 {
                0
            } else if ahead < FEATHER * 0.5 {
                1
            } else if ahead < FEATHER {
                2
            } else {
                3
            }
        };

        for cy in 0..rows {
            let y = cy as f32 * CELL;
            let mut run: Option<(i32, usize)> = None;
            for cx in 0..=cols {
                let lv = if cx < cols {
                    level(threshold(cx, cy))
                } else {
                    0
                };
                if run.is_some_and(|(_, l)| l != lv) {
                    let (s0, l) = run.take().unwrap();
                    cover[l - 1].rectangle(
                        Point::new(s0 as f32 * CELL, y),
                        Size::new((cx - s0) as f32 * CELL, CELL),
                    );
                }
                if lv > 0 && run.is_none() {
                    run = Some((cx, lv));
                }
                if cx == cols {
                    break;
                }
                let t = threshold(cx, cy);
                let x = cx as f32 * CELL;
                let centre = Point::new(x + CELL * 0.5, y + CELL * 0.5);

                // Charred rim right at the burn front.
                if (0.0..0.018).contains(&(t - r)) {
                    char_rim.circle(centre, CELL * 0.75);
                }
                // Ember glow on freshly revealed (or about-to-burn) cells.
                let d = r - t;
                if (0.0..GLOW).contains(&d) {
                    let k = 1.0 - d / GLOW;
                    let target = if k > 0.66 {
                        &mut glow_hot
                    } else if k > 0.33 {
                        &mut glow_warm
                    } else {
                        &mut glow_dim
                    };
                    target.circle(centre, CELL * (0.55 + 0.35 * k));
                }

                // Motes live just beyond the front.
                if h01(cx, cy, seed ^ 0xa1) < 0.075 {
                    let ahead = t - r;
                    if (0.0..MOTE_LIFE).contains(&ahead) {
                        let s = ahead / MOTE_LIFE; // 0 at the front, 1 far away
                        let ang = h01(cx, cy, seed ^ 0x3c) * std::f32::consts::TAU;
                        let dist = 30.0 + h01(cx, cy, seed ^ 0x77) * 90.0;
                        let pos = if appearing {
                            // converge from a swirl toward the cell
                            let a = ang + s * 2.2;
                            Point::new(
                                centre.x + a.cos() * dist * s,
                                centre.y + a.sin() * dist * s * 0.7,
                            )
                        } else {
                            // ash rises and curls away
                            let sway = (s * 7.0 + ang).sin() * 10.0 * s;
                            Point::new(
                                centre.x + sway + ang.cos() * 18.0 * s,
                                centre.y - dist * s * 1.2,
                            )
                        };
                        let alpha = if appearing {
                            (1.0 - s).powf(0.6)
                        } else {
                            1.0 - s
                        };
                        let rad = 0.9 + h01(cx, cy, seed ^ 0x19) * 1.8;
                        motes.push((pos, rad, alpha));
                    }
                }
            }
        }

        let [thin, thick, solid] = cover;
        if with_cover {
            frame.fill(&solid.build(), rgba(PARCH, 0.95));
            frame.fill(&thick.build(), rgba(PARCH, 0.80));
            frame.fill(&thin.build(), rgba(PARCH, 0.55));
        }
        frame.fill(&char_rim.build(), Color::from_rgba(0.30, 0.13, 0.03, 0.16));
        frame.fill(&glow_dim.build(), Color::from_rgba(0.70, 0.28, 0.06, 0.10));
        frame.fill(&glow_warm.build(), Color::from_rgba(0.92, 0.52, 0.15, 0.16));
        frame.fill(&glow_hot.build(), Color::from_rgba(1.0, 0.82, 0.42, 0.26));

        let spark = Color::from_rgb(1.0, 0.84, 0.45);
        let ash = Color::from_rgb(0.45, 0.30, 0.18);
        for (p, rad, a) in motes {
            let core = if appearing {
                spark
            } else {
                mix(spark, ash, 1.0 - a)
            };
            frame.fill(
                &Path::circle(p, rad * 3.0),
                rgba(Color::from_rgb(1.0, 0.62, 0.22), a * 0.16),
            );
            frame.fill(&Path::circle(p, rad), rgba(core, a * 0.95));
        }
    });
}

impl<M> canvas::Program<M> for Veil {
    type State = ();

    fn draw(
        &self,
        _s: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        if self.reveal >= 1.0 {
            return Vec::new();
        }
        let mut frame = Frame::new(renderer, bounds.size());
        draw_veil(
            &mut frame,
            Rectangle::with_size(bounds.size()),
            self.reveal,
            self.appearing,
            self.seed,
            true,
        );
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(&self, _s: &(), _b: Rectangle, _c: mouse::Cursor) -> mouse::Interaction {
        mouse::Interaction::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_reverses_continuously() {
        let t0 = Instant::now();
        let mut f = Fade::new(false, 1000);
        assert_eq!(f.reveal(t0), 0.0);
        f.set(true, t0);
        let mid = t0 + Duration::from_millis(300);
        let before = f.reveal(mid);
        f.set(false, mid);
        assert!(
            (f.reveal(mid) - before).abs() < 0.01,
            "reveal must not jump on reversal"
        );
        assert!(f.animating(mid));
        assert_eq!(f.reveal(mid + Duration::from_millis(1100)), 0.0);
    }

    #[test]
    fn noise_in_range() {
        for i in 0..200 {
            let v = noise(i as f32 * 0.37, i as f32 * 0.11, 9);
            assert!((0.0..=1.0).contains(&v));
        }
    }
}
