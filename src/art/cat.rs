#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub const EDGE: f64 = 3.2;
pub const DOWN: f64 = 0.34;
pub const TALL: f64 = 0.94;
pub const HEAD_SIZE: f64 = 0.94;
pub static STAND: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(15.0), -(28.0), 11.0, -(29.0), 20.0, -(50.0), -(19.0), 0.0, -(15.0), 0.0, 13.0, 0.0, 17.0, 0.0, -(38.0), -(21.0), -(46.0), -(43.0), -(34.0), -(61.0), 14.0, 13.5, 0.0]);
pub static SIT: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(3.0), -(23.0), 1.0, -(41.0), 3.0, -(64.0), -(8.0), 0.0, -(2.0), 0.0, 6.0, 0.0, 9.0, 0.0, -(20.0), -(2.0), -(34.0), -(6.0), -(36.0), -(27.0), 20.5, 13.5, 0.0]);
pub static LIE: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(13.0), -(18.0), 8.0, -(16.0), 17.0, -(30.0), -(8.0), -(4.0), 0.0, -(4.0), 12.0, -(4.0), 22.0, -(4.0), -(44.0), -(6.0), -(26.0), 4.0, 8.0, -(3.0), 19.0, 16.0, 0.0]);
pub static SLEEP: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(13.0), -(18.0), 8.0, -(16.0), 17.0, -(21.0), -(8.0), -(4.0), 0.0, -(4.0), 12.0, -(4.0), 22.0, -(4.0), -(44.0), -(6.0), -(26.0), 4.0, 8.0, -(3.0), 19.0, 16.0, 10.0]);
pub static STRETCH: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(17.0), -(32.0), 10.0, -(17.0), 24.0, -(27.0), -(22.0), 0.0, -(11.0), 0.0, 34.0, 0.0, 44.0, 0.0, -(32.0), -(52.0), -(40.0), -(66.0), -(26.0), -(80.0), 16.0, 14.0, -(6.0)]);
pub static PUSH: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(20.0), -(29.0), 9.0, -(25.0), 16.0, -(45.0), -(25.0), 0.0, -(19.0), 0.0, 32.0, -(11.0), 34.0, -(12.0), -(44.0), -(24.0), -(52.0), -(47.0), -(41.0), -(68.0), 14.0, 13.0, 3.0]);
pub static REAR: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(12.0), -(22.0), 2.0, -(35.0), 3.0, -(62.0), -(18.0), 0.0, -(6.0), 0.0, 30.0, -(46.0), 32.0, -(42.0), -(36.0), -(14.0), -(48.0), -(30.0), -(44.0), -(52.0), 18.0, 16.0, -(14.0)]);
pub static SLAM: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(17.0), -(27.0), 11.0, -(19.0), 24.0, -(35.0), -(23.0), 0.0, -(11.0), 0.0, 44.0, 0.0, 48.0, 0.0, -(36.0), -(38.0), -(46.0), -(58.0), -(36.0), -(76.0), 16.0, 15.0, 9.0]);
pub static BALL: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(5.0), -(21.0), 6.0, -(21.0), 11.0, -(25.0), -(8.0), -(8.0), 0.0, -(6.0), 8.0, -(6.0), 14.0, -(10.0), -(26.0), -(8.0), -(14.0), 2.0, 10.0, -(3.0), 20.0, 19.0, 24.0]);
pub static FALLEN: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(15.0), -(16.0), 6.0, -(14.0), 30.0, -(21.0), -(27.0), -(37.0), -(17.0), -(42.0), -(3.0), -(42.0), 6.0, -(38.0), -(38.0), -(6.0), -(50.0), -(1.0), -(62.0), -(5.0), 17.0, 15.0, 8.0]);
pub static FOOT_Z: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(9.5), 9.5, -(9.5), 9.5]);
pub static PINK: LazyLock<Brush> = LazyLock::new(|| Brush::hot_pink());
pub static TONGUE: LazyLock<Brush> = LazyLock::new(|| Brush::indian_red());
pub static DARK: LazyLock<Brush> = LazyLock::new(|| Brush::from_color(Color::from_rgb((20) as u8, (20) as u8, (22) as u8)));
pub static GOLD: LazyLock<Brush> = LazyLock::new(|| Brush::from_color(Color::from_rgb((246) as u8, (190) as u8, (50) as u8)));
pub static SHADOW: LazyLock<Brush> = LazyLock::new(|| cat::soft_shadow());

pub fn init(art: &mut Art) {
    art.pose = cat::SIT.clone();
    art.yaw = 1.35;
    art.rush = -(1.0);
    art.ear = vec![0.0; (2) as usize];
    art.ear_v = vec![0.0; (2) as usize];
    art.colours = get_palette(&("Cat Black".to_string()));
    art.bubble_size = 1.0;
    art.shrink = 1.0;
    art.push_reach = 45.0;
    art.paw_height = 18.0;
    art.push_down = 0.64;
    art.push_up = 1.0;
    art.rest_yaw = 0.8;
    art.impact_at = 56.0;
    art.q = vec![0.0; (23) as usize];
    art.cos = 1.0;
    art.pose_v = vec![0.0; (23) as usize];
    art.head_cos = 1.0;
    art.tilt_cos = 1.0;
    art.parts = Vec::new();
    art.softness = Vec::new();
    art.white_face = Vec::new();
    art.white_body = Vec::new();
    art.skull = Vec::new();
}

pub fn soft_shadow() -> Brush { Brush::radial(Color::from_argb(75, 0, 0, 0), Color::from_argb(0, 0, 0, 0), &[(0.5, Color::from_argb(50, 0, 0, 0))]) }
pub fn line(b: Brush, w: f64) -> Pen { let mut p = Pen::new(Some(b), w); p.cap = tiny_skia::LineCap::Round; p.join = tiny_skia::LineJoin::Round; p }
pub fn curve(mut a: Point, mut c1: Point, mut c2: Point, mut b: Point) -> Geometry {
    let mut stream_geometry: Geometry = Geometry::Empty;
    let mut stream_geometry_context: Vec<PathCmd> = Vec::new();
    stream_geometry_context.push(PathCmd::MoveTo(a, false));
    stream_geometry_context.push(PathCmd::CubicTo(c1, c2, b));
    stream_geometry = Geometry::stream(stream_geometry_context.clone(), FillRule::EvenOdd);
    return stream_geometry.clone();
}

pub fn triangle(mut a: Point, mut b: Point, mut c: Point) -> Geometry {
    let mut stream_geometry: Geometry = Geometry::Empty;
    let mut stream_geometry_context: Vec<PathCmd> = Vec::new();
    stream_geometry_context.push(PathCmd::MoveTo(a, true));
    stream_geometry_context.push(PathCmd::LineTo(b));
    stream_geometry_context.push(PathCmd::LineTo(c));
    stream_geometry = Geometry::stream(stream_geometry_context.clone(), FillRule::EvenOdd);
    return stream_geometry.clone();
}

pub fn eye_fn(art: &mut Art, dc: &mut DrawingContext, mut s: i32) {
    let mut num: f64 = ((0.46) as f64).cos();
    let mut num2: f64 = (((s) as f64) * ((0.46) as f64).sin());
    if (cat::facing(art, num, 0.0, num2) < 0.1) {
        return;
    }
    let mut mid: Point = cat::on_head(art, ((16.8 * num) + 0.6), -(1.5), (19.5 * num2));
    let mut w: f64 = ((1.0) as f64).min(((((((art.head_sin * num) + (art.head_cos * num2))) as f64).abs() + 0.06)) as f64);
    let mut num3: f64 = ((((art.tilt_sin * art.head_cos)) as f64).atan2((art.tilt_cos) as f64) * 0.6);
    let mut lc: f64 = ((num3) as f64).cos();
    let mut ln: f64 = ((num3) as f64).sin();
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut mid = mid.clone(); let mut w = w.clone(); let mut lc = lc.clone(); let mut ln = ln.clone(); Rc::new(move |u: f64, v: f64| {cat::p(((mid.x + ((u * w) * lc)) - (v * ln)), ((mid.y + ((u * w) * ln)) + (v * lc)))}) };
    let mut stream_geometry: Geometry = Geometry::Empty;
    let mut stream_geometry_context: Vec<PathCmd> = Vec::new();
    if art.swirl {
        stream_geometry_context.push(PathCmd::MoveTo(func.clone()(0.0, 0.0), false));
        {
            let mut num4: i32 = 1;
            while (num4 <= 26) {
                stream_geometry_context.push(PathCmd::LineTo(func.clone()((((((((num4) as f64) * 0.5)) as f64).cos() * ((num4) as f64)) * 0.21), (((((((num4) as f64) * 0.5)) as f64).sin() * ((num4) as f64)) * 0.21))));
                { let _o = num4; num4 += 1; _o };
            }
        }
    } else if art.closed {
        let mut num5: f64 = ((((if (!(art.happy)) { 1 } else { (-(1)) }))) as f64);
        stream_geometry_context.push(PathCmd::MoveTo(func.clone()(-(5.0), (0.0 - num5)), false));
        {
            let mut num6: i32 = 1;
            while (num6 <= 10) {
                let mut num7: f64 = (-(1.0) + (((num6) as f64) / 5.0));
                stream_geometry_context.push(PathCmd::LineTo(func.clone()((num7 * 5.0), (num5 * ((2.6 - ((3.6 * num7) * num7)))))));
                { let _o = num6; num6 += 1; _o };
            }
        }
    } else {
        stream_geometry_context.push(PathCmd::MoveTo(func.clone()(4.6, 0.0), true));
        {
            let mut num8: i32 = 1;
            while (num8 < 32) {
                stream_geometry_context.push(PathCmd::LineTo(func.clone()((4.6 * ((((((num8) as f64) * std::f64::consts::PI) / 16.0)) as f64).cos()), (4.8 * ((((((num8) as f64) * std::f64::consts::PI) / 16.0)) as f64).sin()))));
                { let _o = num8; num8 += 1; _o };
            }
        }
    }
    stream_geometry = Geometry::stream(stream_geometry_context.clone(), FillRule::EvenOdd);
    dc.draw_geometry((if ((art.swirl || art.closed)) { None } else { art.colours.pupil.clone() }).as_ref(), Some(&({ let _ha102 = (if ((((art.closed || art.swirl)) && art.colours.pupil.is_some())) { art.colours.pupil.clone().unwrap() } else { art.colours.clone().eye }); let _ha103 = (if art.swirl { 1.5 } else { 1.9 }); cat::line(_ha102, _ha103) })), &(stream_geometry.clone()));
}

pub fn path(p: &[Point]) -> Geometry {
    let mut stream_geometry: Geometry = Geometry::Empty;
    let mut stream_geometry_context: Vec<PathCmd> = Vec::new();
    stream_geometry_context.push(PathCmd::MoveTo(p[(0) as usize].clone(), false));
    {
        let mut i: i32 = 1;
        while (i < ((p.len() as i32) - 1)) {
            stream_geometry_context.push(PathCmd::QuadTo(p[(i) as usize].clone(), (if ((i == ((p.len() as i32) - 2))) { p[((i + 1)) as usize].clone() } else { cat::p((((p[(i) as usize].clone().x + p[((i + 1)) as usize].clone().x)) / 2.0), (((p[(i) as usize].clone().y + p[((i + 1)) as usize].clone().y)) / 2.0)) })));
            { let _o = i; i += 1; _o };
        }
    }
    stream_geometry = Geometry::stream(stream_geometry_context.clone(), FillRule::EvenOdd);
    return stream_geometry.clone();
}

pub fn p(mut x: f64, mut y: f64) -> Point {
    return Point::new(x, y);
}

pub fn spring(mut x: f64, v: &mut f64, mut w: f64, mut dt: f64) -> f64 {
    let mut num: f64 = ((*v) + (w * x));
    let mut num2: f64 = (((((0.0 - w)) * dt)) as f64).exp();
    (*v) = ((((*v) - ((w * num) * dt))) * num2);
    return (((x + (num * dt))) * num2);
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    dt = ((dt) as f64).max((0.0001) as f64);
    let mut blend: f64 = 14.0;
    let mut turn: f64 = 11.0;
    let mut yaw_speed: f64 = 0.0;
    let mut closed: bool = blink;
    let mut happy: bool = false;
    { let _av = 0.0; art.spinner = _av; art.zzz = _av; art.hearts = _av; art.stars = _av; art.buzz = _av; art.impact = _av };
    art.swirl = false;
    let mut array: Vec<f64> = Vec::new();
    if (moving && (((((act == Act::None) || (act == Act::Play)) || (act == Act::Meow)) || (act == Act::Loading)))) {
        array = cat::STAND.clone();
        blend = 40.0;
        let mut num: f64 = ((((if run { 17 } else { 9 }))) as f64);
        let mut num2: f64 = ((((if run { 10 } else { 6 }))) as f64);
        let mut array2: Vec<f64> = ((if run { vec![0.0, 0.5, 2.6, 3.1] } else { vec![0.0, std::f64::consts::PI, 4.71238898038469, (std::f64::consts::PI / 2.0)] }));
        {
            let mut i: i32 = 0;
            while (i < 4) {
                array[((6 + (i * 2))) as usize] += ((((phase + array2.clone()[(i) as usize].clone())) as f64).cos() * num);
                array[((7 + (i * 2))) as usize] = (((0.0 - ((0.0) as f64).max(((0.0 - (((phase + array2.clone()[(i) as usize].clone())) as f64).sin())) as f64))) * num2);
                { let _o = i; i += 1; _o };
            }
        }
        let mut num3: f64 = ((((if run { phase } else { ((phase * 2.0)) })) as f64).sin() * ((if run { 4.0 } else { 1.6 })));
        array[(1) as usize] += num3;
        array[(3) as usize] -= num3;
        array[(5) as usize] -= (num3 * 0.7);
        if run {
            array[(15) as usize] = -(30.0);
            array[(16) as usize] = -(52.0);
            array[(17) as usize] = -(36.0);
            array[(18) as usize] = -(64.0);
            array[(19) as usize] = -(44.0);
            array[(4) as usize] += 4.0;
            array[(5) as usize] += 4.0;
        }
    } else {
        match act {
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let mut num6: f64 = (t / cat::length(act));
                if (num6 < 0.4) {
                    array = cat::REAR.clone();
                    blend = 26.0;
                } else if (num6 < 0.8) {
                    array = cat::SLAM.clone();
                    blend = 55.0;
                    art.impact = (1.0 - (((num6 - 0.4)) / 0.4));
                } else {
                    array = cat::STAND.clone();
                    blend = 24.0;
                }
                if ((num6 < 0.8) && (act == Act::LeftPaw)) {
                    array[(12) as usize] = 13.0;
                    array[(13) as usize] = 0.0;
                }
                if ((num6 < 0.8) && (act == Act::RightPaw)) {
                    array[(10) as usize] = 13.0;
                    array[(11) as usize] = 0.0;
                }
            }
            Act::Roll => {
                array = cat::BALL.clone();
                blend = 24.0;
                closed = true;
            }
            Act::Purr => {
                array = cat::STAND.clone();
                { let _av = (t > 0.15); closed = _av; happy = _av };
                if (t < 1.9) {
                    yaw_speed = 3.306939635357677;
                } else {
                    yaw_target = (std::f64::consts::PI / 2.0);
                }
                art.buzz = ((1.0) as f64).min(((((t * 4.0)) as f64).min(((((cat::length(act) - t)) * 4.0)) as f64)) as f64);
                art.hearts = (t + 0.01);
                {
                    let mut l: i32 = 0;
                    while (l < 4) {
                        array[((7 + (l * 2))) as usize] = (((0.0 - ((0.0) as f64).max((((((t * 14.0) + ((((l) as f64) * std::f64::consts::PI) * ((if ((l < 2)) { 1.0 } else { 1.5 }))))) as f64).sin()) as f64))) * 3.0);
                        { let _o = l; l += 1; _o };
                    }
                }
                array[(4) as usize] += ((((now * 70.0)) as f64).sin() * 0.7);
            }
            Act::Dizzy => {
                if (t < 1.15) {
                    array = cat::STAND.clone();
                    yaw_speed = 17.0;
                    array[(4) as usize] -= 4.0;
                    array[(22) as usize] = (12.0 * (((t * 20.0)) as f64).sin());
                    art.swirl = (t > 0.6);
                } else if (t < 2.9) {
                    array = cat::FALLEN.clone();
                    blend = 18.0;
                    art.swirl = true;
                    art.stars = (t - 1.1);
                    yaw_target = ((if ((((art.yaw) as f64).cos() < 0.0)) { 2.791592653589793 } else { 0.35 }));
                    {
                        let mut k: i32 = 0;
                        while (k < 4) {
                            array[((6 + (k * 2))) as usize] += (2.5 * ((((now * 7.0) + (((k) as f64) * 1.7))) as f64).sin());
                            { let _o = k; k += 1; _o };
                        }
                    }
                } else {
                    array = cat::STAND.clone();
                    blend = 10.0;
                    array[(22) as usize] = (10.0 * (((t * 22.0)) as f64).sin());
                }
            }
            Act::Stretch => {
                array = cat::STRETCH.clone();
                blend = 9.0;
                { let _av = ((t > 0.25) && (t < 0.9)); closed = _av; happy = _av };
            }
            Act::Meow => {
                array = cat::STAND.clone();
                array[(4) as usize] -= 3.0;
                array[(5) as usize] -= 3.0;
                array[(22) as usize] = -(13.0);
            }
            Act::Play => {
                array = cat::PUSH.clone();
                blend = 30.0;
                turn = 16.0;
                {
                    let mut j: i32 = 0;
                    while (j < 2) {
                        let mut num5: f64 = (phase + (((j) as f64) * std::f64::consts::PI));
                        array[((6 + (j * 2))) as usize] += (((num5) as f64).cos() * 8.0);
                        array[((7 + (j * 2))) as usize] = (((0.0 - ((0.0) as f64).max(((0.0 - ((num5) as f64).sin())) as f64))) * 6.0);
                        array[((10 + (j * 2))) as usize] += (((num5) as f64).sin() * 1.5);
                        array[((11 + (j * 2))) as usize] += (((num5) as f64).cos() * 2.0);
                        { let _o = j; j += 1; _o };
                    }
                }
                array[(1) as usize] += ((((phase * 2.0)) as f64).sin() * 1.5);
                array[(5) as usize] -= (((phase * 2.0)) as f64).sin();
            }
            Act::Loading => {
                array = cat::SIT.clone();
                art.spinner = (now + 0.01);
                array[(22) as usize] = -(5.0);
            }
            _ => {
                array = (match rest { 2 => cat::LIE.clone(), 1 => cat::SIT.clone(), 0 => cat::STAND.clone(), _ => cat::SLEEP.clone() }).clone();
                blend = ((((if ((rest >= 2)) { 5 } else { ((if ((rest == 1)) { 8 } else { 14 })) }))) as f64);
                if (rest == 3) {
                    closed = true;
                    art.zzz = t;
                    let mut num4: f64 = (((now * 1.9)) as f64).sin();
                    array[(20) as usize] += num4;
                    array[(21) as usize] += (num4 * 0.8);
                }
            }
        }
    }
    let mut num7: f64 = ((if (((act == Act::Purr) || (act == Act::Play))) { 8.0 } else { 2.2 }));
    art.sway = ((if (((rest == 3) || (act == Act::Roll))) { 0.0 } else { (((((now * num7)) as f64).sin() * 9.0)) }));
    if ((rest < 3) && (act != Act::Roll)) {
        array[(18) as usize] += ((((now * num7)) as f64).sin() * 5.0);
        array[(19) as usize] += ((((now * 1.7)) as f64).cos() * 3.0);
    }
    let mut flag: bool = ((act == Act::Loading) || ((((act == Act::None) && !(moving)) && (rest == 1))));
    art.sit += (((((((if flag { 1 } else { 0 }))) as f64) - art.sit)) * ((1.0 - (((((0.0 - dt)) * 8.0)) as f64).exp())));
    cat::ears(art, act, t, moving, run, rest, now, dt);
    let mut num8: f64 = ((if ((((act == Act::None) && !(moving)) && (rest < 2))) { ((0.13 * (((now * 0.7)) as f64).sin())) } else { 0.0 }));
    let mut num9: f64 = (((if flag { ((-(0.45) * ((((((yaw_target) as f64).cos()) as f64).signum() as i32) as f64))) } else { 0.0 })) + num8);
    if (((act == Act::Dizzy) && (t > 1.15)) && (t < 2.9)) {
        num9 = ((if ((((art.yaw) as f64).cos() < 0.0)) { (-(0.85)) } else { 0.85 }));
    }
    art.head_turn = (num9 + { let _ha104 = (art.head_turn - num9); cat::spring(_ha104, &mut art.head_v, 9.0, dt) });
    art.tail_out += (((((((if flag { ((30 * ((((art.yaw) as f64).cos()) as f64).signum() as i32)) } else { 0 }))) as f64) - art.tail_out)) * ((1.0 - (((((0.0 - dt)) * 8.0)) as f64).exp())));
    cat::settle(art, array.clone(), blend, turn, yaw_speed, yaw_target, dt);
    art.closed = closed;
    art.happy = happy;
}

pub fn ears(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut rest: i32, mut now: f64, mut dt: f64) {
    let mut num: f64 = ((if ((!(moving) && (act != Act::Play))) { 0.0 } else { ((if ((art.rush >= 0.0)) { art.rush } else { ((if run { 1.0 } else { 0.2 })) })) }));
    art.wind += (((num - art.wind)) * ((1.0 - (((((0.0 - dt)) * ((if ((num > art.wind)) { 30.0 } else { 3.5 })))) as f64).exp())));
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num2: f64 = 0.0;
            if (moving || (((((act == Act::None) || (act == Act::Play))) && (art.wind > 0.08)))) {
                num2 = (art.wind * ((0.8 + (0.2 * ((((now * 21.0) + (0.8 * ((i) as f64)))) as f64).sin()))));
            } else {
                match act {
                    Act::Dizzy => {
                        num2 = ((if ((t < 1.15)) { 0.7 } else { ((0.35 + (0.15 * ((((now * 9.0) + ((((i * 2))) as f64))) as f64).sin()))) }));
                    }
                    Act::Stretch | Act::Meow => {
                        num2 = 0.35;
                    }
                    Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                        num2 = 0.3;
                    }
                    _ => {
                        if ((rest < 3) && ((now % ((if ((i == 0)) { 4.3 } else { 6.1 }))) < 0.11)) {
                            num2 = 0.8;
                        }
                    }
                }
            }
            {
                let mut j: i32 = 0;
                while (j < 3) {
                    art.ear_v[(i) as usize] += (((((((num2 - art.ear.clone()[(i) as usize].clone())) * 480.0) - (art.ear_v.clone()[(i) as usize].clone() * 19.0))) * dt) / 3.0);
                    art.ear[(i) as usize] += ((art.ear_v.clone()[(i) as usize].clone() * dt) / 3.0);
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn settle(art: &mut Art, mut p: Vec<f64>, mut blend: f64, mut turn: f64, mut yaw_speed: f64, mut yaw_target: f64, mut dt: f64) {
    let mut w: f64 = (blend * 1.7);
    {
        let mut i: i32 = 0;
        while (i < (p.clone().len() as i32)) {
            art.pose[(i) as usize] = (p.clone()[(i) as usize].clone() + { let _ha106 = (art.pose.clone()[(i) as usize].clone() - p.clone()[(i) as usize].clone()); cat::spring(_ha106, &mut art.pose_v[(i) as usize], w, dt) });
            { let _o = i; i += 1; _o };
        }
    }
    if (yaw_speed != 0.0) {
        art.yaw_v += (((yaw_speed - art.yaw_v)) * ((1.0 - (((((0.0 - dt)) * 12.0)) as f64).exp())));
        art.yaw += (art.yaw_v * dt);
    } else {
        let mut num: f64 = ieee_remainder(((art.yaw - yaw_target)) as f64, ((std::f64::consts::PI * 2.0)) as f64);
        art.yaw += (cat::spring(num, &mut art.yaw_v, turn, dt) - num);
    }
}

pub fn length(mut a: Act) -> f64 {
    match a {
        Act::LeftPaw | Act::RightPaw => {
            return 0.42;
        }
        Act::BothPaws => {
            return 0.52;
        }
        Act::Purr => {
            return 2.6;
        }
        Act::Dizzy => {
            return 3.6;
        }
        Act::Stretch => {
            return 1.0;
        }
        Act::Meow => {
            return 1.0;
        }
        Act::Jump => {
            return 0.6;
        }
        _ => {
            return 0.0;
        }
    }
}

pub fn rub(mut t: f64) -> f64 {
    return ((((t * 12.0)) as f64).sin() * ((0.0) as f64).max((((1.0) as f64).min(((((t * 4.0)) as f64).min(((((cat::length(Act::Purr) - t)) * 4.0)) as f64)) as f64)) as f64));
}

pub fn leap(mut t: f64) -> f64 {
    let mut num: f64 = ((((t / cat::length(Act::Jump)) - 0.2)) / 0.66);
    if (!(((num <= 0.0))) && !(((num >= 1.0)))) {
        return ((4.0 * num) * ((1.0 - num)));
    }
    return 0.0;
}

pub fn bound(art: &mut Art, mut act: Act, mut t: f64) {
    art.hop = ((if ((act == Act::Jump)) { ((cat::leap(t) * ((46.0) as f64).min(((26.0 + (7.0 * ((art.combo) as f64)))) as f64))) } else { 0.0 }));
    art.cheer = ((if ((act == Act::Jump)) { ((0.0) as f64).max((((((t / cat::length(act)) - 0.2)) / 0.8)) as f64) } else { 0.0 }));
}

pub fn see(art: &mut Art, mut x: f64, mut y: f64, mut z: f64, mut flat: f64) -> Point {
    return { let _ha108 = ((x * art.cos) - (z * art.sin)); let _ha109 = ((y * 0.94) + (((((x * art.sin) + (z * art.cos))) * 0.34) * flat)); cat::p(_ha108, _ha109) };
}

pub fn turn(art: &mut Art, mut i: i32, mut z: f64, mut flat: f64) {
    let mut point: Point = { let _ha110 = art.pose.clone()[(i) as usize].clone(); let _ha111 = art.pose.clone()[((i + 1)) as usize].clone(); cat::see(art, _ha110, _ha111, z, flat) };
    art.q[(i) as usize] = point.x;
    art.q[((i + 1)) as usize] = point.y;
}

pub fn turn_tail(art: &mut Art, mut i: i32, mut z: f64) {
    let mut num: f64 = art.pose.clone()[(i) as usize].clone();
    art.q[(i) as usize] = ((num * art.cos) - (z * art.sin));
    art.q[((i + 1)) as usize] = (art.pose.clone()[((i + 1)) as usize].clone() + (((((num * art.sin) + (z * art.cos))) * 0.2) * ((1.0 - art.sit))));
    if (i > 14) {
        art.q[((i + 1)) as usize] += (((((0.0) as f64).max(((art.sin - 0.8)) as f64) * 5.0) * ((1.0 - art.sit))) * 20.0);
    }
}

pub fn on_head(art: &mut Art, mut x: f64, mut y: f64, mut z: f64) -> Point {
    x *= 0.94;
    y *= 0.94;
    z *= 0.94;
    y += (z * art.roll_sin);
    let mut num: f64 = ((x * art.tilt_cos) - (y * art.tilt_sin));
    let mut num2: f64 = ((x * art.tilt_sin) + (y * art.tilt_cos));
    return { let _ha112 = ((art.q.clone()[(4) as usize].clone() + (num * art.head_cos)) - (z * art.head_sin)); let _ha113 = ((art.q.clone()[(5) as usize].clone() + (num2 * 0.94)) + ((((num * art.head_sin) + (z * art.head_cos))) * 0.34)); cat::p(_ha112, _ha113) };
}

pub fn facing(art: &mut Art, mut x: f64, mut y: f64, mut z: f64) -> f64 {
    let mut num: f64 = ((x * art.tilt_cos) - (y * art.tilt_sin));
    let mut num2: f64 = ((x * art.tilt_sin) + (y * art.tilt_cos));
    return (((((num * art.head_sin) + (z * art.head_cos))) * 0.94) - (num2 * 0.34));
}

pub fn draw_1(art: &mut Art, dc: &mut DrawingContext) {
    art.v_draw(dc, 2.0, false);
}

pub fn draw_3(art: &mut Art, dc: &mut DrawingContext, mut ppu: f64, mut reuse: bool) {
    art.cos = ((art.yaw) as f64).cos();
    art.sin = ((art.yaw) as f64).sin();
    {
        let mut i: i32 = 0;
        while (i < 6) {
            cat::turn(art, i, 0.0, 1.0);
            i += 2;
        }
    }
    {
        let mut j: i32 = 0;
        while (j < 4) {
            { let _ha114 = (1.0 - (0.8 * art.sit)); cat::turn(art, (6 + (j * 2)), cat::FOOT_Z.clone()[(j) as usize].clone(), _ha114) };
            { let _o = j; j += 1; _o };
        }
    }
    { let _ha115 = ((art.sway * 0.4) + (art.tail_out * 0.6)); cat::turn_tail(art, 14, _ha115) };
    { let _ha116 = ((art.sway * 0.8) + art.tail_out); cat::turn_tail(art, 16, _ha116) };
    { let _ha117 = (art.sway + art.tail_out); cat::turn_tail(art, 18, _ha117) };
    art.q[(20) as usize] = art.pose.clone()[(20) as usize].clone();
    art.q[(21) as usize] = art.pose.clone()[(21) as usize].clone();
    let mut num: f64 = ((((art.pose.clone()[(22) as usize].clone() + (art.look_y * 5.0))) * std::f64::consts::PI) / 180.0);
    art.head_cos = (((art.yaw + art.head_turn)) as f64).cos();
    art.head_sin = (((art.yaw + art.head_turn)) as f64).sin();
    art.tilt_cos = ((num) as f64).cos();
    art.tilt_sin = ((num) as f64).sin();
    art.roll_sin = (((0.05 * art.sit) * art.head_cos) / ((0.3) as f64).max((((art.head_cos) as f64).abs()) as f64));
    dc.draw_ellipse(Some(&(cat::SHADOW.clone())), None, cat::p(0.0, 1.0), (32.0 + (12.0 * ((art.cos) as f64).abs())), 9.0);
    cat::body(art, dc, ppu, reuse);
    dc.push_transform(&(Transform::Scale((1.0 + (art.squash * 0.7)), (1.0 - art.squash), 0.0, 0.0)));
    dc.push_transform(&(Transform::Rotate(art.spin, 0.0, -(20.0))));
    if (art.colours.stripe.is_some() && ((((art.q.clone()[(2) as usize].clone() - art.q.clone()[(0) as usize].clone())) as f64).abs() > 15.0)) {
        let mut pen: Pen = cat::line(art.colours.stripe.clone().unwrap(), 3.0);
        {
            let mut k: i32 = 0;
            while (k < 3) {
                let mut num2: f64 = (0.2 + (((k) as f64) * 0.28));
                let mut num3: f64 = (art.q.clone()[(20) as usize].clone() + (((art.q.clone()[(21) as usize].clone() - art.q.clone()[(20) as usize].clone())) * num2));
                let mut num4: f64 = (art.q.clone()[(2) as usize].clone() - art.q.clone()[(0) as usize].clone());
                let mut num5: f64 = (art.q.clone()[(3) as usize].clone() - art.q.clone()[(1) as usize].clone());
                let mut num6: f64 = (((((num4 * num4) + (num5 * num5))) as f64).sqrt() * ((((num4) as f64).signum() as i32) as f64));
                let mut num7: f64 = (num5 / num6);
                let mut num8: f64 = (((0.0 - num4)) / num6);
                let mut num9: f64 = (art.q.clone()[(0) as usize].clone() + (num4 * num2));
                let mut num10: f64 = (art.q.clone()[(1) as usize].clone() + (num5 * num2));
                dc.draw_line(&(pen.clone()), cat::p((num9 + (num7 * ((num3 - 2.0)))), (num10 + (num8 * ((num3 - 2.0))))), cat::p((num9 + ((num7 * num3) * 0.35)), (num10 + ((num8 * num3) * 0.35))));
                { let _o = k; k += 1; _o };
            }
        }
    }
    let mut num11: f64 = ((((0.0) as f64).max(((1.0 - ((((art.pose.clone()[(2) as usize].clone() - art.pose.clone()[(0) as usize].clone())) as f64).abs() / 12.0))) as f64) * ((0.0) as f64).max((art.sin) as f64)) * art.sit);
    if (((num11 > 0.05) && (art.pose.clone()[(11) as usize].clone() > -(3.0))) && (art.pose.clone()[(13) as usize].clone() > -(3.0))) {
        dc.push_opacity(num11);
        {
            let mut l: i32 = -(1);
            while (l <= 1) {
                dc.draw_geometry(None, Some(&(cat::line(art.colours.clone().detail, 0.9))), &({ let _ha118 = cat::p((art.q.clone()[(2) as usize].clone() + ((((l * 14))) as f64)), -(17.0)); let _ha119 = cat::p((art.q.clone()[(2) as usize].clone() + ((((l * 14))) as f64)), -(11.0)); let _ha120 = cat::p((art.q.clone()[(2) as usize].clone() + ((((l * 14))) as f64)), -(7.0)); let _ha121 = cat::p((art.q.clone()[(2) as usize].clone() + ((((l * 13))) as f64)), -(3.0)); cat::curve(_ha118, _ha119, _ha120, _ha121) }));
                l += 2;
            }
        }
        dc.pop();
    }
    cat::head(art, dc);
    dc.pop();
    dc.pop();
    cat::extras(art, dc);
}

pub fn rod(mut ax: f64, mut ay: f64, mut ra: f64, mut bx: f64, mut by: f64, mut rb: f64) -> Vec<f64> {
    let mut num: f64 = (bx - ax);
    let mut num2: f64 = (by - ay);
    let mut num3: f64 = ((((num * num) + (num2 * num2))) as f64).sqrt();
    if ((num3 < 0.001) || ((((ra - rb)) as f64).abs() >= num3)) {
        if !(((ra >= rb))) {
            return vec![bx, by, rb, 0.0, 1.0, 0.0, 0.0, 1.0, rb];
        }
        return vec![ax, ay, ra, 0.0, 1.0, 0.0, 0.0, 1.0, ra];
    }
    let mut num4: f64 = (((ra - rb)) / num3);
    return vec![ax, ay, ra, (num / num3), (num2 / num3), num3, num4, (((1.0 - (num4 * num4))) as f64).sqrt(), rb];
}

pub fn bend(into: &mut Vec<Vec<f64>>, mut a: Point, mut c1: Point, mut c2: Point, mut b: Point, mut r0: f64, mut r1: f64, mut parts: i32) {
    let mut ax: f64 = a.x;
    let mut ay: f64 = a.y;
    let mut ra: f64 = r0;
    {
        let mut i: i32 = 1;
        while (i <= parts) {
            let mut num: f64 = (((i) as f64) / ((parts) as f64));
            let mut num2: f64 = (1.0 - num);
            let mut num3: f64 = ((((((num2 * num2) * num2) * a.x) + ((((3.0 * num2) * num2) * num) * c1.x)) + ((((3.0 * num2) * num) * num) * c2.x)) + (((num * num) * num) * b.x));
            let mut num4: f64 = ((((((num2 * num2) * num2) * a.y) + ((((3.0 * num2) * num2) * num) * c1.y)) + ((((3.0 * num2) * num) * num) * c2.y)) + (((num * num) * num) * b.y));
            let mut num5: f64 = (r0 + (((r1 - r0)) * num));
            into.push(cat::rod(ax, ay, ra, num3, num4, num5));
            ax = num3;
            ay = num4;
            ra = num5;
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn part(art: &mut Art, mut soft: f64, mut b: Vec<Vec<f64>>) {
    art.parts.push(b.clone());
    art.softness.push(soft);
}

pub fn build_body(art: &mut Art) {
    art.parts.clear();
    art.softness.clear();
    let mut num: f64 = (3.5 * art.sin);
    let mut num2: f64 = ((3.5 * art.cos) * 0.34);
    { let _ha134 = vec![{ let _ha122 = (art.q.clone()[(0) as usize].clone() - num); let _ha123 = (art.q.clone()[(1) as usize].clone() + num2); let _ha124 = art.q.clone()[(20) as usize].clone(); let _ha125 = (art.q.clone()[(2) as usize].clone() - (num * 0.8)); let _ha126 = (art.q.clone()[(3) as usize].clone() + num2); let _ha127 = art.q.clone()[(21) as usize].clone(); cat::rod(_ha122, _ha123, _ha124, _ha125, _ha126, _ha127) }, { let _ha128 = (art.q.clone()[(0) as usize].clone() + num); let _ha129 = (art.q.clone()[(1) as usize].clone() - num2); let _ha130 = art.q.clone()[(20) as usize].clone(); let _ha131 = (art.q.clone()[(2) as usize].clone() + (num * 0.8)); let _ha132 = (art.q.clone()[(3) as usize].clone() - num2); let _ha133 = art.q.clone()[(21) as usize].clone(); cat::rod(_ha128, _ha129, _ha130, _ha131, _ha132, _ha133) }]; cat::part(art, 0.0, _ha134) };
    if (art.sit > 0.02) {
        let mut point: Point = cat::see(art, 1.0, 0.0, -(10.0), 0.0);
        let mut point2: Point = cat::see(art, 1.0, 0.0, 10.0, 0.0);
        { let _ha139 = vec![{ let _ha135 = (point.x - (3.0 * art.sit)); let _ha136 = (10.0 * art.sit); let _ha137 = (point2.x + (3.0 * art.sit)); let _ha138 = (10.0 * art.sit); cat::rod(_ha135, -(8.0), _ha136, _ha137, -(8.0), _ha138) }]; cat::part(art, 8.0, _ha139) };
    }
    let mut point3: Point = cat::on_head(art, 0.0, 0.0, -(4.0));
    let mut point4: Point = cat::on_head(art, 0.0, 0.0, 4.0);
    let mut point5: Point = cat::on_head(art, -(3.0), 5.0, 0.0);
    { let _ha142 = vec![{ let _ha140 = art.q.clone()[(2) as usize].clone(); let _ha141 = art.q.clone()[(3) as usize].clone(); cat::rod(_ha140, _ha141, 12.0, point5.x, point5.y, 10.5) }]; cat::part(art, 8.0, _ha142) };
    cat::part(art, 5.0, vec![cat::rod(point3.x, point3.y, 17.484, point4.x, point4.y, 17.484)]);
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut num3: f64 = ((-(0.3)) as f64).max((((1.0) as f64).min((art.ear.clone()[((if ((i >= 0)) { 1 } else { 0 })) as usize].clone()) as f64)) as f64);
            let mut list: Vec<Vec<f64>> = Vec::new();
            { let _ha143 = cat::on_head(art, -(1.0), -(11.0), (((i) as f64) * 10.2)); let _ha144 = cat::on_head(art, (-(1.3) - (4.5 * num3)), (-(17.5) + num3), (((i) as f64) * 11.2)); let _ha145 = cat::on_head(art, (-(1.7) - (9.5 * num3)), (-(24.0) + (3.0 * num3)), (((i) as f64) * ((12.2 + num3)))); let _ha146 = cat::on_head(art, (-(2.0) - (14.0 * num3)), (-(30.0) + (6.0 * num3)), (((i) as f64) * ((13.0 + (2.0 * num3))))); cat::bend(&mut list, _ha143, _ha144, _ha145, _ha146, 8.0, 1.8, 6) };
            cat::part(art, 4.0, list.clone());
            i += 2;
        }
    }
    {
        let mut j: i32 = 0;
        while (j < 4) {
            let mut flag: bool = (j >= 2);
            let mut a: Point = { let _ha147 = (if flag { art.pose.clone()[(2) as usize].clone() } else { art.pose.clone()[(0) as usize].clone() }); let _ha148 = (((if flag { art.pose.clone()[(3) as usize].clone() } else { art.pose.clone()[(1) as usize].clone() })) + 5.0); cat::see(art, _ha147, _ha148, (cat::FOOT_Z.clone()[(j) as usize].clone() * 0.85), 1.0) };
            let mut num4: f64 = art.q.clone()[((6 + (j * 2))) as usize].clone();
            let mut num5: f64 = (art.q.clone()[((7 + (j * 2))) as usize].clone() - 6.0);
            let mut num6: f64 = (((((if flag { 2 } else { (-(4)) }))) as f64) * art.cos);
            let mut list2: Vec<Vec<f64>> = Vec::new();
            cat::bend(&mut list2, a, cat::p((a.x + num6), (a.y + (((num5 - a.y)) * 0.5))), cat::p((num4 + (num6 * 0.5)), (a.y + (((num5 - a.y)) * 0.7))), cat::p(num4, num5), 7.4, 6.1, 5);
            cat::part(art, 4.0, list2.clone());
            { let _ha151 = vec![{ let _ha149 = (num4 - (1.0 * art.cos)); let _ha150 = (num4 + (3.4 * art.cos)); cat::rod(_ha149, num5, 5.9, _ha150, (num5 + 0.2), 5.7) }]; cat::part(art, 3.0, _ha151) };
            { let _o = j; j += 1; _o };
        }
    }
    let mut list3: Vec<Vec<f64>> = Vec::new();
    { let _ha160 = { let _ha152 = (art.q.clone()[(0) as usize].clone() - (6.0 * art.cos)); let _ha153 = art.q.clone()[(1) as usize].clone(); cat::p(_ha152, _ha153) }; let _ha161 = { let _ha154 = art.q.clone()[(14) as usize].clone(); let _ha155 = art.q.clone()[(15) as usize].clone(); cat::p(_ha154, _ha155) }; let _ha162 = { let _ha156 = art.q.clone()[(16) as usize].clone(); let _ha157 = art.q.clone()[(17) as usize].clone(); cat::p(_ha156, _ha157) }; let _ha163 = { let _ha158 = art.q.clone()[(18) as usize].clone(); let _ha159 = art.q.clone()[(19) as usize].clone(); cat::p(_ha158, _ha159) }; cat::bend(&mut list3, _ha160, _ha161, _ha162, _ha163, 3.5, 3.5, 16) };
    cat::part(art, 3.0, list3.clone());
}

pub fn build_white(art: &mut Art) {
    art.white_face.clear();
    art.white_body.clear();
    art.skull.clear();
    let mut point: Point = cat::on_head(art, 0.0, 0.0, -(4.0));
    let mut point2: Point = cat::on_head(art, 0.0, 0.0, 4.0);
    art.skull.push(cat::rod(point.x, point.y, 17.484, point2.x, point2.y, 17.484));
    let mut num: f64 = ((1.0) as f64).min(((((cat::facing(art, 1.0, 0.0, 0.0) + 0.35)) * 2.5)) as f64);
    if (num > 0.05) {
        let mut point3: Point = cat::on_head(art, 14.0, 7.5, -(4.5));
        let mut point4: Point = cat::on_head(art, 14.0, 7.5, 4.5);
        let mut point5: Point = cat::on_head(art, 17.5, -(4.0), 0.0);
        let mut point6: Point = cat::on_head(art, 10.0, -(15.5), 0.0);
        art.white_face.push(cat::rod(point3.x, point3.y, (8.2 * num), point4.x, point4.y, (8.2 * num)));
        { let _pa = { let _ha164 = cat::on_head(art, 16.0, 4.0, 0.0).x; let _ha165 = cat::on_head(art, 16.0, 4.0, 0.0).y; cat::rod(_ha164, _ha165, (4.5 * num), point5.x, point5.y, (2.6 * num)) }; art.white_face.push(_pa) };
        art.white_face.push(cat::rod(point5.x, point5.y, (2.6 * num), point6.x, point6.y, (0.9 * num)));
    }
    let mut num2: f64 = ((1.0) as f64).min(((((art.sin + 0.45)) * 2.0)) as f64);
    if (num2 > 0.05) {
        let mut num3: f64 = ((art.q.clone()[(3) as usize].clone() + 9.0) + (18.0 * art.sit));
        { let _pa = { let _ha166 = (art.q.clone()[(2) as usize].clone() + (9.0 * art.cos)); let _ha167 = (art.q.clone()[(3) as usize].clone() - 2.0); let _ha168 = (art.q.clone()[(2) as usize].clone() + (((7.0 - (2.0 * art.sit))) * art.cos)); let _ha169 = (((9.0 + (2.0 * art.sit))) * num2); cat::rod(_ha166, _ha167, (11.0 * num2), _ha168, num3, _ha169) }; art.white_body.push(_pa) };
        if (art.sit < 0.5) {
            { let _pa = { let _ha170 = art.q.clone()[(2) as usize].clone(); let _ha171 = (art.q.clone()[(3) as usize].clone() + 13.0); let _ha172 = art.q.clone()[(0) as usize].clone(); let _ha173 = (art.q.clone()[(1) as usize].clone() + 13.5); cat::rod(_ha170, _ha171, (5.0 * num2), _ha172, _ha173, (4.0 * num2)) }; art.white_body.push(_pa) };
        }
    }
    {
        let mut i: i32 = 0;
        while (i < 4) {
            let mut num4: f64 = art.q.clone()[((6 + (i * 2))) as usize].clone();
            let mut num5: f64 = (art.q.clone()[((7 + (i * 2))) as usize].clone() - 6.0);
            let mut num6: f64 = art.q.clone()[((if ((i >= 2)) { 2 } else { 0 })) as usize].clone();
            let mut num7: f64 = (art.q.clone()[((if ((i < 2)) { 1 } else { 3 })) as usize].clone() + 5.0);
            let mut num8: f64 = ((if ((i < 2)) { 0.2 } else { 0.55 }));
            { let _pa = { let _ha174 = (num4 + (1.5 * art.cos)); let _ha175 = (num4 + ((((num6 - num4)) * num8) * ((1.0 - art.sit)))); cat::rod(_ha174, num5, 9.0, _ha175, (num5 + (((num7 - num5)) * num8)), 7.5) }; art.white_body.push(_pa) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn white_fn(art: &Art, x: f64, y: f64) -> f64 {
    near_ref(&art.white_face, x, y).min(near_ref(&art.white_body, x, y).max(-near_ref(&art.skull, x, y)))
}

#[inline]
fn near_ref(b: &[Vec<f64>], x: f64, y: f64) -> f64 {
    let mut best = 1e9_f64;
    for a in b {
        let nx = x - a[0];
        let ny = y - a[1];
        let u = nx * a[3] + ny * a[4];
        let v = (nx * a[4] - ny * a[3]).abs();
        let k = u * a[7] - v * a[6];
        let d = if k <= 0.0 {
            (nx * nx + ny * ny).sqrt() - a[2]
        } else if k < a[7] * a[5] {
            v * a[7] + u * a[6] - a[2]
        } else {
            let du = u - a[5];
            (v * v + du * du).sqrt() - a[8]
        };
        if d < best { best = d; }
    }
    best
}

pub fn distance(art: &Art, x: f64, y: f64) -> f64 {
    let mut d = 1e9_f64;
    for (p, &soft) in art.parts.iter().zip(art.softness.iter()) {
        let d2 = near_ref(p, x, y);
        let h = soft - (d - d2).abs();
        d = d.min(d2);
        if h > 0.0 { d -= (h * h) / (4.0 * soft); }
    }
    if art.sit > 0.02 {
        let floor_d = (y - 1.0) - 12.0 * (1.0 - art.sit);
        let h = 7.0 - (d - floor_d).abs();
        d = d.max(floor_d);
        if h > 0.0 { d += (h * h) / 28.0; }
    }
    d
}
pub fn body(art: &mut Art, dc: &mut DrawingContext, mut ppu: f64, mut reuse: bool) {
    let mut x = Default::default();
    let mut y = Default::default();
    cat::build_body(art);
    let mut flag: bool = art.colours.white.is_some();
    let mut color: Color = ((if flag { (art.colours.white.clone().unwrap()).color() } else { Color::from_rgb(0, 0, 0) }));
    if flag {
        cat::build_white(art);
    }
    let mut num: i32 = (((((210.0 * ppu)) as f64).ceil()) as i32);
    if ((art.skin.is_none() || ((art.skin.as_ref().map(|b| b.width as i32).unwrap_or(0)) != num)) || !(reuse)) {
        art.skin = Some(WriteableBitmap::new((num) as u32, (num) as u32));
        art.pixels = vec![0; (((num * num) * 4)) as usize];
    }
    let mut color2: Color = (art.colours.clone().fur).color();
    let mut color3: Color = (art.colours.clone().outline).color();
    let mut num2: f64 = ((art.spin * std::f64::consts::PI) / 180.0);
    let mut ca: f64 = ((num2) as f64).cos();
    let mut sa: f64 = ((num2) as f64).sin();
    let mut sx: f64 = (1.0 / ((1.0 + (art.squash * 0.7))));
    let mut sy: f64 = (1.0 / ((1.0 - art.squash)));
    {
        let mut i: i32 = 0;
        while (i < num) {
            {
                let mut j: i32 = 0;
                while (j < num) {
                    let mut num3: f64 = (cat::at(art, (((j + 4)) as f64), (((i + 4)) as f64), ppu, ca, sa, sx, sy) * ppu);
                    let mut flag2: bool = (num3 > (8.0 + (1.6 * ppu)));
                    let mut flag3: bool = (num3 < -(8.0));
                    {
                        let mut k: i32 = i;
                        while (k < ((num) as i32).min(((i + 8)) as i32)) {
                            {
                                let mut l: i32 = j;
                                while (l < ((num) as i32).min(((j + 8)) as i32)) {
                                    let mut num4: i32 = ((((k * num) + l)) * 4);
                                    let mut num5: f64 = ((((if (!(flag2)) { 1 } else { 0 }))) as f64);
                                    let mut num6: f64 = ((((if flag3 { 1 } else { 0 }))) as f64);
                                    if (!(flag2) && !(flag3)) {
                                        let mut num7: f64 = (cat::at(art, (((l) as f64) + 0.5), (((k) as f64) + 0.5), ppu, ca, sa, sx, sy) * ppu);
                                        num5 = ((0.0) as f64).max((((1.0) as f64).min(((0.5 - ((num7 - (1.6 * ppu))))) as f64)) as f64);
                                        num6 = ((0.0) as f64).max((((1.0) as f64).min(((0.5 - num7)) as f64)) as f64);
                                    }
                                    let mut num8: f64 = 0.0;
                                    if (flag && (num6 > 0.0)) {
                                        cat::undo((((l) as f64) + 0.5), (((k) as f64) + 0.5), ppu, ca, sa, sx, sy, &mut x, &mut y);
                                        num8 = ((0.0) as f64).max((((1.0) as f64).min(((0.5 - (cat::white_fn(art, x, y) / 1.4))) as f64)) as f64);
                                    }
                                    art.pixels[(num4) as usize] = ((((((((((color3.b) as i32)) as f64) + ((((((((color2.b) as i32)) as f64) + (((((((color.b) as i32) - ((color2.b) as i32)))) as f64) * num8)) - ((((color3.b) as i32)) as f64))) * num6))) * num5))) as u8);
                                    art.pixels[((num4 + 1)) as usize] = ((((((((((color3.g) as i32)) as f64) + ((((((((color2.g) as i32)) as f64) + (((((((color.g) as i32) - ((color2.g) as i32)))) as f64) * num8)) - ((((color3.g) as i32)) as f64))) * num6))) * num5))) as u8);
                                    art.pixels[((num4 + 2)) as usize] = ((((((((((color3.r) as i32)) as f64) + ((((((((color2.r) as i32)) as f64) + (((((((color.r) as i32) - ((color2.r) as i32)))) as f64) * num8)) - ((((color3.r) as i32)) as f64))) * num6))) * num5))) as u8);
                                    art.pixels[((num4 + 3)) as usize] = ((((255.0 * num5))) as u8);
                                    { let _o = l; l += 1; _o };
                                }
                            }
                            { let _o = k; k += 1; _o };
                        }
                    }
                    j += 8;
                }
            }
            i += 8;
        }
    }
    art.skin.as_mut().unwrap().write_pbgra32(&art.pixels);
    dc.draw_image(art.skin.as_ref().unwrap(), Rect::new(-(105.0), -(170.0), (((num) as f64) / ppu), (((num) as f64) / ppu)));
}

pub fn at(art: &mut Art, mut px: f64, mut py: f64, mut ppu: f64, mut ca: f64, mut sa: f64, mut sx: f64, mut sy: f64) -> f64 {
    let mut x = Default::default();
    let mut y = Default::default();
    cat::undo(px, py, ppu, ca, sa, sx, sy, &mut x, &mut y);
    return cat::distance(art, x, y);
}

pub fn undo(mut px: f64, mut py: f64, mut ppu: f64, mut ca: f64, mut sa: f64, mut sx: f64, mut sy: f64, x: &mut f64, y: &mut f64) {
    let mut num: f64 = ((((px / ppu) - 105.0)) * sx);
    let mut num2: f64 = (((((py / ppu) - 170.0)) * sy) + 20.0);
    (*x) = ((num * ca) + (num2 * sa));
    (*y) = (((((0.0 - num)) * sa) + (num2 * ca)) - 20.0);
}

pub fn head(art: &mut Art, dc: &mut DrawingContext) {
    if (art.colours.stripe.is_some() && (cat::facing(art, 0.9, -(0.4), 0.0) > 0.4)) {
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                dc.draw_line(&(cat::line(art.colours.stripe.clone().unwrap(), 2.4)), cat::on_head(art, 10.0, -(15.5), (((i * 5)) as f64)), cat::on_head(art, 14.0, (-(10.5) - (((((i) as i32).abs()) as f64) * 1.2)), (((i) as f64) * 4.2)));
                { let _o = i; i += 1; _o };
            }
        }
    }
    {
        let mut j: i32 = -(1);
        while (j <= 1) {
            let mut num: f64 = (((1.0) as f64).min(((((cat::facing(art, 0.0, 0.0, ((j) as f64)) - 0.55)) * 3.0)) as f64) * ((0.0) as f64).max(((1.0 - (4.0 * ((art.ear.clone()[((if ((j >= 0)) { 1 } else { 0 })) as usize].clone()) as f64).abs()))) as f64));
            if !(((num <= 0.0))) {
                dc.push_opacity(num);
                dc.draw_geometry(None, Some(&(cat::line(art.colours.clone().detail, 0.9))), &(cat::path(&[cat::on_head(art, -(6.5), -(14.0), (((j * 17)) as f64)), cat::on_head(art, -(3.5), -(18.0), (((j * 17)) as f64)), cat::on_head(art, -(1.0), -(29.0), (((j * 15)) as f64)), cat::on_head(art, 2.5, -(18.0), (((j * 17)) as f64)), cat::on_head(art, 5.5, -(14.0), (((j * 17)) as f64))])));
                dc.pop();
            }
            j += 2;
        }
    }
    let mut num2: f64 = ((((1.0) as f64).min(((((art.head_sin) as f64).min(((0.97 - art.head_sin)) as f64) * 4.0)) as f64) * ((1.0 - art.sit))) * ((0.0) as f64).max(((1.0 - (((art.pose.clone()[(22) as usize].clone()) as f64).abs() / 30.0))) as f64));
    if (num2 > 0.05) {
        let mut num3: f64 = ((((if (!(((art.head_cos > 0.0)))) { 1 } else { (-(1)) }))) as f64);
        let mut array: Vec<Point> = vec![Point::default(); (7) as usize];
        {
            let mut k: i32 = 0;
            while (k < 7) {
                let mut num4: f64 = ((((0.12 + (((k) as f64) * 0.17))) * std::f64::consts::PI) / 2.0);
                let _ri176 = (k) as usize;
                array[_ri176] = { let _ha177 = (art.q.clone()[(4) as usize].clone() + (num3 * ((18.6 * ((num4) as f64).cos())))); let _ha178 = (art.q.clone()[(5) as usize].clone() + (17.6 * ((num4) as f64).sin())); cat::p(_ha177, _ha178) };
                { let _o = k; k += 1; _o };
            }
        }
        dc.push_opacity(num2);
        dc.draw_geometry(None, Some(&(cat::line(art.colours.clone().detail, 0.9))), &(cat::path(&(array.clone()))));
        dc.pop();
    }
    if (art.colours.inner_ear.is_some() && (cat::facing(art, 1.0, 0.0, 0.0) > 0.15)) {
        {
            let mut l: i32 = -(1);
            while (l <= 1) {
                let mut num5: f64 = ((-(0.3)) as f64).max((((1.0) as f64).min((art.ear.clone()[((if ((l >= 0)) { 1 } else { 0 })) as usize].clone()) as f64)) as f64);
                dc.draw_geometry(Some(&(art.colours.inner_ear.clone().unwrap())), Some(&(cat::line(art.colours.inner_ear.clone().unwrap(), 1.5))), &({ let _ha179 = cat::on_head(art, 1.0, -(17.0), (((l) as f64) * 8.8)); let _ha180 = cat::on_head(art, (-(2.0) - (10.0 * num5)), (-(26.0) + (5.0 * num5)), (((l) as f64) * ((12.4 + (1.5 * num5))))); let _ha181 = cat::on_head(art, 0.0, -(16.0), (((l * 13)) as f64)); cat::triangle(_ha179, _ha180, _ha181) }));
                l += 2;
            }
        }
    }
    cat::eye_fn(art, dc, -(1));
    cat::eye_fn(art, dc, 1);
    let mut num6: f64 = cat::facing(art, 1.0, 0.1, 0.0);
    if (art.colours.nose.is_some() && (num6 > 0.05)) {
        dc.draw_ellipse(Some(&(art.colours.nose.clone().unwrap())), None, cat::on_head(art, 18.3, 3.6, 0.0), (0.6 + (1.5 * ((1.0) as f64).min((num6) as f64))), 1.4);
    }
    if ((art.mouth > 0.05) && (cat::facing(art, 1.0, 0.2, 0.0) > 0.05)) {
        dc.draw_ellipse(Some(&(cat::TONGUE.clone())), None, { let _ha182 = (6.5 + (art.mouth * 1.5)); cat::on_head(art, 17.0, _ha182, 0.0) }, (((1.8 + (2.0 * art.mouth))) * ((0.45 + (0.55 * ((art.head_sin) as f64).abs())))), (0.8 + (3.4 * art.mouth)));
    }
}

pub fn text(s: String, size: f64, b: Brush) -> (String, f64, Brush) { (s, size, b) }
pub fn stroke(dc: &mut DrawingContext, mut g: Geometry) {
    dc.draw_geometry(None, Some(&(cat::line(Brush::white(), 4.0))), &(g.clone()));
    dc.draw_geometry(None, Some(&(cat::line(cat::DARK.clone(), 1.8))), &(g.clone()));
}

pub fn extras(art: &mut Art, dc: &mut DrawingContext) {
    let mut num: f64 = art.q.clone()[(4) as usize].clone();
    let mut num2: f64 = art.q.clone()[(5) as usize].clone();
    if !art.bubble.is_empty() {
        let mut formatted_text: (String, f64, Brush) = { let _ha183 = art.bubble.clone(); let _ha184 = (11.0 + (7.0 * art.bubble_size)); cat::text(_ha183, _ha184, cat::DARK.clone()) };
        let mut num3: f64 = (measure_text(&formatted_text.clone().0, formatted_text.clone().1) + 16.0);
        let mut num4: f64 = (formatted_text.clone().1 + 6.0);
        let mut num5: f64 = ((-(98.0)) as f64).max(((((98.0 - num3)) as f64).min(((num - (num3 / 2.0))) as f64)) as f64);
        let mut num6: f64 = ((-(166.0)) as f64).max((((num2 - 44.0) - num4)) as f64);
        let mut pen: Pen = cat::line(cat::DARK.clone(), 2.0);
        dc.draw_geometry(Some(&(Brush::white())), Some(&(pen.clone())), &(cat::triangle(cat::p((num - 5.0), ((num6 + num4) - 3.0)), cat::p((num + 5.0), ((num6 + num4) - 3.0)), cat::p(num, ((num6 + num4) + 7.0)))));
        dc.draw_rounded_rectangle(Some(&(Brush::white())), Some(&(pen.clone())), Rect::new(num5, num6, num3, num4), (num4 / 2.0), (num4 / 2.0));
        dc.draw_rectangle(Some(&(Brush::white())), None, Rect::new((num - 4.0), ((num6 + num4) - 5.0), 8.0, 4.0));
        dc.draw_text(&formatted_text.clone().0, formatted_text.clone().1, &formatted_text.clone().2, cat::p((num5 + 8.0), (num6 + 3.0)));
    }
    if (art.impact > 0.0) {
        let mut num7: f64 = (art.impact_at * art.cos);
        let mut num8: f64 = (((art.impact_at * art.sin) * 0.2) - 3.0);
        dc.push_opacity(art.impact);
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                let mut num9: f64 = ((((art.sin * 0.45)) as f64).atan2((art.cos) as f64) + (((i) as f64) * 0.6));
                let mut num10: f64 = (4.0 + (5.0 * ((1.0 - art.impact))));
                cat::stroke(dc, Geometry::line(cat::p((num7 + (((num9) as f64).cos() * num10)), (num8 + (((num9) as f64).sin() * num10))), cat::p((num7 + (((num9) as f64).cos() * ((num10 + 8.0)))), (num8 + (((num9) as f64).sin() * ((num10 + 8.0)))))));
                { let _o = i; i += 1; _o };
            }
        }
        dc.pop();
    }
    if (art.buzz > 0.0) {
        dc.push_opacity((art.buzz * 0.8));
        {
            let mut j: i32 = -(1);
            while (j <= 1) {
                {
                    let mut k: i32 = 0;
                    while (k < 2) {
                        let mut num11: f64 = (((j) as f64) * ((((((46 + (k * 7)))) as f64) + (1.5 * (((art.hearts * 50.0)) as f64).sin()))));
                        let mut num12: f64 = (((10 + (k * 4))) as f64);
                        cat::stroke(dc, cat::curve(cat::p(num11, (-(32.0) - num12)), cat::p((num11 + ((((j * 5))) as f64)), (-(32.0) - (num12 * 0.4))), cat::p((num11 + ((((j * 5))) as f64)), (-(32.0) + (num12 * 0.4))), cat::p(num11, (-(32.0) + num12))));
                        { let _o = k; k += 1; _o };
                    }
                }
                j += 2;
            }
        }
        dc.pop();
    }
    let mut num13: i32 = 0;
    while ((art.hearts > 0.0) && (num13 < 3)) {
        let mut num14: f64 = ((((art.hearts * 0.7) + (((num13) as f64) / 3.0))) % 1.0);
        dc.push_opacity((1.0 - num14));
        dc.draw_text(&cat::text("\u{2665}".to_string(), 15.0, cat::PINK.clone()).0, cat::text("\u{2665}".to_string(), 15.0, cat::PINK.clone()).1, &cat::text("\u{2665}".to_string(), 15.0, cat::PINK.clone()).2, cat::p((((num - 24.0) + ((((num13 * 18))) as f64)) + (4.0 * ((((num14 * 6.0) + ((num13) as f64))) as f64).sin())), ((num2 - 46.0) - (num14 * 34.0))));
        dc.pop();
        { let _o = num13; num13 += 1; _o };
    }
    let mut num15: i32 = 0;
    while (((art.cheer > 0.0) && (art.cheer < 1.0)) && (num15 < 6)) {
        let mut num16: f64 = ((((if (((num15 % 2) == 0)) { 1 } else { (-(1)) }))) as f64);
        let mut num17: f64 = ((0.55 * ((((num15 / 2))) as f64)) - 0.45);
        let mut num18: f64 = (34.0 + (22.0 * art.cheer));
        let mut formatted_text2: (String, f64, Brush) = cat::text("\u{2605}".to_string(), (13.0 - (5.0 * art.cheer)), cat::GOLD.clone());
        let mut origin: Point = cat::p(((num + ((num16 * num18) * ((num17) as f64).cos())) - (measure_text(&formatted_text2.clone().0, formatted_text2.clone().1) / 2.0)), ((num2 + (num18 * ((num17) as f64).sin())) - (formatted_text2.clone().1 / 2.0)));
        dc.push_opacity((1.0 - art.cheer));
        dc.draw_geometry(None, Some(&(cat::line(Brush::white(), 2.0))), &(Geometry::Text { text: formatted_text2.clone().0.clone(), size: formatted_text2.clone().1, origin: origin }));
        dc.draw_text(&formatted_text2.clone().0, formatted_text2.clone().1, &formatted_text2.clone().2, origin);
        dc.pop();
        { let _o = num15; num15 += 1; _o };
    }
    let mut num19: i32 = 0;
    while ((art.stars > 0.0) && (num19 < 5)) {
        let mut num20: f64 = ((art.stars * 4.0) + (((((num19) as f64) * std::f64::consts::PI) * 2.0) / 5.0));
        let mut formatted_text3: (String, f64, Brush) = cat::text("\u{2605}".to_string(), (11.0 + (2.5 * ((num20) as f64).sin())), cat::GOLD.clone());
        let mut origin2: Point = cat::p(((num + (27.0 * ((num20) as f64).cos())) - (measure_text(&formatted_text3.clone().0, formatted_text3.clone().1) / 2.0)), (((num2 - 34.0) + (8.0 * ((num20) as f64).sin())) - (formatted_text3.clone().1 / 2.0)));
        dc.draw_geometry(None, Some(&(cat::line(Brush::white(), 2.0))), &(Geometry::Text { text: formatted_text3.clone().0.clone(), size: formatted_text3.clone().1, origin: origin2 }));
        dc.draw_text(&formatted_text3.clone().0, formatted_text3.clone().1, &formatted_text3.clone().2, origin2);
        { let _o = num19; num19 += 1; _o };
    }
    let mut num21: i32 = 0;
    while ((art.spinner > 0.0) && (num21 < 8)) {
        let mut num22: f64 = ((((num21) as f64) * std::f64::consts::PI) / 4.0);
        let mut num23: f64 = ((((((((art.spinner * 8.0) - ((num21) as f64))) % 8.0) + 8.0)) % 8.0) / 8.0);
        dc.push_opacity((1.0 - (num23 * 0.85)));
        dc.draw_ellipse(Some(&(cat::GOLD.clone())), Some(&(Pen::new(Some(Brush::white()), 1.0))), cat::p((num + (10.0 * ((num22) as f64).cos())), ((num2 - 50.0) + (10.0 * ((num22) as f64).sin()))), 2.6, 2.6);
        dc.pop();
        { let _o = num21; num21 += 1; _o };
    }
    let mut num24: i32 = 0;
    while ((art.zzz > 0.0) && (num24 < 3)) {
        let mut num25: f64 = ((((art.zzz * 0.35) + (((num24) as f64) / 3.0))) % 1.0);
        dc.push_opacity((((std::f64::consts::PI * num25)) as f64).sin());
        let mut formatted_text4: (String, f64, Brush) = cat::text("z".to_string(), (10.0 + (8.0 * num25)), Brush::white());
        let mut origin3: Point = cat::p((num + (((16.0 + (num25 * 22.0))) * ((((if (!(((art.cos < 0.0)))) { 1 } else { (-(1)) }))) as f64))), ((num2 - 42.0) - (num25 * 36.0)));
        dc.draw_geometry(Some(&(Brush::white())), Some(&(cat::line(cat::DARK.clone(), 3.0))), &(Geometry::Text { text: formatted_text4.clone().0.clone(), size: formatted_text4.clone().1, origin: origin3 }));
        dc.draw_text(&formatted_text4.clone().0, formatted_text4.clone().1, &formatted_text4.clone().2, origin3);
        dc.pop();
        { let _o = num24; num24 += 1; _o };
    }
}

