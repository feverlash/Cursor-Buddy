#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static SEATED: LazyLock<Vec<f64>> = LazyLock::new(|| vec![0.0, -(12.0), 0.0, -(31.0), 1.0, -(48.0), 18.0, 0.0, 18.0, 0.0, 10.0, -(13.0), 15.0, 10.0, -(13.0), 15.0, 10.0, 7.5, 0.0, 0.0]);
pub static PRONE: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(14.0), -(12.0), 6.0, -(13.0), 19.0, -(27.0), -(33.0), 0.0, -(33.0), 0.0, 25.0, -(4.0), 10.0, 25.0, -(4.0), 10.0, 20.0, 6.0, 0.0, 0.0]);
pub static ASLEEP: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(14.0), -(12.0), 6.0, -(12.0), 20.0, -(21.0), -(33.0), 0.0, -(33.0), 0.0, 27.0, -(4.0), 11.0, 27.0, -(4.0), 11.0, 15.0, 6.0, 8.0, 0.0]);
pub static TUCKED: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(5.0), -(22.0), 4.0, -(34.0), 8.0, -(36.0), 11.0, -(10.0), 13.0, -(12.0), 16.0, -(24.0), 8.0, 16.0, -(24.0), 8.0, 60.0, 5.0, 20.0, 0.0]);
pub static LEANING: LazyLock<Vec<f64>> = LazyLock::new(|| vec![-(7.0), -(27.0), 6.0, -(43.0), 12.0, -(59.0), -(12.0), 0.0, -(12.0), 0.0, 29.0, -(34.0), 7.0, 29.0, -(34.0), 7.0, 20.0, 5.2, 4.0, 0.0]);
pub static SNOW: LazyLock<Brush> = LazyLock::new(|| Brush::white());
pub static INK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#231F20".to_string()));
pub static CLAW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#58585C".to_string()));
pub static INNER_EAR_DARK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#2B2829".to_string()));
pub static COLLAR: LazyLock<Brush> = LazyLock::new(|| wolf::b("#0A0A0A".to_string()));
pub static EYE_LIGHT: LazyLock<Vec<Brush>> = LazyLock::new(|| vec![wolf::b("#FFDD15".to_string()), wolf::b("#45C6F5".to_string())]);
pub static EYE_DEEP: LazyLock<Vec<Brush>> = LazyLock::new(|| vec![wolf::b("#FFB80F".to_string()), wolf::b("#4391D6".to_string())]);

pub fn init(art: &mut Art) {
    art.is_wolf = true;
    art.upright = vec![0.0, -(30.0), 0.0, -(47.0), 1.0, -(64.0), 0.0, 0.0, 0.0, 0.0, 2.0, -(27.0), 20.0, 2.0, -(27.0), 20.0, 0.0, 5.2, 0.0, 0.0];
    art.face_you = 0.6;
    art.glance = 0.13;
    art.pieces = Vec::new();
    art.shout = "LYKN!".to_string();
    art.pose = art.upright.clone();
    art.push_reach = 35.0;
    art.paw_height = 32.0;
    art.push_down = 0.74;
    art.push_up = 1.5;
    art.rest_yaw = 1.3;
    art.impact_at = 40.0;
}

pub fn b(hex: String) -> Brush { Brush::solid(&hex) }
pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    dt = ((dt) as f64).max((0.0001) as f64);
    let mut array: Vec<f64> = art.upright.clone();
    let mut blend: f64 = 14.0;
    let mut turn: f64 = 11.0;
    let mut yaw_speed: f64 = 0.0;
    let mut closed: bool = blink;
    let mut happy: bool = false;
    { let _av = 0.0; art.spinner = _av; art.zzz = _av; art.hearts = _av; art.stars = _av; art.buzz = _av; art.impact = _av };
    art.swirl = false;
    if (moving && (((((act == Act::None) || (act == Act::Play)) || (act == Act::Meow)) || (act == Act::Loading)))) {
        blend = 40.0;
        let mut num: f64 = ((((if run { 13 } else { 8 }))) as f64);
        let mut num2: f64 = ((((if run { 9 } else { 5 }))) as f64);
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num3: f64 = (phase + (((i) as f64) * std::f64::consts::PI));
                array[((6 + (i * 2))) as usize] = ((((num3) as f64).cos() * num) - ((((if run { 2 } else { 0 }))) as f64));
                array[((7 + (i * 2))) as usize] = (((0.0 - ((0.0) as f64).max(((0.0 - ((num3) as f64).sin())) as f64))) * num2);
                array[((10 + (i * 3))) as usize] = (2.0 - (((num3) as f64).cos() * ((((if run { 15 } else { 9 }))) as f64)));
                array[((11 + (i * 3))) as usize] = ((((if run { (-(33)) } else { (-(27)) }))) as f64);
                array[((12 + (i * 3))) as usize] = ((((if run { 14 } else { 15 }))) as f64);
                { let _o = i; i += 1; _o };
            }
        }
        let mut num4: f64 = (((((phase) as f64).sin()) as f64).abs() * ((((if run { 4 } else { 2 }))) as f64));
        array[(1) as usize] -= num4;
        array[(3) as usize] -= num4;
        array[(5) as usize] -= num4;
        if run {
            array[(2) as usize] += 5.0;
            array[(4) as usize] += 9.0;
            array[(5) as usize] += 2.0;
            array[(16) as usize] = 32.0;
        } else {
            array[(2) as usize] += 1.0;
            array[(4) as usize] += 2.0;
        }
    } else {
        match act {
            Act::LeftPaw | Act::RightPaw | Act::BothPaws => {
                let mut num9: f64 = (t / cat::length(act));
                let mut array2: Vec<bool> = vec![(act != Act::RightPaw), (act != Act::LeftPaw)];
                if (num9 < 0.4) {
                    blend = 26.0;
                    array[(2) as usize] = -(2.0);
                    array[(4) as usize] = -(2.0);
                    {
                        let mut k: i32 = 0;
                        while (k < 2) {
                            if array2.clone()[(k) as usize].clone() {
                                array[((10 + (k * 3))) as usize] = -(9.0);
                                array[((11 + (k * 3))) as usize] = -(62.0);
                                array[((12 + (k * 3))) as usize] = 20.0;
                            }
                            { let _o = k; k += 1; _o };
                        }
                    }
                } else if (num9 < 0.8) {
                    blend = 55.0;
                    art.impact = (1.0 - (((num9 - 0.4)) / 0.4));
                    array[(0) as usize] = -(3.0);
                    array[(1) as usize] = -(26.0);
                    array[(2) as usize] = 7.0;
                    array[(3) as usize] = -(41.0);
                    array[(4) as usize] = 13.0;
                    array[(5) as usize] = -(56.0);
                    array[(8) as usize] = -(5.0);
                    array[(18) as usize] = 8.0;
                    {
                        let mut l: i32 = 0;
                        while (l < 2) {
                            if array2.clone()[(l) as usize].clone() {
                                array[((10 + (l * 3))) as usize] = 28.0;
                                array[((11 + (l * 3))) as usize] = -(24.0);
                                array[((12 + (l * 3))) as usize] = 6.0;
                            }
                            { let _o = l; l += 1; _o };
                        }
                    }
                } else {
                    blend = 24.0;
                }
            }
            Act::Roll => {
                array = wolf::TUCKED.clone();
                blend = 24.0;
                closed = true;
            }
            Act::Purr => {
                blend = 22.0;
                { let _av = (t > 0.15); closed = _av; happy = _av };
                let mut num6: f64 = cat::rub(t);
                art.hearts = (t + 0.01);
                array[(2) as usize] += 3.0;
                array[(3) as usize] += (1.0 + (num6 * 1.5));
                array[(4) as usize] += (8.0 + (1.5 * (((t * 12.0)) as f64).cos()));
                array[(5) as usize] += (3.0 + (num6 * 5.0));
                array[(18) as usize] = (3.0 + (num6 * 13.0));
            }
            Act::Jump => {
                blend = 30.0;
                let mut num10: f64 = cat::leap(t);
                { let _av = (num10 > 0.0); closed = _av; happy = _av };
                if (num10 > 0.0) {
                    array[(5) as usize] -= 1.0;
                    array[(18) as usize] = -(8.0);
                    array[(6) as usize] = -(5.0);
                    array[(8) as usize] = 5.0;
                    array[(7) as usize] = -(4.0);
                    array[(9) as usize] = -(2.0);
                    { let _av = 2.0; array[(13) as usize] = _av; array[(10) as usize] = _av };
                    { let _av = -(61.0); array[(14) as usize] = _av; array[(11) as usize] = _av };
                    { let _av = 29.0; array[(15) as usize] = _av; array[(12) as usize] = _av };
                    yaw_speed = ((if ((art.combo >= 3)) { 15.0 } else { 0.0 }));
                } else {
                    array[(1) as usize] += 6.0;
                    array[(3) as usize] += 8.0;
                    array[(5) as usize] += 9.0;
                    { let _av = -(8.0); array[(13) as usize] = _av; array[(10) as usize] = _av };
                }
            }
            Act::Dizzy => {
                if (t < 1.15) {
                    yaw_speed = 17.0;
                    array[(19) as usize] = (10.0 * (((t * 20.0)) as f64).sin());
                    art.swirl = (t > 0.6);
                    { let _av = -(46.0); array[(14) as usize] = _av; array[(11) as usize] = _av };
                    { let _av = 31.0; array[(15) as usize] = _av; array[(12) as usize] = _av };
                    { let _av = 0.0; array[(13) as usize] = _av; array[(10) as usize] = _av };
                } else if (t < 2.9) {
                    array = wolf::SEATED.clone();
                    blend = 22.0;
                    art.swirl = true;
                    art.stars = (t - 1.1);
                    yaw_target = ((if ((((art.yaw) as f64).cos() < 0.0)) { 1.9915926535897932 } else { 1.15 }));
                    array[(17) as usize] = 10.0;
                    array[(19) as usize] = (13.0 * (((now * 5.0)) as f64).sin());
                    array[(4) as usize] += (2.0 * ((((now * 5.0) + 1.0)) as f64).sin());
                } else {
                    blend = 10.0;
                    array[(19) as usize] = (9.0 * (((t * 22.0)) as f64).sin());
                }
            }
            Act::Stretch => {
                blend = 9.0;
                { let _av = ((t > 0.2) && (t < 0.9)); closed = _av; happy = _av };
                array[(1) as usize] = -(32.0);
                array[(3) as usize] = -(50.0);
                array[(5) as usize] = -(68.0);
                array[(18) as usize] = -(12.0);
                { let _av = 0.0; array[(13) as usize] = _av; array[(10) as usize] = _av };
                { let _av = -(62.0); array[(14) as usize] = _av; array[(11) as usize] = _av };
                { let _av = 30.0; array[(15) as usize] = _av; array[(12) as usize] = _av };
            }
            Act::Meow => {
                array[(2) as usize] = -(2.0);
                array[(4) as usize] = -(3.0);
                array[(5) as usize] = -(65.0);
                array[(18) as usize] = -(10.0);
                { let _av = (t > 0.1); closed = _av; happy = _av };
                array[(10) as usize] = 16.0;
                array[(11) as usize] = -(50.0);
                array[(12) as usize] = 17.0;
                array[(13) as usize] = -(4.0);
                array[(14) as usize] = -(27.0);
                array[(15) as usize] = 19.0;
            }
            Act::Play => {
                array = wolf::LEANING.clone();
                blend = 30.0;
                turn = 16.0;
                let mut num7: f64 = (16.0 * ((0.0) as f64).max((((art.yaw) as f64).sin()) as f64));
                {
                    let mut j: i32 = 0;
                    while (j < 2) {
                        let mut num8: f64 = (phase + (((j) as f64) * std::f64::consts::PI));
                        array[((6 + (j * 2))) as usize] += (((num8) as f64).cos() * 8.0);
                        array[((7 + (j * 2))) as usize] = (((0.0 - ((0.0) as f64).max(((0.0 - ((num8) as f64).sin())) as f64))) * 5.0);
                        array[((10 + (j * 3))) as usize] += ((num8) as f64).sin();
                        array[((11 + (j * 3))) as usize] += (num7 + (((num8) as f64).cos() * 1.5));
                        { let _o = j; j += 1; _o };
                    }
                }
                array[(1) as usize] += (((phase * 2.0)) as f64).sin();
                array[(5) as usize] -= (((phase * 2.0)) as f64).sin();
            }
            Act::Loading => {
                array = wolf::SEATED.clone();
                art.spinner = (now + 0.01);
                array[(18) as usize] = -(6.0);
            }
            _ => {
                if (rest > 0) {
                    array = (match rest { 2 => wolf::PRONE.clone(), 1 => wolf::SEATED.clone(), _ => wolf::ASLEEP.clone() }).clone();
                }
                blend = ((((if ((rest >= 2)) { 5 } else { ((if ((rest == 1)) { 8 } else { 14 })) }))) as f64);
                let mut num5: f64 = (((now * ((if ((rest == 3)) { 1.9 } else { 2.6 })))) as f64).sin();
                array[(3) as usize] += (num5 * 0.5);
                array[(5) as usize] += (num5 * 0.7);
                if (rest == 3) {
                    closed = true;
                    art.zzz = t;
                }
            }
        }
    }
    let mut num11: f64 = ((((if (((act == Act::Purr) || (act == Act::Play))) { 9 } else { ((if moving { 8 } else { 3 })) }))) as f64);
    if ((rest < 3) && (act != Act::Roll)) {
        array[(16) as usize] += ((((now * num11)) as f64).sin() * 7.0);
    }
    art.v_adjust(&mut array, act, t, moving, run, now);
    cat::ears(art, act, t, moving, run, rest, now, dt);
    let mut num12: f64 = ((art.face_you * ((art.yaw) as f64).cos()) * ((0.0) as f64).max((((1.0) as f64).min(((1.0 + (2.0 * ((art.yaw) as f64).sin()))) as f64)) as f64));
    if (((act == Act::None) && !(moving)) && (rest < 2)) {
        num12 += (art.glance * (((now * 0.7)) as f64).sin());
    }
    art.head_turn = (num12 + { let _ha666 = (art.head_turn - num12); cat::spring(_ha666, &mut art.head_v, 14.0, dt) });
    cat::settle(art, array.clone(), blend, turn, yaw_speed, yaw_target, dt);
    cat::bound(art, act, t);
    art.closed = closed;
    art.happy = happy;
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
}

pub fn body(art: &mut Art) -> Vec<f64> {
    return art.pose.clone();
}

pub fn build(art: &mut Art) {
    wolf::add_tail(art);
    wolf::add_legs(art);
    wolf::add_trunk(art);
    wolf::add_arms(art);
    wolf::add_collar(art);
    wolf::add_head(art);
}

pub fn add(art: &mut Art, mut depth: f64, mut fill: Option<Brush>, mut more: Option<MoreFn>, shapes: &[Geometry]) {
    { let _pa = Piece { depth: (depth + ((((art.pieces.clone().len() as i32)) as f64) * 0.0001)), fill: fill.clone(), shapes: shapes.to_vec(), more: more.clone(), ..Default::default() }; art.pieces.push(_pa) };
}

pub fn blend(art: &mut Art) {
    { let _wi668 = (((art.pieces.clone().len() as i32) - 1)) as usize; art.pieces[_wi668].blend = true };
}

pub fn near(art: &mut Art, mut x: f64, mut z: f64) -> f64 {
    return ((x * art.sin) + (z * art.cos));
}

pub fn h(art: &mut Art, mut x: f64, mut y: f64, mut z: f64) -> Point {
    return cat::on_head(art, (x * 1.0638297872340425), (y * 1.0638297872340425), (z * 1.0638297872340425));
}

pub fn f(art: &mut Art, mut z: f64, mut y: f64) -> Point {
    let mut x: f64 = wolf::h(art, ((19.0 * ((((0.0) as f64).max(((1.0 - ((z * z) / 400.0))) as f64)) as f64).sqrt()) + (6.0 * ((((((0.0 - z)) * z) / 64.0)) as f64).exp())), y, z).x;
    return cat::p(x, (art.q.clone()[(5) as usize].clone() + (((((y * art.tilt_cos) + (19.0 * art.tilt_sin)) + (z * art.roll_sin))) * 0.94)));
}

pub fn mid(mut a: Point, mut b: Point, mut t: f64) -> Point {
    return cat::p((a.x + (((b.x - a.x)) * t)), (a.y + (((b.y - a.y)) * t)));
}

pub fn cone(mut a: Point, mut ra: f64, mut b: Point, mut rb: f64) -> Geometry {
    let mut num: f64 = (b.x - a.x);
    let mut num2: f64 = (b.y - a.y);
    let mut num3: f64 = ((((num * num) + (num2 * num2))) as f64).sqrt();
    if (num3 <= ((((ra - rb)) as f64).abs() + 0.001)) {
        if !(((ra > rb))) {
            return Geometry::ellipse(b, rb, rb);
        }
        return Geometry::ellipse(a, ra, ra);
    }
    let mut num4: f64 = ((num2) as f64).atan2((num) as f64);
    let mut num5: f64 = (((((ra - rb)) / num3)) as f64).acos();
    let mut func: Rc<dyn Fn(Point, f64, f64) -> Point> = {  Rc::new(move |c: Point, r: f64, w: f64| {cat::p((c.x + (r * ((w) as f64).cos())), (c.y + (r * ((w) as f64).sin())))}) };
    let mut stream_geometry: Geometry = Geometry::Empty;
    let mut stream_geometry_context: Vec<PathCmd> = Vec::new();
    stream_geometry_context.push(PathCmd::MoveTo(func.clone()(a, ra, (num4 + num5)), true));
    stream_geometry_context.push(PathCmd::ArcTo { end: func.clone()(a, ra, (num4 - num5)), size: Size { width: ra, height: ra }, rot_deg: 0.0, is_large: (num5 < (std::f64::consts::PI / 2.0)), clockwise: true });
    stream_geometry_context.push(PathCmd::LineTo(func.clone()(b, rb, (num4 - num5))));
    stream_geometry_context.push(PathCmd::ArcTo { end: func.clone()(b, rb, (num4 + num5)), size: Size { width: rb, height: rb }, rot_deg: 0.0, is_large: (num5 > (std::f64::consts::PI / 2.0)), clockwise: true });
    stream_geometry = Geometry::stream(stream_geometry_context.clone(), FillRule::EvenOdd);
    return stream_geometry.clone();
}

pub fn group(all: &[Geometry]) -> Geometry { Geometry::group(all.to_vec(), FillRule::Nonzero) }
pub fn poly(mut closed: bool, p: &[Point]) -> Geometry {
    let mut stream_geometry: Geometry = Geometry::Empty;
    let mut stream_geometry_context: Vec<PathCmd> = Vec::new();
    stream_geometry_context.push(PathCmd::MoveTo(p[(0) as usize].clone(), closed));
    {
        let mut i: i32 = 1;
        while (i < (p.len() as i32)) {
            stream_geometry_context.push(PathCmd::LineTo(p[(i) as usize].clone()));
            { let _o = i; i += 1; _o };
        }
    }
    stream_geometry = Geometry::stream(stream_geometry_context.clone(), FillRule::EvenOdd);
    return stream_geometry.clone();
}

pub fn bent(mut closed: bool, p: &[Point]) -> Geometry {
    let mut stream_geometry: Geometry = Geometry::Empty;
    let mut stream_geometry_context: Vec<PathCmd> = Vec::new();
    stream_geometry_context.push(PathCmd::MoveTo(p[(0) as usize].clone(), closed));
    {
        let mut i: i32 = 1;
        while ((i + 1) < (p.len() as i32)) {
            stream_geometry_context.push(PathCmd::QuadTo(p[(i) as usize].clone(), p[((i + 1)) as usize].clone()));
            i += 2;
        }
    }
    stream_geometry = Geometry::stream(stream_geometry_context.clone(), FillRule::EvenOdd);
    return stream_geometry.clone();
}

pub fn leaf(mut foot: Point, mut tip: Point, mut w: f64) -> Geometry {
    let mut num: f64 = (tip.x - foot.x);
    let mut num2: f64 = (tip.y - foot.y);
    let mut num3: f64 = ((1E-06) as f64).max((((((num * num) + (num2 * num2))) as f64).sqrt()) as f64);
    let mut num4: f64 = ((((0.0 - num2)) / num3) * w);
    let mut num5: f64 = ((num / num3) * w);
    return wolf::bent(true, &[cat::p((foot.x - num4), (foot.y - num5)), cat::p(((foot.x - (num4 * 0.75)) + (num * 0.6)), ((foot.y - (num5 * 0.75)) + (num2 * 0.6))), tip, cat::p(((foot.x + (num4 * 0.75)) + (num * 0.6)), ((foot.y + (num5 * 0.75)) + (num2 * 0.6))), cat::p((foot.x + num4), (foot.y + num5))]);
}

pub fn draw_3(art: &mut Art, dc: &mut DrawingContext, mut ppu: f64, mut reuse: bool) {
    art.cos = ((art.yaw) as f64).cos();
    art.sin = ((art.yaw) as f64).sin();
    let mut array: Vec<f64> = art.v_body();
    {
        let mut i: i32 = 0;
        while (i < 6) {
            let mut point: Point = cat::see(art, array.clone()[(i) as usize].clone(), array.clone()[((i + 1)) as usize].clone(), 0.0, 1.0);
            art.q[(i) as usize] = point.x;
            art.q[((i + 1)) as usize] = point.y;
            i += 2;
        }
    }
    art.head_cos = (((art.yaw + art.head_turn)) as f64).cos();
    art.head_sin = (((art.yaw + art.head_turn)) as f64).sin();
    let mut num: f64 = ((((art.pose.clone()[(18) as usize].clone() + (art.look_y * 4.0))) * std::f64::consts::PI) / 180.0);
    art.tilt_cos = ((num) as f64).cos();
    art.tilt_sin = ((num) as f64).sin();
    art.roll_sin = ((((art.pose.clone()[(19) as usize].clone() * std::f64::consts::PI) / 180.0)) as f64).sin();
    art.pieces.clear();
    art.v_build();
    art.pieces.sort_by(|m, n| m.depth.partial_cmp(&n.depth).unwrap_or(std::cmp::Ordering::Equal));
    if (art.shrink != 1.0) {
        dc.push_transform(&(Transform::Scale(art.shrink, art.shrink, 0.0, 0.0)));
    }
    let mut num2: f64 = ((1.0 - (art.rise * 0.015)) - (art.hop * 0.008));
    dc.draw_ellipse(Some(&(cat::SHADOW.clone())), None, cat::p((((art.q.clone()[(0) as usize].clone() + art.q.clone()[(4) as usize].clone())) / 2.0), 1.0), (((27.0 + (((((art.pose.clone()[(0) as usize].clone() - art.pose.clone()[(4) as usize].clone())) as f64).abs() * 0.5) * ((art.cos) as f64).abs()))) * num2), (8.0 * num2));
    dc.push_transform(&(Transform::Translate(0.0, ((0.0 - art.rise) - art.hop))));
    dc.push_transform(&(Transform::Scale((1.0 + (art.squash * 0.7)), (1.0 - art.squash), 0.0, 0.0)));
    dc.push_transform(&(Transform::Rotate(art.spin, 0.0, -(26.0))));
    let mut pen: Pen = cat::line(art.colours.clone().outline, 3.4);
    let mut pen2: Pen = cat::line(art.colours.clone().detail, 0.9);
    for piece in art.pieces.clone().iter().cloned() {
        let mut shapes: Vec<Geometry> = piece.clone().shapes;
        let mut array2: Vec<Geometry> = shapes.clone();
        for geometry in array2.clone().iter().cloned() {
            dc.draw_geometry(Some(&(art.colours.clone().outline)), Some(&(pen.clone())), &(geometry.clone()));
        }
    }
    let mut flag: bool = false;
    for piece2 in art.pieces.clone().iter().cloned() {
        if !(piece2.clone().blend) {
            let mut shapes2: Vec<Geometry> = piece2.clone().shapes;
            for geometry2 in shapes2.clone().iter().cloned() {
                dc.draw_geometry(None, Some(&(pen2.clone())), &(geometry2.clone()));
            }
        } else if !(flag) {
            flag = true;
            for piece3 in art.pieces.clone().iter().cloned() {
                let mut array3: Vec<Geometry> = ((if piece3.clone().blend { piece3.clone().shapes } else { vec![Geometry::Empty; (0) as usize] }));
                for geometry3 in array3.clone().iter().cloned() {
                    dc.draw_geometry(None, Some(&(pen2.clone())), &(geometry3.clone()));
                }
            }
        }
        let mut shapes3: Vec<Geometry> = piece2.clone().shapes;
        let mut array4: Vec<Geometry> = shapes3.clone();
        for geometry4 in array4.clone().iter().cloned() {
            dc.draw_geometry(piece2.clone().fill.as_ref(), None, &(geometry4.clone()));
        }
        if piece2.more.is_some() {
            if let Some(ref _m) = piece2.more { _m(art, dc) };
        }
    }
    dc.pop();
    dc.pop();
    art.q[(5) as usize] -= art.head_room;
    if (art.shrink != 1.0) {
        dc.pop();
        dc.pop();
        dc.push_transform(&(Transform::Translate(0.0, ((((0.0 - art.rise) - art.hop)) * art.shrink))));
        art.q[(4) as usize] *= art.shrink;
        art.q[(5) as usize] = ((art.q.clone()[(5) as usize].clone() * art.shrink) + (35.0 * ((1.0 - art.shrink))));
    }
    cat::extras(art, dc);
    dc.pop();
}

pub fn add_tail(art: &mut Art) {
    let mut side: f64 = 0.95;
    let mut num: f64 = ((art.pose.clone()[(16) as usize].clone() * std::f64::consts::PI) / 180.0);
    let mut ca: f64 = ((num) as f64).cos();
    let mut sa: f64 = ((num) as f64).sin();
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); let mut ca = ca.clone(); let mut sa = sa.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {
    let mut num2: f64 = (u - 6.0);
    let mut num3: f64 = (v + 4.0);
    let mut num4: f64 = ((6.0 + (num2 * ca)) - (num3 * sa));
    let mut num5: f64 = ((-(4.0) + (num2 * sa)) + (num3 * ca));
    return { let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, (_snap.pose.clone()[(0) as usize].clone() - (num4 * ((side) as f64).cos())), ((_snap.pose.clone()[(1) as usize].clone() + 6.0) + num5), (num4 * ((side) as f64).sin()), 0.4) };
    }) };
    let mut shape: Geometry = wolf::bent(true, &[func.clone()(6.0, -(9.0)), func.clone()(15.0, -(7.0)), func.clone()(19.0, -(10.0)), func.clone()(21.0, -(15.0)), func.clone()(24.0, -(21.0)), func.clone()(29.0, -(16.0)), func.clone()(29.0, -(11.0)), func.clone()(32.0, -(15.0)), func.clone()(37.0, -(21.0)), func.clone()(41.0, -(9.0)), func.clone()(36.0, -(2.0)), func.clone()(38.0, 0.0), func.clone()(39.0, 1.0), func.clone()(24.0, 11.0), func.clone()(6.0, 6.0)]);
    let mut tips: Geometry = wolf::poly(true, &[func.clone()(16.0, -(40.0)), func.clone()(60.0, -(40.0)), func.clone()(60.0, 30.0), func.clone()(30.0, 30.0), func.clone()(27.0, 5.0), func.clone()(15.0, -(1.0)), func.clone()(20.0, -(4.0)), func.clone()(17.0, -(9.0))]);
    { let _ha670 = { let _ha669 = (art.pose.clone()[(0) as usize].clone() - (18.0 * ((side) as f64).cos())); wolf::near(art, _ha669, (18.0 * ((side) as f64).sin())) }; let _ha671 = Some(art.colours.clone().fur); let _ha672 = Some({ let mut shape = shape.clone(); let mut tips = tips.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(shape.clone()));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(tips.clone()));
    dc.pop();
    }) as MoreFn }); wolf::add(art, _ha670, _ha671, _ha672, &[shape.clone()]) };
}

pub fn add_legs(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: f64 = (((((if ((i != 0)) { 1 } else { (-(1)) }))) as f64) * art.pose.clone()[(17) as usize].clone());
            let mut num2: f64 = art.pose.clone()[((6 + (i * 2))) as usize].clone();
            let mut y: f64 = (art.pose.clone()[((7 + (i * 2))) as usize].clone() - 4.2);
            let mut point: Point = { let _ha673 = art.pose.clone()[(0) as usize].clone(); let _ha674 = (art.pose.clone()[(1) as usize].clone() + 6.0); cat::see(art, _ha673, _ha674, (num * 0.9), 1.0) };
            let mut point2: Point = cat::see(art, num2, y, num, 1.0);
            let mut b: Point = cat::see(art, (num2 + 2.4), y, num, 1.0);
            let mut shape: Geometry = wolf::group(&[wolf::cone(point, 4.4, point2, 4.1), wolf::cone(point2, 4.1, b, 4.1)]);
            let mut sock: Geometry = wolf::group(&[wolf::cone(wolf::mid(point2, point, 0.12), 6.0, point2, 6.0), wolf::cone(point2, 6.0, b, 6.0)]);
            let mut num3: f64 = ({ let _ha675 = (((num2 + art.pose.clone()[(0) as usize].clone())) / 2.0); wolf::near(art, _ha675, num) } - 1.0);
            { let _ha676 = (if ((art.pose.clone()[(1) as usize].clone() < -(20.0))) { (((num3 * 0.05) - 2.0)) } else { num3 }); let _ha677 = Some(art.colours.clone().fur); let _ha678 = Some({ let mut shape = shape.clone(); let mut sock = sock.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.push_clip(&(shape.clone()));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(sock.clone()));
            dc.pop();
            }) as MoreFn }); wolf::add(art, _ha676, _ha677, _ha678, &[shape.clone()]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_trunk(art: &mut Art) {
    { let _ha685 = Some(art.colours.clone().fur); let _ha686 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    if !(((((0.63 * _art.sin) - (0.77 * _art.cos)) < 0.15))) {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = _art.clone_proj(); Rc::new(move |t: f64, h: f64| {
        let mut num: f64 = (-(0.22) + (t / 18.0));
        let mut num2: f64 = (0.0 - ((9.6 - (3.1 * h))));
        let mut num3: f64 = (_snap.pose.clone()[(2) as usize].clone() - _snap.pose.clone()[(0) as usize].clone());
        let mut num4: f64 = (_snap.pose.clone()[(3) as usize].clone() - _snap.pose.clone()[(1) as usize].clone());
        return { let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.pose.clone()[(0) as usize].clone() + (num3 * num)) + (((132.0 - (num2 * num2))) as f64).sqrt()), (_snap.pose.clone()[(1) as usize].clone() + (num4 * num)), num2, 0.3) };
        }) };
        let mut pen: Pen = cat::line(wolf::INK.clone(), 0.75);
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(0.0, 1.0), func.clone()(0.0, 0.0), func.clone()(2.8, 0.0)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(3.6, 1.0), func.clone()(3.6, 0.5), func.clone()(6.2, 0.5)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(6.2, 1.0), func.clone()(6.2, 0.0), func.clone()(3.8, 0.0)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(7.2, 1.0), func.clone()(7.2, 0.0)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(9.8, 1.0), func.clone()(7.6, 0.5), func.clone()(9.8, 0.0)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(10.8, 0.0), func.clone()(10.8, 1.0), func.clone()(13.4, 0.0), func.clone()(13.4, 1.0)])));
    }
    }) as MoreFn }); let _ha687 = vec![{ let _ha683 = { let _ha679 = art.q.clone()[(0) as usize].clone(); let _ha680 = art.q.clone()[(1) as usize].clone(); cat::p(_ha679, _ha680) }; let _ha684 = { let _ha681 = art.q.clone()[(2) as usize].clone(); let _ha682 = art.q.clone()[(3) as usize].clone(); cat::p(_ha681, _ha682) }; wolf::cone(_ha683, 12.6, _ha684, 9.0) }]; wolf::add(art, 0.0, _ha685, _ha686, &_ha687) };
}

pub fn add_arms(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = ((if ((i != 0)) { 1 } else { (-(1)) }));
            let mut num2: f64 = art.pose.clone()[(2) as usize].clone();
            let mut num3: f64 = (art.pose.clone()[(3) as usize].clone() + 2.5);
            let mut num4: f64 = (((num * 8)) as f64);
            let mut num5: f64 = (art.pose.clone()[((10 + (i * 3))) as usize].clone() - num2);
            let mut num6: f64 = (art.pose.clone()[((11 + (i * 3))) as usize].clone() - num3);
            let mut num7: f64 = ((((num) as f64) * art.pose.clone()[((12 + (i * 3))) as usize].clone()) - num4);
            let mut val: f64 = (((((num5 * num5) + (num6 * num6)) + (num7 * num7))) as f64).sqrt();
            let mut num8: f64 = ((1.0) as f64).min(((24.0 / ((1E-06) as f64).max((val) as f64))) as f64);
            num5 = (num2 + (num5 * num8));
            num6 = (num3 + (num6 * num8));
            num7 = (num4 + (num7 * num8));
            let mut a: Point = cat::see(art, num2, num3, num4, 1.0);
            let mut b: Point = cat::see(art, num5, num6, num7, 1.0);
            let mut num9: f64 = wolf::near(art, num5, num7);
            let mut depth: f64 = ((if (((num9 > 14.0) && (num6 < num3))) { 16.0 } else { (((((num9 + wolf::near(art, num2, num4))) / 2.0) + 0.5)) }));
            { let _ha688 = Some(art.colours.clone().fur); let _ha689 = Some({ let mut a = a.clone(); let mut b = b.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            let mut num10: f64 = (b.x - a.x);
            let mut num11: f64 = (b.y - a.y);
            let mut num12: f64 = ((((num10 * num10) + (num11 * num11))) as f64).sqrt();
            if !(((num12 < 5.0))) {
                num10 /= num12;
                num11 /= num12;
                {
                    let mut j: i32 = -(1);
                    while (j <= 1) {
                        dc.draw_line(&(cat::line(wolf::CLAW.clone(), 1.0)), cat::p(((b.x + (num10 * 1.2)) - ((num11 * ((j) as f64)) * 1.3)), ((b.y + (num11 * 1.2)) + ((num10 * ((j) as f64)) * 1.3))), cat::p(((b.x + (num10 * 3.4)) - ((num11 * ((j) as f64)) * 1.3)), ((b.y + (num11 * 3.4)) + ((num10 * ((j) as f64)) * 1.3))));
                        j += 2;
                    }
                }
            }
            }) as MoreFn }); wolf::add(art, depth, _ha688, _ha689, &[wolf::cone(a, 3.6, b, 4.0)]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_collar(art: &mut Art) {
    let mut array: Vec<f64> = vec![-(14.0), 14.0, -(54.0), 54.0, -(94.0), 94.0, -(136.0), 136.0, 180.0];
    let mut list: Vec<Geometry> = Vec::new();
    let mut list2: Vec<Geometry> = Vec::new();
    let mut func: Rc<dyn Fn(f64, f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |deg: f64, r: f64, y: f64| {
    let mut num4: f64 = ((deg * std::f64::consts::PI) / 180.0);
    return { let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, (_snap.pose.clone()[(2) as usize].clone() + (r * ((num4) as f64).cos())), (_snap.pose.clone()[(3) as usize].clone() + y), (r * ((num4) as f64).sin()), 0.7) };
    }) };
    let mut array2: Vec<f64> = array.clone();
    let mut array3: Vec<f64> = array2.clone();
    for num2 in array3.clone().iter().cloned() {
        let mut num3: f64 = ((num2 * std::f64::consts::PI) / 180.0);
        (if ((wolf::near(art, ((num3) as f64).cos(), ((num3) as f64).sin()) > -(0.05))) { &mut list } else { &mut list2 }).push(wolf::poly(true, &[func.clone()((num2 - 21.0), 10.5, -(2.0)), func.clone()(num2, 19.5, 11.0), func.clone()((num2 + 21.0), 10.5, -(2.0))]));
    }
    list.push(Geometry::ellipse({ let _ha690 = art.q.clone()[(2) as usize].clone(); let _ha691 = (art.q.clone()[(3) as usize].clone() - 2.0); cat::p(_ha690, _ha691) }, 11.0, 4.5));
    wolf::add(art, 10.0, Some(wolf::COLLAR.clone()), None, &(list.clone()));
    if ((list2.clone().len() as i32) > 0) {
        wolf::add(art, -(9.0), Some(wolf::COLLAR.clone()), None, &(list2.clone()));
    }
}

pub fn add_head(art: &mut Art) {
    let mut list: Vec<Geometry> = Vec::new();
    let mut radius_x: f64 = (((((529.0 * art.head_sin) * art.head_sin) + ((380.25 * art.head_cos) * art.head_cos))) as f64).sqrt();
    let mut geometry: Geometry = Geometry::ellipse({ let _ha692 = art.q.clone()[(4) as usize].clone(); let _ha693 = art.q.clone()[(5) as usize].clone(); cat::p(_ha692, _ha693) }, radius_x, 16.8);
    let mut geometry2: Geometry = Geometry::ellipse({ let _ha694 = (6.5 - (7.0 * ((0.0) as f64).max((art.head_sin) as f64))); wolf::h(art, 14.5, _ha694, 0.0) }, 9.0, 8.0);
    list.push(geometry.clone());
    list.push(geometry2.clone());
    let mut num: f64 = (9.0 + (15.0 * ((art.head_cos) as f64).abs()));
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            list.push(wolf::bent(true, &[wolf::h(art, 0.0, -(13.5), (((i * 15)) as f64)), wolf::h(art, (((0.0 - num)) * 0.4), -(5.0), (((i * 22)) as f64)), wolf::h(art, (0.0 - num), -(2.6), (((i * 30)) as f64)), wolf::h(art, (((0.0 - num)) * 0.6), 1.0, (((i * 24)) as f64)), wolf::h(art, (((0.0 - num)) * 0.5), 4.8, (((i) as f64) * 21.5)), wolf::h(art, (((0.0 - num)) * 0.6), 5.5, (((i * 24)) as f64)), wolf::h(art, (((0.0 - num)) * 0.8), 6.4, (((i * 27)) as f64)), wolf::h(art, (((0.0 - num)) * 0.3), 14.0, (((i * 18)) as f64)), wolf::h(art, 0.0, 16.0, (((i * 6)) as f64))]));
            i += 2;
        }
    }
    let mut inner: Vec<Geometry> = vec![Geometry::Empty; (2) as usize];
    {
        let mut j: i32 = -(1);
        while (j <= 1) {
            let mut num2: f64 = ((-(0.3)) as f64).max((((1.0) as f64).min((art.ear.clone()[((if ((j >= 0)) { 1 } else { 0 })) as usize].clone()) as f64)) as f64);
            let mut point: Point = wolf::h(art, -(1.0), -(11.5), (((j * 11)) as f64));
            let mut point2: Point = wolf::h(art, (-(2.0) - (14.0 * num2)), (-(36.0) + (7.0 * num2)), (((j) as f64) * ((12.0 + (3.0 * num2)))));
            list.push(wolf::leaf(point, point2, 5.4));
            let mut num3: f64 = cat::facing(art, 1.0, 0.0, (0.25 * ((j) as f64)));
            if (num3 > 0.12) {
                inner[((((j + 1)) / 2)) as usize] = wolf::leaf(wolf::mid(point, point2, 0.2), wolf::mid(point, point2, 0.76), (2.3 * ((1.0) as f64).min(((num3 * 1.4)) as f64)));
            }
            j += 2;
        }
    }
    let mut face: Geometry = wolf::group(&[geometry.clone(), geometry2.clone()]);
    { let _ha695 = Some(art.colours.clone().fur); let _ha696 = Some({ let mut inner = inner.clone(); let mut face = face.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    let mut array: Vec<Geometry> = inner.clone();
    let mut array2: Vec<Geometry> = array.clone();
    for geometry3 in array2.clone().iter().cloned() {
        if !matches!(geometry3, Geometry::Empty) {
            dc.draw_geometry(Some(&(wolf::INNER_EAR_DARK.clone())), Some(&(cat::line(wolf::INNER_EAR_DARK.clone(), 0.8))), &(geometry3.clone()));
        }
    }
    if !(((cat::facing(_art, 1.0, 0.0, 0.0) < -(0.05)))) {
        dc.push_clip(&(face.clone()));
        wolf::wolf_eye(_art, dc, 1);
        wolf::wolf_eye(_art, dc, -(1));
        wolf::snout(_art, dc);
        dc.pop();
    }
    }) as MoreFn }); wolf::add(art, 15.0, _ha695, _ha696, &(list.clone())) };
}

pub fn side_shows(art: &mut Art, mut side: i32) -> bool {
    return (((0.93 * art.head_sin) + ((0.37 * ((side) as f64)) * art.head_cos)) > 0.5);
}

pub fn wolf_eye(art: &mut Art, dc: &mut DrawingContext, mut side: i32) {
    if !(wolf::side_shows(art, side)) {
        return;
    }
    let mut num: i32 = ((if ((side <= 0)) { 1 } else { 0 }));
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); let mut _snap = art.clone_proj(); Rc::new(move |z: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); wolf::f(&mut _sc, (z * ((side) as f64)), y) }}) };
    let mut pen: Pen = cat::line(wolf::INK.clone(), 1.2);
    if art.swirl {
        let mut array: Vec<Point> = vec![Point::default(); (27) as usize];
        {
            let mut num2: i32 = 0;
            while (num2 < (array.clone().len() as i32)) {
                let _ri697 = (num2) as usize;
                array[_ri697] = func.clone()((9.6 + (((((((num2) as f64) * 0.5)) as f64).cos() * ((num2) as f64)) * 0.21)), (-(2.0) + (((((((num2) as f64) * 0.5)) as f64).sin() * ((num2) as f64)) * 0.21)));
                { let _o = num2; num2 += 1; _o };
            }
        }
        dc.draw_geometry(None, Some(&(cat::line(wolf::EYE_DEEP.clone()[(num) as usize].clone(), 3.0))), &(wolf::poly(false, &(array.clone()))));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &(array.clone()))));
        return;
    }
    if art.closed {
        let mut num3: f64 = ((((if art.happy { (-(5)) } else { 4 }))) as f64);
        dc.draw_geometry(None, Some(&(cat::line(wolf::INK.clone(), 1.6))), &(wolf::bent(false, &[func.clone()(15.0, -(2.0)), func.clone()(10.0, (-(2.0) + (num3 * 1.6))), func.clone()(4.8, -(1.0))])));
        return;
    }
    let mut geometry: Geometry = wolf::bent(true, &[func.clone()(15.4, -(7.0)), func.clone()(10.0, -(8.6)), func.clone()(6.4, -(4.6)), func.clone()(4.2, -(2.2)), func.clone()(4.3, 0.4), func.clone()(5.2, 3.4), func.clone()(8.9, 2.9), func.clone()(14.6, 2.4), func.clone()(15.4, -(7.0))]);
    dc.draw_geometry(Some(&(wolf::EYE_LIGHT.clone()[(num) as usize].clone())), None, &(geometry.clone()));
    dc.push_clip(&(geometry.clone()));
    let mut num4: f64 = (9.2 - ((art.look_x * ((side) as f64)) * 0.5));
    let mut num5: f64 = (-(1.9) + (art.look_y * 0.4));
    let mut array2: Vec<Point> = vec![Point::default(); (20) as usize];
    {
        let mut num6: i32 = 0;
        while (num6 < 20) {
            let _ri698 = (num6) as usize;
            array2[_ri698] = func.clone()((num4 + (5.4 * ((((((num6) as f64) * std::f64::consts::PI) / 10.0)) as f64).cos())), ((num5 + 0.8) + (5.0 * ((((((num6) as f64) * std::f64::consts::PI) / 10.0)) as f64).sin())));
            { let _o = num6; num6 += 1; _o };
        }
    }
    dc.draw_geometry(Some(&(wolf::EYE_DEEP.clone()[(num) as usize].clone())), None, &(wolf::poly(true, &(array2.clone()))));
    let mut array3: Vec<Point> = vec![Point::default(); ((if ((num == 0)) { 10 } else { 24 })) as usize];
    {
        let mut num7: i32 = 0;
        while (num7 < (array3.clone().len() as i32)) {
            let mut num8: f64 = ((((((num7 * 2))) as f64) * std::f64::consts::PI) / (((array3.clone().len() as i32)) as f64));
            if (num == 0) {
                let mut num9: f64 = ((if (((num7 % 2) == 0)) { 3.1 } else { 1.4 }));
                let _ri699 = (num7) as usize;
                array3[_ri699] = func.clone()((num4 + (num9 * ((num8) as f64).sin())), (num5 - (num9 * ((num8) as f64).cos())));
            } else {
                let mut num10: f64 = ((num8) as f64).cos();
                let mut num11: f64 = (16.0 * ((((num8) as f64).sin()) as f64).powf((3.0) as f64));
                let mut num12: f64 = (0.0 - (((((13.0 * num10) - (5.0 * (((2.0 * num8)) as f64).cos())) - (2.0 * (((3.0 * num8)) as f64).cos())) - (((4.0 * num8)) as f64).cos())));
                let _ri700 = (num7) as usize;
                array3[_ri700] = func.clone()((num4 + (num11 * 0.18)), (num5 + (num12 * 0.18)));
            }
            { let _o = num7; num7 += 1; _o };
        }
    }
    dc.draw_geometry(Some(&(wolf::INK.clone())), None, &(wolf::poly(true, &(array3.clone()))));
    dc.pop();
    dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, func.clone()(13.2, -(3.2)), (0.5 + (0.8 * ((1.0) as f64).min(((cat::facing(art, 0.85, 0.0, (0.5 * ((side) as f64))) + 0.2)) as f64))), 1.3);
    dc.draw_geometry(None, Some(&(pen.clone())), &(geometry.clone()));
}

pub fn snout(art: &mut Art, dc: &mut DrawingContext) {
    let mut pen: Pen = cat::line(wolf::INK.clone(), 1.2);
    dc.draw_geometry(Some(&(art.colours.clone().fur)), None, &(wolf::bent(true, &[wolf::f(art, 10.4, 4.8), wolf::f(art, 5.4, 0.4), wolf::f(art, 0.0, 0.4), wolf::f(art, -(5.4), 0.4), wolf::f(art, -(10.4), 4.8), wolf::f(art, 0.0, 14.0), wolf::f(art, 10.4, 4.8)])));
    if (art.mouth > 0.05) {
        let mut center: Point = wolf::f(art, 0.0, 11.0);
        dc.draw_ellipse(Some(&(wolf::INK.clone())), None, center, (((2.0 + (2.6 * art.mouth))) * ((0.5 + (0.5 * ((art.head_sin) as f64).abs())))), (0.8 + (3.6 * art.mouth)));
        dc.draw_ellipse(Some(&(cat::TONGUE.clone())), None, cat::p(center.x, (center.y + (1.6 * art.mouth))), (((1.0 + (1.6 * art.mouth))) * ((0.5 + (0.5 * ((art.head_sin) as f64).abs())))), (2.0 * art.mouth));
    }
    let mut flag: bool = wolf::side_shows(art, 1);
    let mut flag2: bool = wolf::side_shows(art, -(1));
    if flag {
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[wolf::f(art, 12.4, 7.6), wolf::f(art, 9.2, 9.8), wolf::f(art, 12.0, 11.6)])));
    }
    if flag2 {
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[wolf::f(art, -(10.0), 8.4), wolf::f(art, -(12.6), 7.4), wolf::f(art, -(11.9), 11.2)])));
    }
    dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::bent(false, &[wolf::f(art, 10.4, 4.8), wolf::f(art, 5.4, 0.4), wolf::f(art, 0.0, 0.4), wolf::f(art, -(5.4), 0.4), wolf::f(art, -(10.4), 4.8)])));
    if flag {
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::bent(false, &[wolf::f(art, 14.6, 4.2), wolf::f(art, 13.4, 10.6), wolf::f(art, 7.0, 10.9), wolf::f(art, 1.5, 10.9), wolf::f(art, 0.0, 5.6)])));
    }
    if flag2 {
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[wolf::f(art, 0.0, 5.6), wolf::f(art, -(1.6), 9.0), wolf::f(art, -(4.0), 11.0), wolf::f(art, -(6.8), 7.5), wolf::f(art, -(11.7), 8.9), wolf::f(art, -(13.0), 5.6), wolf::f(art, -(16.3), 5.9), wolf::f(art, -(16.7), 2.8)])));
    }
    dc.draw_geometry(Some(&(wolf::INK.clone())), Some(&(cat::line(wolf::INK.clone(), 0.8))), &(wolf::bent(true, &[wolf::f(art, 2.4, 2.0), wolf::f(art, 0.0, 1.2), wolf::f(art, -(2.4), 2.0), wolf::f(art, -(2.0), 4.4), wolf::f(art, 0.0, 5.2), wolf::f(art, 2.0, 4.4), wolf::f(art, 2.4, 2.0)])));
}

