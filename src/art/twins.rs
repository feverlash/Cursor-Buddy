#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub const APART: f64 = 27.5;
pub const SMYLE_HAND: f64 = 30.6;
pub const NEONA_HAND: f64 = -(26.2);

pub fn init(art: &mut Art) {
    art.is_twins = true;
    let mut sm = Art::new_base(CharacterKind::SmyleNeona); cat::init(&mut sm); wolf::init(&mut sm); buddy::init(&mut sm); smyle::init(&mut sm); twins_smyle::init(&mut sm);
    let mut ne = Art::new_base(CharacterKind::SmyleNeona); cat::init(&mut ne); wolf::init(&mut ne); buddy::init(&mut ne); neona::init(&mut ne); twins_neona::init(&mut ne);
    art.shout = "SMYLE-NEONA!".to_string(); art.shrink = sm.shrink; art.breadth = 27.5; art.push_reach = sm.push_reach + 27.5; art.paw_height = sm.paw_height; art.push_down = 0.43; art.push_up = 0.68; art.pose = ne.pose.clone();
    art.twins_smyle = Some(Box::new(sm)); art.twins_neona = Some(Box::new(ne));
}

pub fn height(mut p: Vec<f64>, mut moving: bool) -> f64 {
    if !(((p.clone()[(1) as usize].clone() > -(20.0)))) {
        if !(moving) {
            return -(17.0);
        }
        return -(25.0);
    }
    return -(12.0);
}

pub fn hold(mut p: Vec<f64>, arm: &mut i32, mut yaw: f64, mut to: f64, mut height: f64) {
    let mut num: f64 = ((yaw) as f64).sin();
    if (((num) as f64).abs() > 0.12) {
        (*arm) = ((if (((to * num) < 0.0)) { 1 } else { 0 }));
    }
    p[((10 + ((*arm) * 3))) as usize] = (to * ((yaw) as f64).cos());
    p[((11 + ((*arm) * 3))) as usize] = height;
    p[((12 + ((*arm) * 3))) as usize] = ((((((if (((*arm) != 1)) { 1 } else { (-(1)) }))) as f64) * to) * num);
}

pub fn step(art: &mut Art, act: Act, t: f64, moving: bool, run: bool, phase: f64, rest: i32, blink: bool, yaw_target: f64, now: f64, dt: f64) {
    let flag = act == Act::None || act == Act::Meow || act == Act::Loading;
    let (mut act2, mut act3) = (act, act);
    let (mut yt2, mut yt3) = (yaw_target, yaw_target);
    if act == Act::LeftPaw || act == Act::RightPaw {
        if yaw_target.cos() > 0.0 { act2 = Act::None; yt2 = art.rest_yaw; } else { act3 = Act::None; yt3 = std::f64::consts::PI - art.rest_yaw; }
    }
    art.twins_close += ((if flag { 1.0 - art.yaw.sin().abs() } else { 0.0 }) - art.twins_close) * (1.0 - (-dt * 10.0).exp());
    let (cl, rush, combo) = (art.twins_close, art.rush, art.combo);
    if let Some(ref mut sm) = art.twins_smyle { sm.twin_holds = flag; sm.twin_close = cl; sm.rush = rush; sm.combo = combo; sm.v_step(act2, t, moving, run, phase, rest, blink, yt2, now, dt); }
    if let Some(ref mut ne) = art.twins_neona { ne.twin_holds = flag; ne.twin_close = cl; ne.rush = rush; ne.combo = combo; ne.v_step(act3, t, moving, run, phase + 1.2, rest, (now + 1.7) % 3.7 < 0.13, yt3, now + 0.8, dt); art.pose = ne.pose.clone(); art.yaw = ne.yaw; art.hop = ne.hop; art.hearts = ne.hearts; art.spinner = ne.spinner; ne.hearts = 0.0; ne.spinner = 0.0; }
    if let Some(ref mut sm) = art.twins_smyle { sm.hearts = 0.0; sm.spinner = 0.0; }
}
pub fn twin(dc: &mut DrawingContext, t: &mut Art, look_x: f64, look_y: f64, mouth: f64, squash: f64, spin: f64, x: f64, ppu: f64, reuse: bool) {
    t.look_x = look_x; t.look_y = look_y; t.mouth = mouth; t.squash = squash; t.spin = spin;
    dc.push_transform(&Transform::Translate(x, 0.0)); t.v_draw(dc, ppu, reuse); dc.pop();
}
pub fn draw_3(art: &mut Art, dc: &mut DrawingContext, ppu: f64, reuse: bool) {
    let num = 27.5 - 6.8 * art.twins_close;
    let flag = art.yaw.cos() < -0.45;
    let (lx, ly, mo, sq, sp, hop, sh) = (art.look_x, art.look_y, art.mouth, art.squash, art.spin, art.hop, art.shrink);
    if flag { if let Some(ref mut sm) = art.twins_smyle { twin(dc, sm, lx, ly, mo, sq, sp, -num, ppu, reuse); } }
    if let Some(ref mut ne) = art.twins_neona { twin(dc, ne, lx, ly, mo, sq, sp, num, ppu, reuse); }
    if !flag { if let Some(ref mut sm) = art.twins_smyle { twin(dc, sm, lx, ly, mo, sq, sp, -num, ppu, reuse); } }
    let sm_top = art.twins_smyle.as_ref().map(|s| s.q[5]).unwrap_or(0.0);
    let ne_top = art.twins_neona.as_ref().map(|s| s.q[5]).unwrap_or(0.0);
    art.q[4] = 0.0; art.q[5] = sm_top.min(ne_top);
    dc.push_transform(&Transform::Translate(0.0, -hop * sh)); cat::extras(art, dc); dc.pop();
}
