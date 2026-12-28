//! Pure-Rust native Settings window rendered with `tiny-skia` + `softbuffer` + `winit`.
//! Zero HTML/CSS/webview, zero image files, zero SVG files, zero `.ttf` font files, zero `unsafe`.

use std::num::NonZeroU32;
use std::rc::Rc;

use softbuffer::{Context, Surface};
use tiny_skia::{Pixmap, PixmapPaint, Transform as SkTransform};
use winit::dpi::LogicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes};

use buddy_pet_rs::art::ALL_NAMES;
use buddy_pet_rs::icon::render_app_icon_rgba;
use buddy_pet_rs::settings::{RotateMode, Settings, HOUR_STEPS, MINUTE_STEPS};
use buddy_pet_rs::window::render_portrait;
use buddy_pet_rs::wpf::{measure_text, Brush, Color, DrawingContext, Pen, Point, Rect};

const BG: Color = Color::from_rgb(250, 250, 248); // #FAFAF8 exact CursorBuddy.exe
const CARD: Color = Color::from_rgb(255, 255, 255); // #FFFFFF
const CARD_MUTED: Color = Color::from_rgb(239, 239, 235); // #EFEFEB
const BORDER: Color = Color::from_rgb(227, 227, 223); // #E3E3DF
const BORDER_HOVER: Color = Color::from_rgb(185, 185, 194); // #B9B9C2
const ACCENT: Color = Color::from_rgb(179, 38, 30); // #B3261E exact CursorBuddy.exe
const ACCENT_SOFT: Color = Color::from_rgb(248, 236, 235);
const INK: Color = Color::from_rgb(38, 38, 43); // #26262B
const MUTED: Color = Color::from_rgb(92, 92, 102); // #5C5C66
const SWITCH_OFF: Color = Color::from_rgb(142, 142, 150); // #8E8E96
const DANGER: Color = Color::from_rgb(179, 38, 30);

#[derive(Clone, Debug)]
pub enum UiAction {
    SelectChar(String),
    SetRotate(RotateMode),
    StepInterval(i32),
    ToggleAllCast,
    SetSize(f64),
    SetPointer(bool),
    ToggleSound,
    ToggleFullscreen,
    ToggleStartup,
    TogglePause,
    ShowTricks,
    Quit,
}

pub struct SettingsWindow {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    portraits: Vec<(&'static str, Pixmap)>,
    hits: Vec<(Rect, UiAction)>,
    scroll_y: f64,
    max_scroll: f64,
    cursor: (f64, f64),
    dirty: bool,
    buf: Pixmap,
}

impl SettingsWindow {
    pub fn open(event_loop: &ActiveEventLoop) -> Result<Self, String> {
        let win_icon = winit::window::Icon::from_rgba(render_app_icon_rgba(64), 64, 64).ok();
        let attrs = WindowAttributes::default()
            .with_title("Cursor Buddy settings")
            .with_window_icon(win_icon)
            .with_inner_size(LogicalSize::new(980.0, 680.0))
            .with_min_inner_size(LogicalSize::new(620.0, 420.0));
        let window = Rc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
        let ctx = Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface = Surface::new(&ctx, window.clone()).map_err(|e| e.to_string())?;

        // Render all 38 vector portraits live once (zero image files)
        let portraits = ALL_NAMES
            .iter()
            .map(|&name| (name, render_portrait(name, 88, 84)))
            .collect();

        Ok(Self {
            window,
            surface,
            portraits,
            hits: Vec::new(),
            scroll_y: 0.0,
            max_scroll: 0.0,
            cursor: (-1.0, -1.0),
            dirty: true,
            buf: Pixmap::new(980, 680).expect("settings buffer"),
        })
    }

    pub fn id(&self) -> winit::window::WindowId {
        self.window.id()
    }

    pub fn focus(&self) {
        self.window.focus_window();
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
        self.window.request_redraw();
    }

    pub fn on_resize(&mut self) {
        self.mark_dirty();
    }

    pub fn on_cursor_move(&mut self, x: f64, y: f64) {
        self.cursor = (x, y);
        self.dirty = true;
        self.window.request_redraw();
    }

    pub fn on_scroll(&mut self, dy: f64) {
        let next = (self.scroll_y - dy).clamp(0.0, self.max_scroll);
        if (next - self.scroll_y).abs() > 0.5 {
            self.scroll_y = next;
            self.mark_dirty();
        }
    }

    pub fn on_click(&mut self) -> Option<UiAction> {
        let (mx, my) = self.cursor;
        let hit = self
            .hits
            .iter()
            .rev()
            .find(|(r, _)| mx >= r.x && mx <= r.x + r.width && my >= r.y && my <= r.y + r.height)
            .map(|(_, act)| act.clone());
        if hit.is_some() {
            self.mark_dirty();
        }
        hit
    }

    pub fn render(&mut self, cfg: &Settings, paused: bool, startup: bool) {
        let sz = self.window.inner_size();
        let w = sz.width.max(320);
        let h = sz.height.max(240);
        if self.buf.width() != w || self.buf.height() != h {
            self.buf = Pixmap::new(w, h).expect("resize buffer");
        }
        self.buf.fill(tiny_skia::Color::from_rgba8(BG.r, BG.g, BG.b, 255));
        self.hits.clear();

        let scale = self.window.scale_factor();
        let lw = w as f64 / scale;
        let lh = h as f64 / scale;
        let (mx, my) = (self.cursor.0 / scale, self.cursor.1 / scale);
        let header_h = 64.0;
        let footer_h = 56.0;
        let body_top = header_h;
        let body_bot = (lh - footer_h).max(body_top + 60.0);

        let pad = 20.0;
        let card_w = 108.0;
        let card_h = 114.0;
        let gap = 10.0;
        let cols = (((lw - pad * 2.0 + gap) / (card_w + gap)).floor() as usize).max(2);
        let rows = (ALL_NAMES.len() + cols - 1) / cols;
        let grid_h = rows as f64 * (card_h + gap);
        let options_h = 202.0;
        let total_content = grid_h + options_h + 24.0;
        self.max_scroll = (total_content - (body_bot - body_top)).max(0.0);
        self.scroll_y = self.scroll_y.clamp(0.0, self.max_scroll);

        // Remember hits in physical coords (multiply logical Rect by scale)
        let push_hit = |hits: &mut Vec<(Rect, UiAction)>, r: Rect, act: UiAction| {
            hits.push((
                Rect::new(r.x * scale, r.y * scale, r.width * scale, r.height * scale),
                act,
            ));
        };
        let hovered = |r: Rect| mx >= r.x && mx <= r.x + r.width && my >= r.y && my <= r.y + r.height;

        // --- Scrollable body: character cards + options ---
        let mut draw_cards: Vec<(f64, f64, usize)> = Vec::new();
        {
            let mut pm_mut = self.buf.as_mut();
            let mut dc = DrawingContext::new(&mut pm_mut, SkTransform::from_scale(scale as f32, scale as f32));
            dc.push_clip(&Rect::new(0.0, body_top, lw, body_bot - body_top).into_geom());

            let rotating = cfg.rotate != RotateMode::Off;
            let grid_y0 = body_top + 12.0 - self.scroll_y;
            for (i, &name) in ALL_NAMES.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let x = pad + col as f64 * (card_w + gap);
                let y = grid_y0 + row as f64 * (card_h + gap);
                if y + card_h < body_top - 4.0 || y > body_bot + 4.0 {
                    continue;
                }
                let r = Rect::new(x, y, card_w, card_h);
                let selected = if rotating {
                    cfg.cast.iter().any(|c| c == name)
                } else {
                    name == cfg.colour
                };
                let is_active = name == cfg.colour;
                let bg = if selected { CARD } else { CARD_MUTED };
                let bd = if selected {
                    ACCENT
                } else if hovered(r) {
                    BORDER_HOVER
                } else {
                    BORDER
                };
                dc.draw_rounded_rectangle(
                    Some(&Brush::from_color(bg)),
                    Some(&Pen::round(Brush::from_color(bd), if selected { 2.0 } else { 1.2 })),
                    r,
                    10.0,
                    10.0,
                );
                if rotating {
                    let dot = Rect::new(x + card_w - 22.0, y + 6.0, 16.0, 16.0);
                    let dot_bg = if selected { ACCENT } else { CARD };
                    let dot_bd = if selected { ACCENT } else { SWITCH_OFF };
                    dc.draw_rounded_rectangle(
                        Some(&Brush::from_color(dot_bg)),
                        Some(&Pen::round(Brush::from_color(dot_bd), 1.5)),
                        dot,
                        8.0,
                        8.0,
                    );
                    if selected {
                        let wp = Pen::round(Brush::white(), 1.8);
                        dc.draw_line(&wp, Point::new(dot.x + 3.5, dot.y + 8.5), Point::new(dot.x + 6.8, dot.y + 11.5));
                        dc.draw_line(&wp, Point::new(dot.x + 6.8, dot.y + 11.5), Point::new(dot.x + 12.2, dot.y + 5.0));
                    }
                }
                let fsz = if name.len() > 13 { 9.2 } else { 10.6 };
                let tw = measure_text(name, fsz);
                let ink = if rotating && is_active { ACCENT } else { INK };
                dc.draw_text(name, fsz, &Brush::from_color(ink), Point::new(x + (card_w - tw) * 0.5, y + card_h - 17.0));
                if y >= body_top - 4.0 && y + card_h <= body_bot + 4.0 || (my >= body_top && my <= body_bot) {
                    push_hit(&mut self.hits, r, UiAction::SelectChar(name.to_string()));
                }
                draw_cards.push((x + 10.0, y + 6.0, i));
            }

            // Options section below card grid
            let oy = grid_y0 + grid_h + 14.0;
            let opt_card = Rect::new(pad, oy, lw - pad * 2.0, 172.0);
            dc.draw_rounded_rectangle(
                Some(&Brush::from_color(CARD)),
                Some(&Pen::round(Brush::from_color(BORDER), 1.0)),
                opt_card,
                12.0,
                12.0,
            );
            // Left column: Size + Pointer charm
            let lx = pad + 20.0;
            dc.draw_text("SIZE", 12.5, &Brush::from_color(INK), Point::new(lx, oy + 16.0));
            let sizes = [("SMALL", 0.7), ("MEDIUM", 1.0), ("LARGE", 1.4)];
            let mut sx = lx;
            for (lbl, val) in sizes {
                let active = (cfg.size - val).abs() < 0.05;
                let bw = 88.0;
                let br = Rect::new(sx, oy + 38.0, bw, 32.0);
                draw_pill(&mut dc, br, lbl, active, hovered(br));
                if my >= body_top && my <= body_bot {
                    push_hit(&mut self.hits, br, UiAction::SetSize(val));
                }
                sx += bw + 8.0;
            }
            dc.draw_text("POINTER", 12.5, &Brush::from_color(INK), Point::new(lx, oy + 82.0));
            let mut px = lx;
            for (lbl, themed) in [("THEMED", true), ("NORMAL", false)] {
                let bw = 96.0;
                let br = Rect::new(px, oy + 104.0, bw, 32.0);
                draw_pill(&mut dc, br, lbl, cfg.pointer_charm == themed, hovered(br));
                if my >= body_top && my <= body_bot {
                    push_hit(&mut self.hits, br, UiAction::SetPointer(themed));
                }
                px += bw + 8.0;
            }
            dc.draw_text(
                "MOUSE ONLY - NO NETWORK - NO CURSOR OVERRIDE",
                9.5,
                &Brush::from_color(MUTED),
                Point::new(lx, oy + 148.0),
            );

            // Right column: Toggles
            let rx = (lw * 0.52).max(lx + 300.0);
            let switches = [
                ("SOUNDS", cfg.sound, UiAction::ToggleSound),
                ("HIDE IN FULLSCREEN", cfg.hide_fullscreen, UiAction::ToggleFullscreen),
                ("START AT LOGIN", startup, UiAction::ToggleStartup),
                ("PAUSE (HIDE BUDDY)", paused, UiAction::TogglePause),
            ];
            let mut sy = oy + 26.0;
            for (lbl, on, act) in switches {
                let tr = Rect::new(rx, sy, 280.0, 26.0);
                draw_switch(&mut dc, rx, sy + 2.0, lbl, on);
                if my >= body_top && my <= body_bot {
                    push_hit(&mut self.hits, tr, act);
                }
                sy += 32.0;
            }

            dc.pop();
        }

        // Blit cached live-vector portraits on top of card backgrounds inside body clip
        let clip_top_px = (body_top * scale) as i32;
        let clip_bot_px = (body_bot * scale) as i32;
        for (lx_p, ly_p, idx) in draw_cards {
            let py = (ly_p * scale).round() as i32;
            let ph = (84.0 * scale) as i32;
            if py + ph < clip_top_px || py > clip_bot_px {
                continue;
            }
            let src = &self.portraits[idx].1;
            let paint = PixmapPaint::default();
            let tr = SkTransform::from_scale(scale as f32, scale as f32)
                .pre_translate(lx_p as f32, ly_p as f32);
            self.buf.draw_pixmap(0, 0, src.as_ref(), &paint, tr, None);
        }

        // Redraw solid header and footer chrome so scrolled portraits never bleed over them
        {
            let mut pm_mut = self.buf.as_mut();
            let mut dc = DrawingContext::new(&mut pm_mut, SkTransform::from_scale(scale as f32, scale as f32));
            dc.draw_rectangle(Some(&Brush::from_color(CARD)), None, Rect::new(0.0, 0.0, lw, header_h));
            dc.draw_line(&Pen::round(Brush::from_color(BORDER), 1.0), Point::new(0.0, header_h), Point::new(lw, header_h));

            dc.draw_text("TURN:", 11.5, &Brush::from_color(MUTED), Point::new(pad, 25.0));
            let modes = [
                ("OFF", RotateMode::Off),
                ("MIN", RotateMode::Minutes),
                ("HRS", RotateMode::Hours),
                ("START", RotateMode::Start),
            ];
            let mut bx = pad + 48.0;
            for (lbl, mode) in modes {
                let bw = if lbl.len() > 3 { 62.0 } else { 52.0 };
                let br = Rect::new(bx, 15.0, bw, 32.0);
                draw_pill(&mut dc, br, lbl, cfg.rotate == mode, hovered(br));
                push_hit(&mut self.hits, br, UiAction::SetRotate(mode));
                bx += bw + 6.0;
            }

            if cfg.rotate == RotateMode::Minutes || cfg.rotate == RotateMode::Hours {
                let is_hr = cfg.rotate == RotateMode::Hours;
                let step_val = if is_hr { cfg.every_hours } else { cfg.every_minutes };
                let unit = if is_hr { "HR" } else { "MIN" };
                let dec = Rect::new(bx + 8.0, 15.0, 30.0, 32.0);
                draw_pill(&mut dc, dec, "-", false, hovered(dec));
                push_hit(&mut self.hits, dec, UiAction::StepInterval(-1));
                let lbl = format!("{step_val} {unit}");
                let lw_txt = measure_text(&lbl, 11.5);
                dc.draw_text(&lbl, 11.5, &Brush::from_color(INK), Point::new(bx + 44.0 + (54.0 - lw_txt) * 0.5, 25.0));
                let inc = Rect::new(bx + 102.0, 15.0, 30.0, 32.0);
                draw_pill(&mut dc, inc, "+", false, hovered(inc));
                push_hit(&mut self.hits, inc, UiAction::StepInterval(1));
                bx += 140.0;
            }

            if cfg.rotate != RotateMode::Off {
                let all_lbl = if cfg.cast.len() == ALL_NAMES.len() { "CLEAR" } else { "TICK ALL" };
                let ar = Rect::new(bx + 8.0, 15.0, 86.0, 32.0);
                draw_pill(&mut dc, ar, all_lbl, false, hovered(ar));
                push_hit(&mut self.hits, ar, UiAction::ToggleAllCast);
                let plan = if cfg.cast.len() < 2 {
                    "TICK 2+ BUDDIES".to_string()
                } else {
                    format!("{} TICKED", cfg.cast.len())
                };
                dc.draw_text(&plan, 10.5, &Brush::from_color(MUTED), Point::new(bx + 104.0, 25.0));
            }

            // Footer
            let fy = lh - footer_h;
            dc.draw_rectangle(Some(&Brush::from_color(CARD)), None, Rect::new(0.0, fy, lw, footer_h));
            dc.draw_line(&Pen::round(Brush::from_color(BORDER), 1.0), Point::new(0.0, fy), Point::new(lw, fy));

            let tricks_r = Rect::new(pad, fy + 11.0, 140.0, 34.0);
            draw_pill(&mut dc, tricks_r, "SHOW TRICKS", false, hovered(tricks_r));
            push_hit(&mut self.hits, tricks_r, UiAction::ShowTricks);

            let credit = "MADE WITH LOVE BY @BENZL_EE";
            let cw = measure_text(credit, 10.0);
            dc.draw_text(credit, 10.0, &Brush::from_color(MUTED), Point::new((lw - cw) * 0.5, fy + 22.0));

            let quit_r = Rect::new(lw - pad - 88.0, fy + 11.0, 88.0, 34.0);
            dc.draw_rounded_rectangle(
                Some(&Brush::from_color(if hovered(quit_r) { DANGER } else { CARD_MUTED })),
                Some(&Pen::round(Brush::from_color(if hovered(quit_r) { DANGER } else { BORDER }), 1.2)),
                quit_r,
                8.0,
                8.0,
            );
            let qw = measure_text("QUIT", 11.5);
            dc.draw_text(
                "QUIT",
                11.5,
                &Brush::from_color(if hovered(quit_r) { Color::from_rgb(255, 255, 255) } else { INK }),
                Point::new(quit_r.x + (quit_r.width - qw) * 0.5, quit_r.y + 11.0),
            );
            push_hit(&mut self.hits, quit_r, UiAction::Quit);
        }

        // Present RGBA pixmap into softbuffer `0x00RRGGBB` u32 surface
        if let (Some(nw), Some(nh)) = (NonZeroU32::new(w), NonZeroU32::new(h)) {
            let _ = self.surface.resize(nw, nh);
            if let Ok(mut dst) = self.surface.buffer_mut() {
                let src = self.buf.data();
                for (i, px) in src.chunks_exact(4).enumerate() {
                    if i < dst.len() {
                        dst[i] = ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | (px[2] as u32);
                    }
                }
                let _ = dst.present();
            }
        }
        self.dirty = false;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
}

trait IntoGeom {
    fn into_geom(self) -> buddy_pet_rs::wpf::Geometry;
}
impl IntoGeom for Rect {
    fn into_geom(self) -> buddy_pet_rs::wpf::Geometry {
        buddy_pet_rs::wpf::Geometry::rect(self, 0.0, 0.0)
    }
}

fn draw_pill(dc: &mut DrawingContext, r: Rect, label: &str, active: bool, hover: bool) {
    let bg = if active {
        ACCENT
    } else if hover {
        ACCENT_SOFT
    } else {
        CARD_MUTED
    };
    let bd = if active || hover { ACCENT } else { BORDER };
    let fg = if active { Color::from_rgb(255, 255, 255) } else { INK };
    dc.draw_rounded_rectangle(
        Some(&Brush::from_color(bg)),
        Some(&Pen::round(Brush::from_color(bd), 1.4)),
        r,
        8.0,
        8.0,
    );
    let tw = measure_text(label, 11.2);
    dc.draw_text(label, 11.2, &Brush::from_color(fg), Point::new(r.x + (r.width - tw) * 0.5, r.y + (r.height - 11.2) * 0.5));
}

fn draw_switch(dc: &mut DrawingContext, x: f64, y: f64, label: &str, on: bool) {
    let track = Rect::new(x, y, 38.0, 20.0);
    dc.draw_rounded_rectangle(
        Some(&Brush::from_color(if on { ACCENT } else { SWITCH_OFF })),
        None,
        track,
        10.0,
        10.0,
    );
    let kx = if on { x + 28.0 } else { x + 10.0 };
    dc.draw_ellipse(Some(&Brush::white()), None, Point::new(kx, y + 10.0), 7.5, 7.5);
    dc.draw_text(label, 11.0, &Brush::from_color(INK), Point::new(x + 48.0, y + 4.5));
}

pub fn step_interval(cfg: &mut Settings, delta: i32) {
    if cfg.rotate == RotateMode::Hours {
        let idx = HOUR_STEPS.iter().position(|&v| v == cfg.every_hours).unwrap_or(0) as i32;
        let next = (idx + delta).clamp(0, HOUR_STEPS.len() as i32 - 1) as usize;
        cfg.every_hours = HOUR_STEPS[next];
    } else {
        let idx = MINUTE_STEPS.iter().position(|&v| v == cfg.every_minutes).unwrap_or(0) as i32;
        let next = (idx + delta).clamp(0, MINUTE_STEPS.len() as i32 - 1) as usize;
        cfg.every_minutes = MINUTE_STEPS[next];
    }
}
