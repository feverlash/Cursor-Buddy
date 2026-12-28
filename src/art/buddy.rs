#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub const RAYS: i32 = 180;
pub static COAL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#231F20".to_string()));
pub static INSIDE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8E2A35".to_string()));
pub fn flat_fn() -> ProjFn { Rc::new(|x, y| cat::p(x, y)) }
pub static LETTERS: LazyLock<HashMap<char, Vec<Vec<f64>>>> = LazyLock::new(|| HashMap::from([('A', vec![vec![0.0, 1.0, 0.35, 0.0, 0.7, 1.0], vec![0.15, 0.62, 0.55, 0.62]]), ('B', vec![vec![0.0, 0.5, 0.45, 0.48, 0.5, 0.05, 0.0, 0.0, 0.0, 1.0, 0.6, 0.95, 0.6, 0.55, 0.0, 0.5]]), ('D', vec![vec![0.0, 0.0, 0.0, 1.0, 0.45, 0.9, 0.62, 0.5, 0.45, 0.1, 0.0, 0.0]]), ('C', vec![vec![0.6, 0.15, 0.35, 0.0, 0.05, 0.25, 0.05, 0.75, 0.35, 1.0, 0.6, 0.85]]), ('G', vec![vec![0.6, 0.12, 0.35, 0.0, 0.05, 0.25, 0.05, 0.75, 0.35, 1.0, 0.62, 0.85, 0.62, 0.52, 0.38, 0.52]]), ('H', vec![vec![0.0, 0.0, 0.0, 1.0], vec![0.6, 0.0, 0.6, 1.0], vec![0.0, 0.5, 0.6, 0.5]]), ('K', vec![vec![0.0, 0.0, 0.0, 1.0], vec![0.6, 0.0, 0.0, 0.55, 0.62, 1.0]]), ('I', vec![vec![0.35, 0.0, 0.35, 1.0]]), ('S', vec![vec![0.6, 0.1, 0.3, 0.0, 0.05, 0.25, 0.6, 0.7, 0.35, 1.0, 0.0, 0.9]]), ('U', vec![vec![0.0, 0.0, 0.05, 0.8, 0.35, 1.0, 0.6, 0.8, 0.65, 0.0]]), ('V', vec![vec![0.0, 0.0, 0.35, 1.0, 0.7, 0.0]]), ('Z', vec![vec![0.0, 0.0, 0.65, 0.0, 0.0, 1.0, 0.65, 1.0]]), ('E', vec![vec![0.6, 0.0, 0.0, 0.0, 0.0, 1.0, 0.6, 1.0], vec![0.0, 0.5, 0.5, 0.5]]), ('F', vec![vec![0.6, 0.0, 0.0, 0.0, 0.0, 1.0], vec![0.0, 0.5, 0.5, 0.5]]), ('J', vec![vec![0.5, 0.0, 0.5, 0.8, 0.3, 1.0, 0.0, 0.8]]), ('L', vec![vec![0.0, 0.0, 0.0, 1.0, 0.6, 1.0]]), ('M', vec![vec![0.0, 1.0, 0.1, 0.0, 0.4, 0.6, 0.7, 0.0, 0.8, 1.0]]), ('N', vec![vec![0.0, 1.0, 0.0, 0.0, 0.6, 1.0, 0.6, 0.0]]), ('O', vec![vec![0.35, 0.0, 0.05, 0.25, 0.05, 0.75, 0.35, 1.0, 0.65, 0.75, 0.65, 0.25, 0.35, 0.0]]), ('P', vec![vec![0.0, 1.0, 0.0, 0.0, 0.55, 0.05, 0.6, 0.4, 0.0, 0.55]]), ('R', vec![vec![0.0, 1.0, 0.0, 0.0, 0.55, 0.05, 0.6, 0.4, 0.0, 0.55, 0.65, 1.0]]), ('T', vec![vec![0.0, 0.0, 0.7, 0.0], vec![0.35, 0.0, 0.35, 1.0]]), ('W', vec![vec![0.0, 0.0, 0.2, 1.0, 0.45, 0.4, 0.7, 1.0, 0.9, 0.0]]), ('X', vec![vec![0.0, 0.0, 0.65, 1.0], vec![0.65, 0.0, 0.0, 1.0]]), ('Y', vec![vec![0.0, 0.0, 0.35, 0.5, 0.7, 0.0], vec![0.35, 0.5, 0.35, 1.0]])]));

pub fn init(art: &mut Art) {
    art.is_buddy = true;
    art.deep = 0.86;
    art.bump_r = 8.0;
    art.low = 4.0;
    art.head_low = 22.0;
    art.hand_x = 3.0;
    art.arm_reach = 20.0;
    art.arm_r = 5.0;
    art.hand_r = 5.0;
}

pub fn stand_square(art: &mut Art) {
    art.square = true;
    art.face_you = 0.4;
    art.glance = 0.0;
}

pub fn measure(art: &mut Art, mut scale: f64, mut shrink: f64, mut mid_x: f64, mut head_y: f64, mut soles: f64, mut hem: f64) {
    art.sx = scale;
    art.sy = (scale / 0.94);
    art.mid_x = mid_x;
    art.mid_y = head_y;
    art.foot_y = soles;
    art.hip_h = (((soles - hem)) * art.sy);
    art.head_h = (((soles - head_y)) * art.sy);
    art.shrink = shrink;
    art.push_reach = (38.0 * shrink);
    art.paw_height = (26.0 * shrink);
    art.impact_at *= shrink;
    art.face_you = 0.7;
}

pub fn rings(art: &mut Art, p: &[f64]) {
    let mut array: Vec<Point> = buddy::smooth(false, &(p));
    let mut list: Vec<f64> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            list.push(((((art.foot_y - array.clone()[(i) as usize].clone().x)) * art.sy) - art.hip_h));
            list.push((array.clone()[(i) as usize].clone().y * art.sx));
            i += 2;
        }
    }
    art.trunk = list.clone();
}

pub fn arms(art: &mut Art, mut shoulder_x: f64, mut shoulder_y: f64, mut hand_x: f64, mut hand_y: f64, mut r: f64, mut reach: f64) {
    art.shoulder_z = (((art.mid_x - shoulder_x)) * art.sx);
    art.shoulder_up = ((((art.foot_y - shoulder_y)) * art.sy) - art.hip_h);
    art.hand_z = (((art.mid_x - hand_x)) * art.sx);
    art.hand_h = (((art.foot_y - hand_y)) * art.sy);
    art.arm_r = (r * art.sx);
    art.hand_r = (r * art.sx);
    art.arm_reach = reach;
    art.upright = art.upright.clone();
    { let _av = art.hand_x; art.upright[(13) as usize] = _av; art.upright[(10) as usize] = _av };
    { let _av = (0.0 - art.hand_h); art.upright[(14) as usize] = _av; art.upright[(11) as usize] = _av };
    { let _av = art.hand_z; art.upright[(15) as usize] = _av; art.upright[(12) as usize] = _av };
    art.pose = art.upright.clone();
}

pub fn legs(art: &mut Art, mut gap: f64, mut thigh: f64, mut foot: f64) {
    art.leg_gap = (gap * art.sx);
    art.leg_r = (thigh * art.sx);
    art.foot_r = (foot * art.sx);
}

pub fn smooth(mut closed: bool, p: &[f64]) -> Vec<Point> {
    let mut list: Vec<Point> = Vec::new();
    let mut list2: Vec<bool> = Vec::new();
    {
        let mut i: i32 = 0;
        let mut _ff48 = true;
        loop {
            if !_ff48 { i += 2; } _ff48 = false;
            if !((i < (p.len() as i32))) { break; }
            let mut point: Point = cat::p(p[(i) as usize].clone(), p[((i + 1)) as usize].clone());
            if (((list.clone().len() as i32) > 0) && (list.clone()[(((list.clone().len() as i32) - 1)) as usize].clone() == point)) {
                { let _wi49 = (((list2.clone().len() as i32) - 1)) as usize; list2[_wi49] = true };
                continue;
            }
            list.push(point);
            list2.push(false);
        }
    }
    let mut list3: Vec<Point> = Vec::new();
    let mut count: i32 = (list.clone().len() as i32);
    {
        let mut j: i32 = 0;
        while (j < ((if closed { count } else { ((count - 1)) }))) {
            let mut num: i32 = (((j + 1)) % count);
            let mut point2: Point = list.clone()[(j) as usize].clone();
            let mut point3: Point = list.clone()[(num) as usize].clone();
            let mut point4: Point = ((if ((list2.clone()[(j) as usize].clone() || ((!(closed) && (j == 0))))) { point2 } else { list.clone()[(((((j + count) - 1)) % count)) as usize].clone() }));
            let mut point5: Point = ((if ((list2.clone()[(num) as usize].clone() || ((!(closed) && (num == (count - 1)))))) { point3 } else { list.clone()[((((num + 1)) % count)) as usize].clone() }));
            {
                let mut k: i32 = 0;
                while (k < 8) {
                    let mut t: f64 = (((k) as f64) / 8.0);
                    list3.push(cat::p(buddy::curve(point4.x, point2.x, point3.x, point5.x, t), buddy::curve(point4.y, point2.y, point3.y, point5.y, t)));
                    { let _o = k; k += 1; _o };
                }
            }
            { let _o = j; j += 1; _o };
        }
    }
    if !(closed) {
        list3.push(list.clone()[((count - 1)) as usize].clone());
    }
    return list3.clone();
}

pub fn curve(mut a: f64, mut m: f64, mut n: f64, mut z: f64, mut t: f64) -> f64 {
    return (0.5 * (((((2.0 * m) + (((n - a)) * t)) + (((((((2.0 * a) - (5.0 * m)) + (4.0 * n)) - z)) * t) * t)) + ((((((((3.0 * m) - a) - (3.0 * n)) + z)) * t) * t) * t))));
}

pub fn both(half: &[f64]) -> Vec<f64> {
    let mut list: Vec<f64> = half.to_vec();
    {
        let mut num: i32 = ((half.len() as i32) - 4);
        while (num >= 2) {
            list.push((0.0 - half[(num) as usize].clone()));
            list.push(half[((num + 1)) as usize].clone());
            num -= 2;
        }
    }
    return list.clone();
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    art.bd_clock = now;
    art.bd_stride = phase;
    let mut num: f64 = ((if (((moving && run) && (act != Act::Play))) { 1.0 } else { 0.0 }));
    art.bd_go += (((num - art.bd_go)) * ((1.0 - (((((0.0 - dt)) * 8.0)) as f64).exp())));
    if (!(moving) && (((act == Act::Loading) || (((act == Act::None) && (rest == 1)))))) {
        yaw_target = (std::f64::consts::PI / 2.0);
    }
    if ((art.square && !(moving)) && (((yaw_target) as f64).sin() > 0.9)) {
        yaw_target = (std::f64::consts::PI / 2.0);
    }
    wolf::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    art.steady = (art.steady_arms && (act == Act::None));
    if (moving && (act != Act::Play)) {
        {
            let mut i: i32 = 10;
            while (i < 16) {
                p[(i) as usize] += art.hand_x;
                p[((i + 1)) as usize] = ((0.0 - art.hand_h) - 3.0);
                p[((i + 2)) as usize] = art.hand_z;
                i += 3;
            }
        }
    } else if ((p.clone()[(0) as usize].clone() == 0.0) && (p.clone()[(1) as usize].clone() == -(12.0))) {
        { let _av = (art.hand_x + 5.0); p[(13) as usize] = _av; p[(10) as usize] = _av };
        { let _av = ((-(9.0)) as f64).min((((8.0 + art.low) - art.hand_h)) as f64); p[(14) as usize] = _av; p[(11) as usize] = _av };
        { let _av = art.hand_z; p[(15) as usize] = _av; p[(12) as usize] = _av };
        p[(17) as usize] = 6.5;
        if (act == Act::Loading) {
            p[(18) as usize] = 2.0;
        }
    } else {
        if (((act != Act::Jump) && (act != Act::Stretch)) && (act != Act::Dizzy)) {
            return;
        }
        {
            let mut j: i32 = 10;
            while (j < 16) {
                if (p.clone()[((j + 1)) as usize].clone() < -(40.0)) {
                    p[((j + 1)) as usize] = -(56.0);
                    p[((j + 2)) as usize] = (art.round + 12.0);
                }
                j += 3;
            }
        }
    }
}

pub fn body(art: &mut Art) -> Vec<f64> {
    let mut array: Vec<f64> = art.pose.clone();
    let mut num: f64 = (((art.head_h - art.hip_h)) / 34.0);
    array[(1) as usize] = (((0.0 - art.low)) as f64).min((((art.pose.clone()[(1) as usize].clone() * art.hip_h) / 30.0)) as f64);
    array[(4) as usize] = (art.pose.clone()[(0) as usize].clone() + (((art.pose.clone()[(4) as usize].clone() - art.pose.clone()[(0) as usize].clone())) * 1.05));
    let mut num2: f64 = ((0.0) as f64).max((((1.0) as f64).min(((((art.pose.clone()[(1) as usize].clone() + 26.0)) / 12.0)) as f64)) as f64);
    array[(5) as usize] = (((0.0 - art.head_low)) as f64).min(((array.clone()[(1) as usize].clone() + (((((art.pose.clone()[(5) as usize].clone() - art.pose.clone()[(1) as usize].clone())) * num)) as f64).max(((((0.0 - num)) * ((34.4 - (1.6 * num2))))) as f64))) as f64);
    array[(2) as usize] = (((array.clone()[(0) as usize].clone() + array.clone()[(4) as usize].clone())) / 2.0);
    array[(3) as usize] = (((array.clone()[(1) as usize].clone() + array.clone()[(5) as usize].clone())) / 2.0);
    {
        let mut i: i32 = 6;
        while (i < 10) {
            array[(i) as usize] *= 0.85;
            { let _o = i; i += 1; _o };
        }
    }
    array[(17) as usize] = ((art.pose.clone()[(17) as usize].clone() * art.leg_gap) / 5.2);
    return array.clone();
}

pub fn build(art: &mut Art) {
    art.bd_b = art.v_body();
    art.bd_ax = (art.bd_b.clone()[(4) as usize].clone() - art.bd_b.clone()[(0) as usize].clone());
    art.bd_ay = (art.bd_b.clone()[(5) as usize].clone() - art.bd_b.clone()[(1) as usize].clone());
    let mut num: f64 = ((1.0) as f64).max((((((art.bd_ax * art.bd_ax) + (art.bd_ay * art.bd_ay))) as f64).sqrt()) as f64);
    art.bd_ax /= num;
    art.bd_ay /= num;
    art.v_add_behind();
    buddy::add_legs(art);
    buddy::add_trunk(art);
    buddy::add_arms(art);
    art.v_add_extras();
    buddy::add_head(art);
}

pub fn add_behind(art: &mut Art) {
}

pub fn add_extras(art: &mut Art) {
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
}

pub fn lean(art: &mut Art, mut y: f64) -> f64 {
    return 0.0;
}

pub fn at(art: &mut Art, mut up: f64, mut front: f64, mut side: f64, mut flat: f64) -> Point {
    return { let _ha50 = ((art.bd_b.clone()[(0) as usize].clone() + (art.bd_ax * up)) - (art.bd_ay * front)); let _ha51 = ((art.bd_b.clone()[(1) as usize].clone() + (art.bd_ay * up)) + (art.bd_ax * front)); cat::see(art, _ha50, _ha51, side, flat) };
}

pub fn up(art: &mut Art, mut py: f64) -> f64 {
    return ((((art.foot_y - py)) * art.sy) - art.hip_h);
}

pub fn cover(art: &mut Art, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut top: f64, mut bottom: f64) -> Geometry {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut num: f64 = top;
        while (num <= bottom) {
            list.push(at.clone()((art.mid_x - 400.0), num));
            num += 20.0;
        }
    }
    {
        let mut num2: f64 = bottom;
        while (num2 >= top) {
            list.push(at.clone()((art.mid_x + 400.0), num2));
            num2 -= 20.0;
        }
    }
    return wolf::poly(true, &(list.clone()));
}

pub fn wide(art: &mut Art) -> f64 {
    return ((((art.head_sin * art.head_sin) + (((art.deep * art.deep) * art.head_cos) * art.head_cos))) as f64).sqrt();
}

pub fn fix(art: &mut Art, mut px: f64, mut py: f64, mut front: f64) -> Point {
    let mut num: f64 = (((px - art.mid_x)) * art.sx);
    let mut num2: f64 = (((py - art.mid_y)) * art.sy);
    return { let _ha52 = ((art.q.clone()[(4) as usize].clone() + ((((front * art.tilt_cos) - (num2 * art.tilt_sin))) * art.head_cos)) + (num * art.head_sin)); let _ha53 = (art.q.clone()[(5) as usize].clone() + (((((num2 * art.tilt_cos) + ((front * art.tilt_sin) * 0.8)) - (num * art.roll_sin))) * 0.94)); cat::p(_ha52, _ha53) };
}

pub fn turn(art: &mut Art, mut u: f64, mut back: bool) -> f64 {
    let mut num: f64 = (art.yaw + art.head_turn);
    return (((((-(1.0)) as f64).max((((1.0) as f64).min(((u / art.round)) as f64)) as f64)) as f64).asin() - ieee_remainder(((num + ((((if back { 1.0 } else { (-(1.0)) })) * std::f64::consts::PI) / 2.0))) as f64, ((std::f64::consts::PI * 2.0)) as f64));
}

pub fn wrap(art: &mut Art, mut px: f64, mut py: f64, mut back: bool) -> Point {
    let mut num: f64 = (((px - art.mid_x)) * art.sx);
    let mut num2: f64 = (((py - art.mid_y)) * art.sy);
    let mut a: f64 = (((-(std::f64::consts::PI) / 2.0)) as f64).max(((((std::f64::consts::PI / 2.0)) as f64).min((buddy::turn(art, num, back)) as f64)) as f64);
    let mut num3: f64 = ((art.q.clone()[(4) as usize].clone() + ((buddy::wide(art) * art.round) * ((a) as f64).sin())) - ((num2 * art.tilt_sin) * art.head_cos));
    if ((art.bump > 0.0) && !(back)) {
        let mut num4: f64 = (((num2 - (((art.bump_y - art.mid_y)) * art.sy))) / art.bump_r);
        let mut num5: f64 = (num / art.bump_r);
        num3 += ((art.bump * art.head_cos) * (((((-(0.3) * num4) * num4) - (num5 * num5))) as f64).exp());
    }
    return cat::p(num3, (art.q.clone()[(5) as usize].clone() + (((((num2 * art.tilt_cos) + (((((if back { (-(20)) } else { 20 }))) as f64) * art.tilt_sin)) - ((num * art.roll_sin) * ((((if (!(back)) { 1 } else { (-(1)) }))) as f64)))) * 0.94)));
}

pub fn f(art: &mut Art, mut px: f64, mut py: f64) -> Point {
    return buddy::wrap(art, px, py, false);
}

pub fn k(art: &mut Art, mut px: f64, mut py: f64) -> Point {
    return buddy::wrap(art, px, py, true);
}

pub fn shows(art: &mut Art, mut px: f64) -> bool {
    if ((({ let _ha54 = (((px - art.mid_x)) * art.sx); buddy::turn(art, _ha54, false) }) as f64).cos() > 0.12) {
        return ((({ let _ha55 = (((px - art.mid_x)) * art.sx); buddy::turn(art, _ha55, false) }) as f64).abs() < (std::f64::consts::PI / 2.0));
    }
    return false;
}

pub fn shows_back(art: &mut Art, mut px: f64) -> bool {
    return ((({ let _ha56 = (((px - art.mid_x)) * art.sx); buddy::turn(art, _ha56, true) }) as f64).abs() < 1.45);
}

pub fn radius(art: &mut Art, mut up: f64) -> f64 {
    if (up <= art.trunk.clone()[(0) as usize].clone()) {
        return art.trunk.clone()[(1) as usize].clone();
    }
    {
        let mut i: i32 = 2;
        while (i < (art.trunk.clone().len() as i32)) {
            if (up <= art.trunk.clone()[(i) as usize].clone()) {
                return (art.trunk.clone()[((i - 1)) as usize].clone() + ((((art.trunk.clone()[((i + 1)) as usize].clone() - art.trunk.clone()[((i - 1)) as usize].clone())) * ((up - art.trunk.clone()[((i - 2)) as usize].clone()))) / ((art.trunk.clone()[(i) as usize].clone() - art.trunk.clone()[((i - 2)) as usize].clone()))));
            }
            i += 2;
        }
    }
    return art.trunk.clone()[(((art.trunk.clone().len() as i32) - 1)) as usize].clone();
}

pub fn skirt(art: &mut Art, mut px: f64, mut py: f64, mut back: bool) -> Point {
    let mut up: f64 = ((((art.foot_y - py)) * art.sy) - art.hip_h);
    let mut num: f64 = ((3.0) as f64).max((buddy::radius(art, up)) as f64);
    let mut num2: f64 = ieee_remainder(((art.yaw + ((((if back { 1.0 } else { (-(1.0)) })) * std::f64::consts::PI) / 2.0))) as f64, ((std::f64::consts::PI * 2.0)) as f64);
    let mut num3: f64 = (((-(std::f64::consts::PI) / 2.0)) as f64).max(((((std::f64::consts::PI / 2.0)) as f64).min(((((((-(1.0)) as f64).max((((1.0) as f64).min((((((px - art.mid_x)) * art.sx) / num)) as f64)) as f64)) as f64).asin() - ieee_remainder(((num2 + ((if art.one_piece { art.head_turn } else { 0.0 })))) as f64, ((std::f64::consts::PI * 2.0)) as f64))) as f64)) as f64);
    let mut num4: f64 = ((0.0 - ((num3 + num2))) + ((if back { std::f64::consts::PI } else { 0.0 })));
    return { let _ha57 = ((art.deep * num) * ((num4) as f64).cos()); buddy::at(art, up, _ha57, (num * ((num4) as f64).sin()), 0.12) };
}

pub fn t(art: &mut Art, mut px: f64, mut py: f64) -> Point {
    return buddy::skirt(art, px, py, false);
}

pub fn tb(art: &mut Art, mut px: f64, mut py: f64) -> Point {
    return buddy::skirt(art, px, py, true);
}

pub fn shape(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut closed: bool, p: &[f64]) -> Geometry {
    let mut array: Vec<Point> = buddy::smooth(closed, &(p));
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let _ri58 = (i) as usize;
            array[_ri58] = at.clone()(array.clone()[(i) as usize].clone().x, array.clone()[(i) as usize].clone().y);
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(closed, &(array.clone()));
}

pub fn flip(art: &mut Art, mut p: Vec<f64>) -> Vec<f64> {
    let mut array: Vec<f64> = p.clone();
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            array[(i) as usize] = ((2.0 * art.mid_x) - array.clone()[(i) as usize].clone());
            i += 2;
        }
    }
    return array.clone();
}

pub fn oval(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut px: f64, mut py: f64, mut rx: f64, mut ry: f64, mut lean: f64) -> Geometry {
    let mut array: Vec<Point> = vec![Point::default(); (28) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 14.0);
            let mut num2: f64 = (rx * ((num) as f64).cos());
            let mut num3: f64 = (ry * ((num) as f64).sin());
            let _ri59 = (i) as usize;
            array[_ri59] = at.clone()(((px + (num2 * ((lean) as f64).cos())) - (num3 * ((lean) as f64).sin())), ((py + (num2 * ((lean) as f64).sin())) + (num3 * ((lean) as f64).cos())));
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(true, &(array.clone()));
}

pub fn star(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut px: f64, mut py: f64, mut r: f64, mut inner: f64, mut points: i32) -> Geometry {
    let mut array: Vec<Point> = vec![Point::default(); ((points * 2)) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / ((points) as f64));
            let mut num2: f64 = ((if (((i % 2) == 0)) { r } else { ((r * inner)) }));
            let _ri60 = (i) as usize;
            array[_ri60] = at.clone()((px + (num2 * ((num) as f64).sin())), (py - (num2 * ((num) as f64).cos())));
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(true, &(array.clone()));
}

pub fn heart(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut px: f64, mut py: f64, mut r: f64, mut lean: f64) -> Geometry {
    let mut array: Vec<Point> = vec![Point::default(); (28) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 14.0);
            let mut num2: f64 = (r * ((((num) as f64).sin()) as f64).powf((3.0) as f64));
            let mut num3: f64 = ((((0.0 - r)) * (((((13.0 * ((num) as f64).cos()) - (5.0 * (((2.0 * num)) as f64).cos())) - (2.0 * (((3.0 * num)) as f64).cos())) - (((4.0 * num)) as f64).cos()))) / 16.0);
            let _ri61 = (i) as usize;
            array[_ri61] = at.clone()(((px + (num2 * ((lean) as f64).cos())) - (num3 * ((lean) as f64).sin())), ((py + (num2 * ((lean) as f64).sin())) + (num3 * ((lean) as f64).cos())));
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(true, &(array.clone()));
}

pub fn ink_fn(art: &mut Art, mut brush: Brush, mut px: f64) -> Pen {
    return cat::line(brush.clone(), ((0.7) as f64).max(((px * art.sx)) as f64));
}

pub fn rope(mut p: Vec<Point>, mut width: f64) -> Geometry {
    return wolf::poly(false, &(p.clone())).widened((cat::line(Brush::black(), width)).thickness).outlined();
}

pub fn hull(mut p: Vec<Point>) -> Geometry {
    p.sort_by(|m, n| if m.x == n.x { m.y.partial_cmp(&n.y).unwrap_or(std::cmp::Ordering::Equal) } else { m.x.partial_cmp(&n.x).unwrap_or(std::cmp::Ordering::Equal) });
    let mut list: Vec<Point> = Vec::new();
    {
        let mut num: i32 = 0;
        while (num < 2) {
            let mut count: i32 = (list.clone().len() as i32);
            for item in p.clone().iter().cloned() {
                while (((list.clone().len() as i32) >= (count + 2)) && (Vector::cross((list.clone()[(((list.clone().len() as i32) - 1)) as usize].clone() - list.clone()[(((list.clone().len() as i32) - 2)) as usize].clone()), (item - list.clone()[(((list.clone().len() as i32) - 1)) as usize].clone())) <= 0.0)) {
                    list.remove((((list.clone().len() as i32) - 1)) as usize);
                }
                list.push(item);
            }
            list.remove((((list.clone().len() as i32) - 1)) as usize);
            p.reverse();
            { let _o = num; num += 1; _o };
        }
    }
    return wolf::poly(true, &(list.clone()));
}

pub fn ring(art: &mut Art, into: &mut Vec<Point>, mut up: f64, mut r: f64) {
    {
        let mut i: i32 = 0;
        while (i < 24) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 12.0);
            let mut point: Point = { let _ha62 = ((art.deep * r) * ((num) as f64).cos()); buddy::at(art, up, _ha62, (r * ((num) as f64).sin()), 0.25) };
            into.push(cat::p(point.x, ((point.y) as f64).min((0.0) as f64)));
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_trunk(art: &mut Art) {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i < (art.trunk.clone().len() as i32)) {
            { let _ha63 = art.trunk.clone()[(i) as usize].clone(); let _ha64 = art.trunk.clone()[((i + 1)) as usize].clone(); buddy::ring(art, &mut list, _ha63, _ha64) };
            i += 2;
        }
    }
    let mut array: Vec<Geometry> = vec![buddy::hull(list.clone())];
    if (art.one_piece && !(art.all_head)) {
        let mut list2: Vec<Point> = Vec::new();
        { let _ha65 = art.trunk.clone()[(((art.trunk.clone().len() as i32) - 2)) as usize].clone(); let _ha66 = art.trunk.clone()[(((art.trunk.clone().len() as i32) - 1)) as usize].clone(); buddy::ring(art, &mut list2, _ha65, _ha66) };
        let mut outline: Vec<Point> = art.bd_outline.clone();
        {
            let mut j: i32 = 0;
            while (j < (outline.clone().len() as i32)) {
                let mut o: Point = outline.clone()[(j) as usize].clone();
                if (o.y > art.mid_y) {
                    list2.push(buddy::on_outline(art, o));
                }
                { let _o = j; j += 1; _o };
            }
        }
        array = vec![array.clone()[(0) as usize].clone(), buddy::hull(list2.clone())];
    }
    art.body = array.clone();
    let mut shape: Geometry = wolf::group(&(array.clone()));
    { let _ha67 = Some(art.body_brush.clone()); let _ha68 = Some({ let mut shape = shape.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(shape.clone()));
    if (_art.sin > -(0.75)) {
        _art.v_front(dc);
    }
    if (_art.sin < 0.75) {
        _art.v_back_of_body(dc);
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, 0.0, _ha67, _ha68, &(array.clone())) };
    if art.one_piece {
        wolf::blend(art);
    }
}

pub fn band(art: &mut Art, mut brush: Brush, mut top: f64, mut bottom: f64, mut half: f64, mut more: Option<MoreFn>) {
    let mut list: Vec<Point> = Vec::new();
    let mut r: f64 = (half * art.sx);
    { let _ha69 = ((((art.foot_y - top)) * art.sy) - art.hip_h); buddy::ring(art, &mut list, _ha69, r) };
    { let _ha70 = ((((art.foot_y - bottom)) * art.sy) - art.hip_h); buddy::ring(art, &mut list, _ha70, r) };
    wolf::add(art, 10.0, Some(brush.clone()), more.clone(), &[buddy::hull(list.clone())]);
}

pub fn leg_fill(art: &mut Art, mut side: i32) -> Brush {
    return art.leg_brush.clone();
}

pub fn leg_shape(art: &mut Art, mut leg: Geometry, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) -> Geometry {
    return leg.clone();
}

pub fn toe_out(art: &mut Art, mut leg: Geometry, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64, mut r: f64, mut way: f64) -> Geometry {
    if (sole > 0.5) {
        return leg.clone();
    }
    let mut point: Point = at.clone()((((side) as f64) * way), (r * 0.35));
    let mut num: f64 = (at.clone()(0.0, 0.0).y + 1.6);
    return wolf::group(&[leg.clone(), Geometry::ellipse(cat::p(point.x, (num - (r * 0.82))), r, (r * 0.82))]).outlined();
}

pub fn add_legs(art: &mut Art) {
    let mut sole: f64 = ((0.0) as f64).max((((1.0) as f64).min(((((art.pose.clone()[(1) as usize].clone() + 24.0)) / 9.0)) as f64)) as f64);
    let mut ca: f64 = ((((sole * std::f64::consts::PI) / 2.0)) as f64).cos();
    let mut sa: f64 = ((((sole * std::f64::consts::PI) / 2.0)) as f64).sin();
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut side: i32 = ((if ((i != 0)) { 1 } else { (-(1)) }));
            let mut z: f64 = (((side) as f64) * art.bd_b.clone()[(17) as usize].clone());
            let mut x: f64 = (art.bd_b.clone()[((6 + (i * 2))) as usize].clone() + (1.5 * ((1.0 - sole))));
            let mut y: f64 = art.bd_b.clone()[((7 + (i * 2))) as usize].clone();
            let mut num: f64 = ((((if (!(((x < art.bd_b.clone()[(0) as usize].clone())))) { 1 } else { (-(1)) }))) as f64);
            let mut ct: f64 = (((0.3 * sole)) as f64).cos();
            let mut st: f64 = ((((0.3 * sole)) as f64).sin() * ((side) as f64));
            let mut flat: f64 = ((if ((num > 0.0)) { ((0.6 * ((1.0 - sole)))) } else { 0.6 }));
            let mut pad: Rc<dyn Fn(f64, f64) -> Point> = { let mut ca = ca.clone(); let mut sa = sa.clone(); let mut z = z.clone(); let mut x = x.clone(); let mut y = y.clone(); let mut ct = ct.clone(); let mut st = st.clone(); let mut flat = flat.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {
            let mut num6: f64 = ((v * ct) - (u * st));
            return { let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, (x + (num6 * ca)), ((y - (1.6 * ca)) - (((_snap.foot_r + num6)) * sa)), ((z + (u * ct)) + (v * st)), flat) };
            }) };
            let mut list: Vec<Point> = Vec::new();
            {
                let mut num2: i32 = 0;
                while (num2 < 32) {
                    let mut num3: f64 = ((((num2) as f64) * std::f64::consts::PI) / 16.0);
                    let mut num4: f64 = (1.0 - (0.16 * ca));
                    list.push(pad.clone()(((art.foot_r * num4) * ((num3) as f64).cos()), (((art.foot_r * 0.95) * num4) * ((num3) as f64).sin())));
                    let mut point: Point = pad.clone()((art.foot_r * ((num3) as f64).cos()), ((art.foot_r * 0.95) * ((num3) as f64).sin()));
                    list.push(cat::p(point.x, (point.y - (1.8 * ca))));
                    list.push(cat::p(point.x, (point.y - (4.0 * ca))));
                    list.push({ let _ha71 = (art.bd_b.clone()[(0) as usize].clone() + ((art.leg_r * 0.9) * ((num3) as f64).cos())); let _ha72 = ((-(3.0)) as f64).min((((art.bd_b.clone()[(1) as usize].clone() - 2.0) + (2.0 * sole))) as f64); let _ha73 = (z + (art.leg_r * ((num3) as f64).sin())); cat::see(art, _ha71, _ha72, _ha73, 0.3) });
                    { let _o = num2; num2 += 1; _o };
                }
            }
            let mut leg: Geometry = art.v_leg_shape(buddy::hull(list.clone()), pad.clone(), side, sole);
            let mut num5: f64 = wolf::near(art, x, z);
            { let _ha74 = (if ((sole < 0.5)) { (((num5 * 0.05) - 4.0)) } else { ((if ((art.sin > 0.0)) { (((num5 * 0.3) + 1.0)) } else { ((num5 - 1.0)) })) }); let _ha75 = Some(art.v_leg_fill(side)); let _ha76 = Some({ let mut sole = sole.clone(); let mut side = side.clone(); let mut pad = pad.clone(); let mut leg = leg.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.push_clip(&(leg.clone()));
            _art.v_foot(dc, pad.clone(), side, sole);
            dc.pop();
            }) as MoreFn }); wolf::add(art, _ha74, _ha75, _ha76, &[leg.clone()]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_arms(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = ((if ((i != 0)) { 1 } else { (-(1)) }));
            let mut num2: f64 = (art.bd_b.clone()[(0) as usize].clone() + (art.bd_ax * art.shoulder_up));
            let mut num3: f64 = (art.bd_b.clone()[(1) as usize].clone() + (art.bd_ay * art.shoulder_up));
            let mut num4: f64 = (((num) as f64) * art.shoulder_z);
            let mut num5: f64 = (art.pose.clone()[((10 + (i * 3))) as usize].clone() - num2);
            let mut num6: f64 = (art.pose.clone()[((11 + (i * 3))) as usize].clone() - num3);
            let mut num7: f64 = ((((num) as f64) * art.pose.clone()[((12 + (i * 3))) as usize].clone()) - num4);
            let mut num8: f64 = (art.arm_reach * ((1.0 + (0.5 * ((0.0) as f64).max((((1.0) as f64).min(((((art.pose.clone()[((10 + (i * 3))) as usize].clone() - 21.0)) / 6.0)) as f64)) as f64)))));
            let mut num9: f64 = ((1.0) as f64).min(((num8 / ((1E-06) as f64).max(((((((num5 * num5) + (num6 * num6)) + (num7 * num7))) as f64).sqrt()) as f64))) as f64);
            let mut x: f64 = (num2 + (num5 * num9));
            let mut num10: f64 = (((0.0 - art.hand_r)) as f64).min(((num3 + (num6 * num9))) as f64);
            let mut num11: f64 = (num4 + (num7 * num9));
            let mut point: Point = cat::see(art, num2, num3, num4, 0.4);
            let mut hand: Point = cat::see(art, x, num10, num11, 0.4);
            let mut point2: Point = wolf::mid(point, cat::see(art, x, num10, (num11 + (((num) as f64) * 3.0)), 0.4), 0.5);
            let mut num12: f64 = wolf::near(art, x, num11);
            let mut num13: f64 = ((if (((num12 > 14.0) && (num10 < (num3 + 2.0)))) { 16.0 } else { (((((num12 + wolf::near(art, num2, num4))) / 2.0) + 0.5)) }));
            if (art.pose.clone()[(0) as usize].clone() < -(9.0)) {
                num13 = ((if art.one_piece { 0.25 } else { 11.0 }));
            } else if ((art.arms_behind && (((art.sin) as f64).abs() > 0.6)) && (num12 < 9.0)) {
                num13 = -(0.5);
            } else if art.steady {
                num13 = ((if (((((num) as f64) * art.cos) > ((if ((art.sin > 0.0)) { (-(0.3)) } else { 0.3 })))) { ((1.0) as f64).max((((9.0) as f64).min((num13) as f64)) as f64) } else { ((-(1.0)) as f64).min((num13) as f64) }));
            }
            let mut list: Vec<Point> = Vec::new();
            {
                let mut j: i32 = 0;
                while (j < 32) {
                    let mut vector: Vector = Vector::new(((((((j) as f64) * std::f64::consts::PI) / 16.0)) as f64).cos(), ((((((j) as f64) * std::f64::consts::PI) / 16.0)) as f64).sin());
                    list.push((point + ((vector * art.arm_r) * 0.8)));
                    list.push((point2 + (vector * art.arm_r)));
                    list.push((hand + (vector * art.hand_r)));
                    { let _o = j; j += 1; _o };
                }
            }
            let mut way: Vector = (hand - point);
            if (way.length() > 0.01) {
                way = way.normalize();
            }
            { let _ha77 = Some(art.arm_brush.clone()); let _ha78 = Some({ let mut hand = hand.clone(); let mut way = way.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            _art.v_hand(dc, hand, way);
            }) as MoreFn }); let _ha79 = vec![art.v_sleeve(point, hand, way, list.clone())]; wolf::add(art, num13, _ha77, _ha78, &_ha79) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn sleeve(art: &mut Art, mut shoulder: Point, mut hand: Point, mut way: Vector, mut arm: Vec<Point>) -> Geometry {
    return buddy::hull(arm.clone());
}

pub fn on_outline(art: &mut Art, mut o: Point) -> Point {
    let mut num: f64 = (((o.y - art.mid_y)) * art.sy);
    let mut num2: f64 = (art.v_lean(o.y) * art.sx);
    let mut num3: f64 = ((o.x * art.sx) - num2);
    let mut num4: f64 = ((num2 * art.head_sin) + (num3 * buddy::wide(art)));
    return { let _ha80 = ((art.q.clone()[(4) as usize].clone() + num4) - ((num * art.tilt_sin) * art.head_cos)); let _ha81 = (art.q.clone()[(5) as usize].clone() + ((((num * art.tilt_cos) - ((num4 * art.head_sin) * art.roll_sin))) * 0.94)); cat::p(_ha80, _ha81) };
}

pub fn measure_sides(art: &mut Art) {
    art.sides = vec![vec![0.0; (181) as usize], vec![0.0; (181) as usize]];
    {
        let mut i: i32 = 0;
        while (i < 2) {
            {
                let mut j: i32 = 0;
                while (j <= 180) {
                    let mut num: f64 = ((std::f64::consts::PI * ((j) as f64)) / 180.0);
                    let mut vector: Vector = Vector::new((((if ((i == 0)) { 1.0 } else { (-(1.0)) })) * ((num) as f64).sin()), (0.0 - ((num) as f64).cos()));
                    {
                        let mut k: i32 = 0;
                        while (k < (art.bd_outline.clone().len() as i32)) {
                            let mut point: Point = { let _ha82 = (art.bd_outline.clone()[(k) as usize].clone().x * art.sx); let _ha83 = (((art.bd_outline.clone()[(k) as usize].clone().y - art.mid_y)) * art.sy); cat::p(_ha82, _ha83) };
                            let mut point2: Point = art.bd_outline.clone()[((((k + 1)) % (art.bd_outline.clone().len() as i32))) as usize].clone();
                            let mut vector2: Vector = ({ let _ha84 = (point2.x * art.sx); let _ha85 = (((point2.y - art.mid_y)) * art.sy); cat::p(_ha84, _ha85) } - point);
                            let mut num2: f64 = Vector::cross(vector, vector2);
                            if !(((((num2) as f64).abs() < 1E-09))) {
                                let mut val: f64 = (Vector::cross(Vector::new(point.x, point.y), vector2) / num2);
                                let mut num3: f64 = (Vector::cross(Vector::new(point.x, point.y), vector) / num2);
                                if ((num3 >= -(1E-06)) && (num3 <= 1.000001)) {
                                    art.sides[(i) as usize][(j) as usize] = ((art.sides.clone()[(i) as usize].clone()[(j) as usize].clone()) as f64).max((val) as f64);
                                }
                            }
                            { let _o = k; k += 1; _o };
                        }
                    }
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn sided(art: &mut Art) -> Geometry {
    if art.sides.is_empty() {
        buddy::measure_sides(art);
    }
    let mut array: Vec<Point> = vec![Point::default(); (360) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut flag: bool = (i <= 180);
            let mut num: i32 = ((if flag { i } else { ((360 - i)) }));
            let mut num2: f64 = ((if flag { 1.0 } else { (-(1.0)) }));
            let mut num3: f64 = ((0.0) as f64).max((((1.0) as f64).min(((0.5 + (0.8 * (((num2 * art.head_sin) - art.head_cos))))) as f64)) as f64);
            let mut num4: f64 = (art.sides.clone()[(1) as usize].clone()[(num) as usize].clone() + (((art.sides.clone()[(0) as usize].clone()[(num) as usize].clone() - art.sides.clone()[(1) as usize].clone()[(num) as usize].clone())) * num3));
            let mut num5: f64 = ((std::f64::consts::PI * ((num) as f64)) / 180.0);
            let mut num6: f64 = (((num2 * num4) * ((num5) as f64).sin()) * buddy::wide(art));
            let mut num7: f64 = (((0.0 - num4)) * ((num5) as f64).cos());
            let _ri86 = (i) as usize;
            array[_ri86] = { let _ha87 = ((art.q.clone()[(4) as usize].clone() + num6) - ((num7 * art.tilt_sin) * art.head_cos)); let _ha88 = (art.q.clone()[(5) as usize].clone() + ((((num7 * art.tilt_cos) - ((num6 * art.head_sin) * art.roll_sin))) * 0.94)); cat::p(_ha87, _ha88) };
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(true, &(array.clone()));
}

pub fn head_shapes(art: &mut Art) -> Vec<Geometry> {
    if art.two_sided {
        return vec![buddy::sided(art)];
    }
    let mut array: Vec<Point> = vec![Point::default(); ((art.bd_outline.clone().len() as i32)) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let _ri89 = (i) as usize;
            array[_ri89] = { let _ha90 = art.bd_outline.clone()[(i) as usize].clone(); buddy::on_outline(art, _ha90) };
            { let _o = i; i += 1; _o };
        }
    }
    let mut geometry: Geometry = wolf::poly(true, &(array.clone()));
    if ((art.bump <= 0.0) || (((art.head_cos) as f64).abs() < 0.15)) {
        return vec![geometry.clone()];
    }
    let mut num: f64 = (((art.bump_y - art.mid_y)) * art.sy);
    let mut num2: f64 = (((art.deep * art.round) + art.bump) - art.bump_r);
    return vec![geometry.clone(), Geometry::ellipse({ let _ha91 = (art.q.clone()[(4) as usize].clone() + ((((num2 * art.tilt_cos) - (num * art.tilt_sin))) * art.head_cos)); let _ha92 = (art.q.clone()[(5) as usize].clone() + ((((num * art.tilt_cos) + (20.0 * art.tilt_sin))) * 0.94)); cat::p(_ha91, _ha92) }, art.bump_r, (art.bump_r * 0.85))];
}

pub fn add_head(art: &mut Art) {
    let mut shapes: Vec<Geometry> = art.v_head_shapes();
    let mut clip: Geometry = wolf::group(&(shapes.clone()));
    { let _ha93 = (if art.one_piece { 0.3 } else { 12.0 }); let _ha94 = Some(art.bd_skin.clone()); let _ha95 = Some({ let mut shapes = shapes.clone(); let mut clip = clip.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(clip.clone()));
    if (_art.head_sin > -(0.95)) {
        _art.v_face(dc);
    }
    if (_art.head_sin < 0.95) {
        _art.v_back_of_head(dc);
    }
    dc.pop();
    if _art.one_piece {
        dc.push_clip(&(wolf::group(&(_art.body.clone()))));
        dc.push_clip(&(shapes.clone()[(0) as usize].clone().widened((cat::line(_art.bd_skin.clone(), 1.6)).thickness)));
        if (_art.sin > -(0.75)) {
            _art.v_front(dc);
        }
        if (_art.sin < 0.75) {
            _art.v_back_of_body(dc);
        }
        dc.pop();
        dc.pop();
    }
    }) as MoreFn }); wolf::add(art, _ha93, _ha94, _ha95, &(shapes.clone())) };
    if (art.one_piece || art.blend_head) {
        wolf::blend(art);
    }
}

pub fn side(art: &mut Art, mut cx: f64, mut hx: f64, mut hy: f64, mut front: f64, mut thin: f64, mut swing: f64) -> Rc<dyn Fn(f64, f64) -> Point> {
    let mut num: f64 = ((if ((cx < art.mid_x)) { 1.0 } else { (-(1.0)) }));
    let mut c: f64 = ((swing) as f64).cos();
    let mut s: f64 = (((swing) as f64).sin() * num);
    let mut wide: f64 = (((thin) as f64).max((((art.head_sin) as f64).abs()) as f64) * ((((if (!(((art.head_sin < 0.0)))) { 1 } else { (-(1)) }))) as f64));
    return { let mut cx = cx.clone(); let mut hx = hx.clone(); let mut hy = hy.clone(); let mut front = front.clone(); let mut c = c.clone(); let mut s = s.clone(); let mut wide = wide.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
    let mut num2: f64 = ((((x - hx)) * c) - (((y - hy)) * s));
    let mut num3: f64 = ((((x - hx)) * s) + (((y - hy)) * c));
    let mut num4: f64 = (hx + (((cx - hx)) * c));
    let mut point: Point = { let mut _sc = _snap.clone_proj(); buddy::fix(&mut _sc, num4, (hy + num3), front) };
    return cat::p((point.x + (((((hx + num2) - num4)) * _snap.sx) * wide)), ((point.y) as f64).min((0.5) as f64));
    }) };
}

pub fn trail(art: &mut Art, mut count: i32, mut size: f64, mut draw: TrailFn) {
    if (art.bd_go < 0.1) {
        return;
    }
    { let _ha96 = Some({ let mut count = count.clone(); let mut size = size.clone(); let mut draw = draw.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_opacity(_art.bd_go);
    {
        let mut i: i32 = 0;
        while (i < count) {
            let mut num: f64 = ((((_art.bd_clock * 1.3) + (((i) as f64) / ((count) as f64)))) % 1.0);
            let mut num2: f64 = (((((i) as f64) * 2.4)) as f64).sin();
            let mut arg: f64 = ((((0.0 - _art.cos)) * ((18.0 + (34.0 * num)))) + (num2 * ((8.0 + (24.0 * ((_art.sin) as f64).abs())))));
            let mut arg2: f64 = ((-(10.0) - (9.0 * ((((i % 5))) as f64))) - (8.0 * num));
            draw.clone()(_art, dc, arg, arg2, (size * (((std::f64::consts::PI * num)) as f64).sin()), i);
            { let _o = i; i += 1; _o };
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, -(30.0), None, _ha96, &[]) };
}

pub fn flower(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut px: f64, mut py: f64, mut r: f64) -> Geometry {
    let mut array: Vec<Geometry> = vec![Geometry::Empty; (5) as usize];
    {
        let mut i: i32 = 0;
        while (i < 5) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) * 0.4);
            array[(i) as usize] = buddy::oval(at.clone(), (px + ((0.58 * r) * ((num) as f64).sin())), (py - ((0.58 * r) * ((num) as f64).cos())), (0.46 * r), (0.46 * r), 0.0);
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::group(&(array.clone()));
}

pub fn rosy(mut r: u8, mut g: u8, mut b: u8) -> Brush {
    let mut radial_gradient_brush: Brush = Brush::radial(Color::from_argb((215) as u8, (r) as u8, (g) as u8, (b) as u8), Color::from_argb((0) as u8, (r) as u8, (g) as u8, (b) as u8), &[]);
    ();
    return radial_gradient_brush.clone();
}

pub fn shoe(art: &mut Art, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut sole: f64, mut high: f64) -> Geometry {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i < 24) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 12.0);
            let mut item: Point = at.clone()(((art.foot_r * 1.15) * ((num) as f64).cos()), ((art.foot_r * 1.15) * ((num) as f64).sin()));
            list.push(item);
            list.push(cat::p(item.x, (item.y - (high * ((1.0 - sole))))));
            { let _o = i; i += 1; _o };
        }
    }
    return buddy::hull(list.clone());
}

pub fn aside(art: &mut Art) -> f64 {
    return (((0.0) as f64).max((((1.5 * ((art.sin) as f64).abs()) - 0.5)) as f64) * ((1.0 - art.bd_go)));
}

pub fn side_depth(art: &mut Art, mut px: f64) -> f64 {
    if !((((((art.mid_x - px)) * art.head_cos) > ((((art.mid_x - px)) as f64).abs() * 0.3)))) {
        return 11.4;
    }
    return 12.6;
}

pub fn lid(art: &mut Art, dc: &mut DrawingContext, mut px: f64, mut py: f64, mut half: f64, mut brush: Brush, mut pen: f64) -> bool {
    if art.swirl {
        let mut array: Vec<Point> = vec![Point::default(); (26) as usize];
        {
            let mut i: i32 = 0;
            while (i < (array.clone().len() as i32)) {
                let mut num: f64 = ((half * ((i) as f64)) / 26.0);
                let _ri97 = (i) as usize;
                array[_ri97] = buddy::f(art, (px + ((((((i) as f64) * 0.55)) as f64).cos() * num)), (py + ((((((i) as f64) * 0.55)) as f64).sin() * num)));
                { let _o = i; i += 1; _o };
            }
        }
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, brush.clone(), (pen * 0.8)))), &(wolf::poly(false, &(array.clone()))));
        return true;
    }
    if art.closed {
        let mut num2: f64 = (half * ((if art.happy { (-(1.1)) } else { 0.8 })));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, brush.clone(), pen))), &(wolf::bent(false, &[buddy::f(art, (px - half), (py - (num2 * 0.25))), buddy::f(art, px, (py + num2)), buddy::f(art, (px + half), (py - (num2 * 0.25)))])));
        return true;
    }
    return false;
}

pub fn open_mouth(art: &mut Art, dc: &mut DrawingContext, mut px: f64, mut py: f64, mut half: f64) {
    if ((art.mouth > 0.05) && buddy::shows(art, px)) {
        dc.draw_geometry(Some(&(buddy::INSIDE.clone())), None, &({ let _ha98 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha99 = (py + ((half * 0.7) * art.mouth)); let _ha100 = ((half * 0.9) * art.mouth); buddy::oval(_ha98, px, _ha99, half, _ha100, 0.0) }));
    }
}

pub fn write(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut word: String, mut px: f64, mut py: f64, mut high: f64, mut pen: Pen) {
    let mut num: f64 = (high * 0.95);
    let mut num2: f64 = (px - ((num * (((word.clone().chars().count() as i32)) as f64)) / 2.0));
    for key in word.clone().chars() {
        let mut array: Vec<Vec<f64>> = buddy::LETTERS.clone()[&(key)].clone();
        for array2 in array.clone().iter().cloned() {
            let mut array3: Vec<Point> = vec![Point::default(); (((array2.clone().len() as i32) / 2)) as usize];
            {
                let mut k: i32 = 0;
                while (k < (array3.clone().len() as i32)) {
                    let _ri101 = (k) as usize;
                    array3[_ri101] = at.clone()((num2 + (array2.clone()[((k * 2)) as usize].clone() * high)), (py + (((array2.clone()[(((k * 2) + 1)) as usize].clone() - 0.5)) * high)));
                    { let _o = k; k += 1; _o };
                }
            }
            dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &(array3.clone()))));
        }
        num2 += num;
    }
}

