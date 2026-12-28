//! Pure-Rust, zero-unsafe port of CursorBuddy.exe `CatWindow.cs` physics, state machine & tricks.

use std::collections::VecDeque;
use std::f64::consts::PI;

use crate::art::{Act, Art};
use crate::settings::Settings;
use crate::wpf::{ieee_remainder, DrawingContext, Transform};
use tiny_skia::{Pixmap, Transform as SkTransform};

pub const BOX_SIZE: f64 = 210.0;
pub const GROUND_Y: f64 = 170.0;
const HEAD_TOP: f64 = 104.0;
const FOOT_PAD: f64 = 18.0;

#[derive(Clone, Debug)]
pub enum PendingSound {
    Voice(String),
    Purr,
}

#[derive(Clone, Copy, Debug)]
pub struct MouseRaw {
    pub flags: u16,
    pub wheel: i16,
    pub swapped: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ScreenRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct TickInput {
    pub now: f64,
    pub dpi: f64,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub left_down: bool,
    pub busy_cursor: bool,
    pub fullscreen_active: bool,
    pub area: Option<ScreenRect>,
    pub volume_change: Option<(f32, bool)>,
}

#[derive(Clone, Copy, Debug)]
pub struct TickOutput {
    pub win_x: i32,
    pub win_y: i32,
    pub win_size: u32,
    pub zoom: f64,
    pub hidden: bool,
    pub pace_secs: f64,
    pub should_draw: bool,
}

fn act_length(act: Act) -> f64 {
    // Exact match to CursorBuddy.exe `CatArt.Length(Act)` and `CatWindow.FinishAct` (`Loading = 2.5`).
    match act {
        Act::LeftPaw | Act::RightPaw => 0.42,
        Act::BothPaws => 0.52,
        Act::Purr => 2.6,
        Act::Dizzy => 3.6,
        Act::Stretch => 1.0,
        Act::Meow => 1.0,
        Act::Jump => 0.6,
        Act::Loading => 2.5,
        _ => 0.0,
    }
}

pub struct BuddyState {
    pub art: Art,
    pub cfg: Settings,
    pub paused: bool,
    shown: String,
    area: Option<ScreenRect>,
    lift: f64,
    pace: f64,
    last: f64,
    x: f64,
    y: f64,
    speed: f64,
    phase: f64,
    yaw: f64,
    last_mx: i32,
    last_my: i32,
    down_x: i32,
    down_y: i32,
    last_move: f64,
    meow_until: f64,
    next_fullscreen_check: f64,
    next_blink: f64,
    left_hit: bool,
    right_hit: bool,
    middle_hit: bool,
    asleep: bool,
    hidden: bool,
    moving: bool,
    was_moving: bool,
    loading: bool,
    act: Act,
    was_act: Act,
    act_start: f64,
    squash: f64,
    squash_v: f64,
    roll: f64,
    roll_target: f64,
    dragging: bool,
    pushing: bool,
    drag_vx: f64,
    drag_vy: f64,
    push_dir: f64,
    gentle: VecDeque<f64>,
    hard: VecDeque<f64>,
    shake_dir: i32,
    shake_travel: i32,
    demo: VecDeque<Act>,
    demo_next: f64,
    last_click: f64,
    hops: i32,
    walk_time: f64,
    rng_state: u64,
    pub pending_sounds: Vec<PendingSound>,
    pub fullscreen_flag_due: bool,
}

impl BuddyState {
    pub fn new(cfg: Settings, start_mx: i32, start_my: i32, now: f64) -> Self {
        let shown = cfg.colour.clone();
        let art = Art::make(&shown);
        Self {
            art,
            cfg,
            paused: false,
            shown,
            area: None,
            lift: 0.0,
            pace: -1.0,
            last: now,
            x: start_mx as f64 - 120.0,
            y: start_my as f64 + 30.0,
            speed: 0.0,
            phase: 0.0,
            yaw: 0.45,
            last_mx: start_mx,
            last_my: start_my,
            down_x: start_mx,
            down_y: start_my,
            last_move: now,
            meow_until: -10.0,
            next_fullscreen_check: 0.0,
            next_blink: now + 3.0,
            left_hit: false,
            right_hit: false,
            middle_hit: false,
            asleep: false,
            hidden: false,
            moving: false,
            was_moving: false,
            loading: false,
            act: Act::None,
            was_act: Act::None,
            act_start: now,
            squash: 0.0,
            squash_v: 0.0,
            roll: 0.0,
            roll_target: 0.0,
            dragging: false,
            pushing: false,
            drag_vx: 0.0,
            drag_vy: 0.0,
            push_dir: 0.0,
            gentle: VecDeque::new(),
            hard: VecDeque::new(),
            shake_dir: 0,
            shake_travel: 0,
            demo: VecDeque::new(),
            demo_next: 0.0,
            last_click: -1.0,
            hops: 0,
            walk_time: 0.0,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            pending_sounds: Vec::new(),
            fullscreen_flag_due: true,
        }
    }

    fn next_rand(&mut self) -> f64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        (x as f64) / (u64::MAX as f64)
    }

    fn playful(&self) -> bool {
        self.art.is_playful()
    }

    pub fn apply_settings(&mut self) {
        if self.shown != self.cfg.colour {
            self.shown = self.cfg.colour.clone();
            self.art = Art::make(&self.shown);
        }
    }

    pub fn queue_voice(&mut self) {
        self.pending_sounds.push(PendingSound::Voice(self.cfg.colour.clone()));
    }

    fn queue_purr(&mut self) {
        if self.cfg.sound && self.art.shout.is_empty() {
            self.pending_sounds.push(PendingSound::Purr);
        }
    }

    pub fn handle_raw_mouse(&mut self, ev: MouseRaw, now: f64) {
        if self.paused {
            return;
        }
        let left_mask = if ev.swapped { 4 } else { 1 };
        let right_mask = if ev.swapped { 1 } else { 4 };
        if (ev.flags & left_mask) != 0 {
            self.left_hit = true;
        }
        if (ev.flags & right_mask) != 0 {
            self.right_hit = true;
        }
        if (ev.flags & 0x10) != 0 {
            self.middle_hit = true;
        }
        if (ev.flags & 0x400) != 0 && ev.wheel != 0 {
            self.roll_over(if ev.wheel < 0 { 1 } else { -1 }, now);
        }
        self.pace = 0.0;
    }

    fn roll_over(&mut self, dir: i32, now: f64) {
        if self.act != Act::None && self.act != Act::Roll {
            return;
        }
        self.wake(now);
        if self.act != Act::Stretch {
            if self.act != Act::Roll {
                self.start(Act::Roll, now);
                self.roll = 0.0;
                self.roll_target = 0.0;
            }
            if (self.roll_target - self.roll).abs() < 360.0 {
                let extra = if (self.roll_target - self.roll).abs() > 20.0 { 2.0 } else { 1.0 };
                self.roll_target = ((self.roll / 360.0).round() + (dir as f64) * extra) * 360.0;
            }
        }
    }

    fn start(&mut self, a: Act, now: f64) {
        self.act = a;
        self.act_start = now;
    }

    fn wake(&mut self, now: f64) {
        self.last_move = now;
        if self.asleep {
            self.asleep = false;
            self.start(Act::Stretch, now);
        }
    }

    pub fn meow(&mut self, strength: f64, text: &str, now: f64) {
        let final_text = if !self.art.shout.is_empty() && text != "..." {
            self.art.shout.clone()
        } else {
            text.to_string()
        };
        self.meow_until = now + 1.0;
        self.art.bubble = final_text.clone();
        self.art.bubble_size = strength;
        if self.act == Act::None {
            self.start(Act::Meow, now);
        }
        if self.cfg.sound && final_text != "..." {
            self.queue_voice();
        }
    }

    pub fn show_tricks(&mut self, now: f64) {
        self.demo.clear();
        let list = [
            Act::LeftPaw,
            Act::RightPaw,
            Act::BothPaws,
            Act::Jump,
            Act::Roll,
            Act::Meow,
            Act::Purr,
            Act::Dizzy,
            Act::Loading,
            Act::Stretch,
        ];
        for a in list {
            if a != Act::Jump || self.playful() {
                self.demo.push_back(a);
            }
        }
        self.demo_next = now + 0.6;
        self.pace = 0.0;
    }

    pub fn tick(&mut self, inp: TickInput) -> TickOutput {
        let zoom = self.cfg.scale();
        let s = zoom * inp.dpi;
        let win_size = (BOX_SIZE * s).round().max(16.0) as u32;

        if self.paused {
            self.left_hit = false;
            self.right_hit = false;
            self.middle_hit = false;
            self.dragging = false;
            self.pushing = false;
            self.last = inp.now;
            self.pace = 0.25;
            return TickOutput {
                win_x: (self.x - 105.0 * s).round() as i32,
                win_y: (self.y + self.lift - GROUND_Y * s).round() as i32,
                win_size,
                zoom,
                hidden: true,
                pace_secs: 0.25,
                should_draw: false,
            };
        }

        let dt = (inp.now - self.last).min(0.05);
        self.last = inp.now;
        if dt <= 0.0 {
            return TickOutput {
                win_x: (self.x - 105.0 * s).round() as i32,
                win_y: (self.y + self.lift - GROUND_Y * s).round() as i32,
                win_size,
                zoom,
                hidden: self.hidden,
                pace_secs: self.pace.max(0.016),
                should_draw: false,
            };
        }

        self.fullscreen_flag_due = inp.now >= self.next_fullscreen_check;
        if self.fullscreen_flag_due {
            self.next_fullscreen_check = inp.now + 1.0;
            self.hidden = self.cfg.hide_fullscreen && inp.fullscreen_active;
        }

        if let Some(a) = inp.area {
            let outside = self.area.map_or(true, |cur| {
                inp.mouse_x < cur.left || inp.mouse_x >= cur.right || inp.mouse_y < cur.top || inp.mouse_y >= cur.bottom
            });
            if self.fullscreen_flag_due || outside {
                self.area = Some(a);
            }
        }

        let dx = inp.mouse_x - self.last_mx;
        let dy = inp.mouse_y - self.last_my;
        if dx != 0 || dy != 0 {
            self.wake(inp.now);
        }
        self.last_mx = inp.mouse_x;
        self.last_my = inp.mouse_y;
        self.loading = inp.busy_cursor;

        if !self.demo.is_empty() && self.act == Act::None && inp.now > self.demo_next {
            if let Some(next_act) = self.demo.pop_front() {
                self.last_move = inp.now;
                self.asleep = false;
                match next_act {
                    Act::Roll => self.roll_over(1, inp.now),
                    Act::Meow => self.meow(1.0, "MEOW!", inp.now),
                    other => {
                        self.start(other, inp.now);
                        self.art.combo = 1;
                        if other == Act::Purr {
                            self.queue_purr();
                        }
                    }
                }
            }
        }

        self.buttons(inp.mouse_x, inp.mouse_y, inp.now, inp.dpi, inp.left_down);

        if let Some((level, muted)) = inp.volume_change {
            if !self.hidden {
                self.wake(inp.now);
                if self.act == Act::Stretch {
                    self.act = Act::None;
                }
                if inp.now > self.meow_until - 0.6 {
                    if muted || (level as f64) < 0.005 {
                        self.meow(0.0, "...", inp.now);
                    } else {
                        let txt = if level > 0.66 {
                            "MEOW!"
                        } else if level > 0.33 {
                            "Meow!"
                        } else {
                            "mew"
                        };
                        self.meow(level as f64, txt, inp.now);
                    }
                }
            }
        }

        let near = (inp.mouse_x as f64 - self.x).abs() < (95.0 + self.art.breadth) * s
            && (inp.mouse_y as f64 - self.y).abs() < 115.0 * s;
        self.shaking(dx, inp.now, inp.dpi, near, self.dragging);
        self.finish_act(inp.now, dt);
        self.nuzzle(inp.mouse_x, inp.mouse_y, s, dt);

        if self.dragging && (self.act == Act::None || self.act == Act::Meow) {
            self.push(inp.mouse_x, inp.mouse_y, dx as f64, dy as f64, s, dt);
        } else {
            self.pushing = false;
            self.move_toward(inp.mouse_x as f64, inp.mouse_y as f64, s, dt);
        }

        if !self.asleep
            && !self.moving
            && self.act == Act::None
            && !self.dragging
            && !self.loading
            && inp.now - self.last_move > self.cfg.sleep_after
        {
            self.asleep = true;
        }

        self.animate(inp.mouse_x as f64, inp.mouse_y as f64, s, inp.now, dt);
        self.lift += (self.compute_lift(s) - self.lift) * (1.0 - (-dt * 25.0).exp());

        let active = self.moving
            || self.act != Act::None
            || self.dragging
            || !self.demo.is_empty()
            || inp.now < self.meow_until
            || inp.now - self.last_move < 0.5;
        let pace = if self.hidden {
            0.25
        } else if self.asleep {
            0.06
        } else if active {
            0.016
        } else {
            0.03
        };
        self.pace = pace;

        TickOutput {
            win_x: (self.x - 105.0 * s).round() as i32,
            win_y: (self.y + self.lift - GROUND_Y * s).round() as i32,
            win_size,
            zoom,
            hidden: self.hidden,
            pace_secs: pace,
            should_draw: !self.hidden,
        }
    }

    fn across(&self, at: f64, s: f64) -> f64 {
        let pad = (50.0 + self.art.breadth) * s;
        match self.area {
            Some(a) => at.max(a.left as f64 + pad).min(a.right as f64 - pad),
            None => at,
        }
    }

    fn down(&self, at: f64, s: f64) -> f64 {
        match self.area {
            Some(a) => at.max(a.top as f64 + HEAD_TOP * s).min(a.bottom as f64 - FOOT_PAD * s),
            None => at,
        }
    }

    fn compute_lift(&self, s: f64) -> f64 {
        let Some(a) = self.area else { return 0.0 };
        let top_need = if !self.art.bubble.is_empty() {
            169.0
        } else if self.act == Act::Jump {
            148.0
        } else if self.act == Act::Purr || self.act == Act::Loading || self.loading {
            128.0
        } else if self.moving || self.act == Act::Dizzy {
            118.0
        } else {
            HEAD_TOP
        };
        let bot_pad = if self.act == Act::Roll { 29.0 } else { FOOT_PAD };
        let shift = (a.top as f64 + top_need * s - self.y).max(0.0)
            + (a.bottom as f64 - bot_pad * s - self.y).min(0.0);
        if shift.abs() > 140.0 * s { 0.0 } else { shift }
    }

    fn nuzzle(&mut self, mx: i32, my: i32, s: f64, dt: f64) {
        if self.act == Act::Purr && self.playful() {
            let side = if self.x > mx as f64 { 1.0 } else { -1.0 };
            let tx = self.across(mx as f64 + side * (32.0 + self.art.breadth) * s, s) - self.x;
            let ty = self.down(my as f64 + 52.0 * s, s) - self.y;
            let dist = tx.hypot(ty);
            if dist > 0.5 {
                let step = (dist * (1.0 - (-dt * 7.0).exp())).min(420.0 * s * dt);
                self.x += (tx / dist) * step;
                self.y += (ty / dist) * step;
            }
        }
    }

    fn finish_act(&mut self, now: f64, dt: f64) {
        if self.act == Act::None {
            return;
        }
        if self.act == Act::Roll {
            let diff = self.roll_target - self.roll;
            self.roll += diff.signum() * diff.abs().min(640.0 * dt);
            if (self.roll_target - self.roll).abs() > 0.5 {
                return;
            }
            self.roll = 0.0;
            self.roll_target = 0.0;
        } else if now - self.act_start < act_length(self.act) {
            return;
        }
        if self.act == Act::Jump && self.hops > 0 {
            self.hops -= 1;
            self.art.combo += 1;
            self.squash_v += 2.2;
            self.start(Act::Jump, now);
        } else {
            self.hops = 0;
            self.act = Act::None;
            self.demo_next = now + 0.5;
        }
    }

    fn buttons(&mut self, mx: i32, my: i32, now: f64, dpi: f64, left: bool) {
        if self.left_hit || self.right_hit || self.middle_hit {
            if self.left_hit {
                self.down_x = mx;
                self.down_y = my;
            }
            self.asleep = false;
            self.last_move = now;
            let dbl = self.left_hit && (now - self.last_click < 0.4);
            if self.left_hit {
                self.last_click = now;
            }
            if self.act == Act::Jump {
                if dbl {
                    self.hops = (self.hops + 1).min(2);
                }
            } else if dbl && self.playful() && self.act != Act::Dizzy {
                self.hops = 0;
                self.art.combo = 1;
                self.start(Act::Jump, now);
            } else if self.act != Act::Dizzy {
                let next = if self.middle_hit {
                    Act::BothPaws
                } else if self.right_hit {
                    Act::RightPaw
                } else {
                    Act::LeftPaw
                };
                self.start(next, now);
            }
        }
        self.left_hit = false;
        self.right_hit = false;
        self.middle_hit = false;

        if left && !self.dragging && !self.hidden && ((mx - self.down_x).abs() + (my - self.down_y).abs()) as f64 > 14.0 * dpi {
            self.dragging = true;
            self.push_dir = ((my - self.down_y) as f64).atan2((mx - self.down_x) as f64);
            self.drag_vx = 0.0;
            self.drag_vy = 0.0;
            if self.act == Act::LeftPaw {
                self.act = Act::None;
            }
        }
        if !left {
            self.down_x = mx;
            self.down_y = my;
            self.dragging = false;
            self.pushing = false;
        }
    }

    fn push(&mut self, mx: i32, my: i32, dx: f64, dy: f64, s: f64, dt: f64) {
        let k = 1.0 - (-dt * 18.0).exp();
        self.drag_vx += (dx / dt - self.drag_vx) * k;
        self.drag_vy += (dy / dt - self.drag_vy) * k;
        self.speed = self.drag_vx.hypot(self.drag_vy);
        if self.speed > 60.0 * s {
            let target = self.drag_vy.atan2(self.drag_vx);
            self.push_dir += ieee_remainder(target - self.push_dir, PI * 2.0) * (1.0 - (-dt * 9.0).exp());
        }
        let cx = self.push_dir.cos();
        let sy = self.push_dir.sin();
        let reach = self.art.push_reach;
        let down_k = if sy > 0.0 { self.art.push_down } else { 0.45 + self.art.push_up * sy.powi(4) };
        let tx = self.across(mx as f64 - cx * reach * s, s) - mx as f64;
        let ty = self.down(my as f64 + (self.art.paw_height - sy * reach * down_k) * s, s) - my as f64;
        let follow = 1.0 - (-dt * 13.0).exp();
        let drag_k = if self.pushing { 1.0 } else { 0.6 };
        let old_x = self.x;
        let old_y = self.y;
        let mut ox = self.x - mx as f64 + dx * drag_k;
        let mut oy = self.y - my as f64 + dy * drag_k;
        ox += (tx - ox) * follow;
        oy += (ty - oy) * follow;
        self.x = mx as f64 + ox;
        self.y = my as f64 + oy;
        if (self.across(old_x, s) - old_x).abs() < 1e-6 {
            self.x = self.across(self.x, s);
        }
        if (self.down(old_y, s) - old_y).abs() < 1e-6 {
            self.y = self.down(self.y, s);
        }
        let err = (ox - tx).hypot(oy - ty);
        let moved = (self.x - old_x).hypot(self.y - old_y);
        self.pushing = err < (if self.pushing { 60.0 } else { 22.0 }) * s;
        self.moving = !self.pushing;
        self.phase += (moved / s / 7.0 / self.art.shrink.max(0.1)).min(dt * 20.0);
        self.yaw = if self.pushing || moved < 0.5 {
            self.push_dir
        } else {
            (self.y - old_y).atan2(self.x - old_x)
        };
    }

    fn shaking(&mut self, dx: i32, now: f64, dpi: f64, near: bool, ignore: bool) {
        if dx != 0 {
            let dir = dx.signum();
            if dir != self.shake_dir {
                if self.shake_travel as f64 > 110.0 * dpi {
                    self.hard.push_back(now);
                } else if self.shake_travel as f64 > 10.0 * dpi && near {
                    self.gentle.push_back(now);
                }
                self.shake_dir = dir;
                self.shake_travel = 0;
            }
            self.shake_travel += dx.abs();
        }
        while self.hard.front().map_or(false, |&t| now - t > 1.2) {
            self.hard.pop_front();
        }
        while self.gentle.front().map_or(false, |&t| now - t > 1.3) {
            self.gentle.pop_front();
        }
        if ignore || self.act == Act::Dizzy || self.act == Act::Purr {
            self.hard.clear();
            self.gentle.clear();
        } else if self.hard.len() >= 5 {
            self.start(Act::Dizzy, now);
        } else if self.gentle.len() >= 4 {
            self.start(Act::Purr, now);
            self.queue_purr();
        }
    }

    fn move_toward(&mut self, gx: f64, gy: f64, s: f64, dt: f64) {
        let mut side = if self.x <= gx { -1.0 } else { 1.0 };
        let offset = (54.0 + self.art.breadth) * s;
        if (self.across(gx + side * offset, s) - (gx + side * offset)).abs() > 1e-6 {
            side = -side;
        }
        let tx = self.across(gx + side * offset, s) - self.x;
        let ty = self.down(gy + 34.0 * s, s) - self.y;
        let dist = tx.hypot(ty);
        let can_walk = self.act == Act::None || self.act == Act::Meow;
        self.moving = can_walk && dist > (if self.moving { 3.0 } else { 32.0 }) * s;
        if !self.moving {
            self.speed = 0.0;
            self.walk_time = 0.0;
            return;
        }
        // Walk calmly for the first 1.5 seconds, then run with continuous progressive acceleration.
        self.walk_time += dt;
        let run_t = (self.walk_time - 1.5).max(0.0);
        let sprint = (run_t / 0.5).min(1.0);
        let max_v = (180.0 + 260.0 * run_t + 90.0 * run_t * run_t).min(4500.0) * s;
        let gain = 2.2 + 2.5 * sprint + (0.8 * run_t).min(4.0);
        let target_v = (dist * gain).clamp(45.0 * s, max_v);
        self.speed += (target_v - self.speed) * (1.0 - (-dt * (8.0 + 6.0 * sprint)).exp());
        let step = dist.min(self.speed * dt);
        self.x += (tx / dist) * step;
        self.y += (ty / dist) * step;
        let phase_cap = 12.0 + 14.0 * sprint + 4.0 * run_t.min(3.0);
        self.phase += (step / s / 7.0 / self.art.shrink.max(0.1)).min(dt * phase_cap);
        if dist > 6.0 * s {
            self.yaw = ty.atan2(tx);
        }
    }

    fn animate(&mut self, mx: f64, my: f64, s: f64, now: f64, dt: f64) {
        let playful = self.playful();
        if !self.moving && !self.pushing {
            self.yaw = if matches!(self.act, Act::LeftPaw | Act::RightPaw | Act::BothPaws) {
                if mx > self.x { 0.15 } else { PI - 0.15 }
            } else if mx > self.x {
                self.art.rest_yaw
            } else {
                PI - self.art.rest_yaw
            };
        }
        if now > self.next_blink + 0.13 {
            let r = self.next_rand();
            self.next_blink = now + 2.0 + r * 4.0;
        }
        let idle = now - self.last_move;
        let rest = if self.asleep {
            3
        } else if idle > self.cfg.sleep_after - 10.0 {
            2
        } else if idle > 2.5 {
            1
        } else {
            0
        };
        let eff_act = if self.act != Act::None {
            self.act
        } else if self.pushing {
            Act::Play
        } else if self.loading && !self.asleep {
            Act::Loading
        } else {
            Act::None
        };
        if !self.moving && (eff_act == Act::Loading || (eff_act == Act::None && rest == 1)) {
            self.yaw = if mx > self.x { 1.35 } else { PI - 1.35 };
        }
        if eff_act == Act::Purr && playful {
            self.yaw = if mx > self.x { 0.6 } else { PI - 0.6 };
        }
        let run_ramp = if self.moving { ((self.walk_time - 1.5) / 0.5).clamp(0.0, 1.0) } else { 0.0 };
        self.art.rush = run_ramp.max((self.speed / (550.0 * s)).min(1.0));
        let act_t = if self.asleep && self.act == Act::None {
            idle - self.cfg.sleep_after + 0.01
        } else {
            now - self.act_start
        };
        let running = self.moving && (self.walk_time >= 1.5 || self.speed > 750.0 * s);
        let blink = now > self.next_blink;
        self.art.v_step(eff_act, act_t, self.moving, running, self.phase, rest, blink, self.yaw, now, dt);

        if (self.was_moving && !self.moving) || self.act != self.was_act {
            self.squash_v += 2.2;
        }
        self.was_moving = self.moving;
        self.was_act = self.act;
        self.squash_v += (-260.0 * self.squash - 13.0 * self.squash_v) * dt;
        self.squash += self.squash_v * dt;
        self.art.squash = self.squash + if self.moving { 0.0 } else { 0.012 * (now * (if self.asleep { 1.9 } else { 3.0 })).sin() };
        self.art.spin = if self.act == Act::Roll { self.roll } else { 0.0 };

        let hx = self.x + self.art.pose[4] * self.art.yaw.cos() * self.art.shrink * s;
        let hy = self.y + self.art.pose[5] * self.art.shrink * s;
        let ldx = mx - hx;
        let ldy = my - hy;
        let ldist = (30.0 * s).max(ldx.hypot(ldy));
        self.art.look_x = if eff_act == Act::Loading { 0.0 } else { ldx / ldist };
        self.art.look_y = if eff_act == Act::Loading { -1.0 } else { ldy / ldist };

        let talking = now < self.meow_until;
        if !talking {
            self.art.bubble.clear();
        }
        let target_mouth = if talking && self.art.bubble != "..." {
            0.4 + 0.6 * self.art.bubble_size
        } else if self.act == Act::Stretch || (self.act == Act::Jump && self.art.hop > 0.0) {
            0.8
        } else {
            0.0
        };
        self.art.mouth += (target_mouth - self.art.mouth) * (dt * 18.0).min(1.0);
    }

    pub fn render(&mut self, pixmap: &mut Pixmap, zoom: f64, dpi: f64) {
        pixmap.fill(tiny_skia::Color::TRANSPARENT);
        let scale = zoom * dpi;
        let mut pm_mut = pixmap.as_mut();
        let mut dc = DrawingContext::new(&mut pm_mut, SkTransform::identity());
        dc.push_transform(&Transform::Scale(scale, scale, 0.0, 0.0));
        dc.push_transform(&Transform::Translate(105.0, GROUND_Y));
        self.art.v_draw(&mut dc, scale, true);
        dc.pop();
        dc.pop();
    }
}

/// Renders a crisp portrait matching CursorBuddy.exe `SettingsWindow.Portrait`.
pub fn render_portrait(name: &str, w: u32, h: u32) -> Pixmap {
    let mut art = Art::make(name);
    let yaw = if art.is_wolf { 1.35 } else { 0.6 };
    art.yaw = yaw;
    for i in 0..60 {
        art.v_step(Act::None, 0.0, false, false, 0.0, 0, false, yaw, 1.0 + i as f64 / 60.0, 1.0 / 60.0);
    }
    let mut pm = Pixmap::new(w, h).expect("portrait pixmap");
    let sx = w as f64 / 213.0;
    let sy = h as f64 / 209.0;
    let half = 56.0 + 0.5 * art.breadth;
    let zoom = (106.4 / half) * sx.min(sy);
    let mut pm_mut = pm.as_mut();
    let mut dc = DrawingContext::new(&mut pm_mut, SkTransform::identity());
    dc.push_transform(&Transform::Scale(zoom, zoom, 0.0, 0.0));
    dc.push_transform(&Transform::Translate(half, 100.0 + 0.6 * art.breadth));
    art.v_draw(&mut dc, zoom, true);
    dc.pop();
    dc.pop();
    pm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_starts_at_1_5s_and_keeps_accelerating() {
        let mut b = BuddyState::new(Settings::default(), 0, 0, 0.0);
        let s = b.cfg.scale();
        let dt = 0.05;
        let mut v_1 = 0.0;
        let mut v_2 = 0.0;
        let mut v_3_5 = 0.0;
        let mut v_5 = 0.0;
        for step in 1..=100 {
            // Keep target far ahead so speed is never clamped by arrival distance.
            let gx = b.x + 10_000.0;
            let gy = b.y;
            b.move_toward(gx, gy, s, dt);
            let t = step as f64 * dt;
            if (t - 1.0).abs() < 0.01 {
                v_1 = b.speed;
            } else if (t - 2.0).abs() < 0.01 {
                v_2 = b.speed;
            } else if (t - 3.5).abs() < 0.01 {
                v_3_5 = b.speed;
            } else if (t - 5.0).abs() < 0.01 {
                v_5 = b.speed;
            }
        }
        assert!(v_1 <= 180.0 * s + 1e-3, "should still walk at 1.0s: {v_1}");
        assert!(v_2 > 180.0 * s, "should accelerate after 1.5s: {v_2}");
        assert!(v_3_5 > v_2 * 1.5, "should keep accelerating at 3.5s: {v_2} -> {v_3_5}");
        assert!(v_5 > v_3_5 * 1.4, "should keep accelerating at 5.0s: {v_3_5} -> {v_5}");
    }
}
