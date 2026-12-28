#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub const R: f64 = 31.0;
pub const DEEP: f64 = 0.86;
pub const BALL_SIZE: f64 = 8.2;
pub static DOME: LazyLock<Vec<f64>> = LazyLock::new(|| vec![24.0, 0.0, 23.3, 7.0, 21.0, 14.0, 18.2, 19.2, 14.7, 23.3, 11.1, 25.4, 7.4, 27.2, 3.8, 29.0, 0.2, 30.4, -(2.5), 31.0]);
pub static MASK: LazyLock<Vec<f64>> = LazyLock::new(|| vec![2.8, 3.0, 3.0, -(1.3), 3.6, -(5.1), 5.4, -(8.4), 8.1, -(10.8), 12.5, -(12.0), 17.0, -(11.0), 21.5, -(8.2), 26.0, -(3.6), 28.7, 0.2, 30.9, 3.5]);
pub static BROWN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#4B352A".to_string()));
pub static SHADE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#2F2019".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8F2D31".to_string()));
pub static BALL_RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A5333A".to_string()));
pub static PURPLE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A987C6".to_string()));
pub static LAVENDER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CDB0EE".to_string()));
pub static BEAK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FAD935".to_string()));
pub static BEAK_LINE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8A6B1E".to_string()));
pub static JERSEY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F0EFEF".to_string()));
pub static SHORTS: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EAE9EA".to_string()));
pub static FOLD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C9C7C9".to_string()));

pub fn init(art: &mut Art) {
    art.guinzly_hand = 1.0;
    art.shout = "GUINZLY!".to_string();
    art.head_room = 3.0;
    art.face_you = 0.5;
    art.glance = 0.0;
    art.shrink = 0.88;
    art.push_reach = (42.0 * art.shrink);
    art.paw_height = (26.0 * art.shrink);
    art.impact_at *= art.shrink;
    art.upright = art.upright.clone();
    { let _av = 26.0; art.upright[(13) as usize] = _av; art.upright[(10) as usize] = _av };
    { let _av = -(49.0); art.upright[(14) as usize] = _av; art.upright[(11) as usize] = _av };
    { let _av = 14.5; art.upright[(15) as usize] = _av; art.upright[(12) as usize] = _av };
    art.pose = art.upright.clone();
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    let mut flag: bool = ((moving && run) && ((((act == Act::None) || (act == Act::Meow)) || (act == Act::Loading))));
    art.guinzly_carry += (((((((if flag { 1 } else { 0 }))) as f64) - art.guinzly_carry)) * ((1.0 - (((((0.0 - dt)) * 9.0)) as f64).exp())));
    art.guinzly_hand += ((((((((if ((((art.yaw) as f64).cos() >= 0.0)) { 1 } else { (-(1)) }))) as f64) * ((((if ((((art.yaw) as f64).sin() >= 0.0)) { 1 } else { (-(1)) }))) as f64)) - art.guinzly_hand)) * ((1.0 - (((((0.0 - dt)) * 7.0)) as f64).exp())));
    art.guinzly_bounce = (((art.guinzly_bounce + (dt * 2.7))) % 1.0);
    if (flag || (act == Act::Loading)) {
        art.guinzly_ball_turn += (dt * 7.0);
    } else {
        art.guinzly_ball_turn = (ieee_remainder((art.guinzly_ball_turn) as f64, ((std::f64::consts::PI * 2.0)) as f64) * (((((0.0 - dt)) * 6.0)) as f64).exp());
    }
    if (!(moving) && ((((((yaw_target) as f64).sin() > 0.9) || (act == Act::Loading)) || (((act == Act::None) && (rest == 1)))))) {
        yaw_target = (std::f64::consts::PI / 2.0);
    }
    wolf::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
}

pub fn height(art: &mut Art) -> f64 {
    return ((4.0 * art.guinzly_bounce) * ((1.0 - art.guinzly_bounce)));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    if (moving && (act != Act::Play)) {
        {
            let mut i: i32 = 10;
            while (i < 16) {
                p[(i) as usize] += 8.0;
                p[((i + 1)) as usize] = -(43.0);
                p[((i + 2)) as usize] = 27.0;
                i += 3;
            }
        }
        if run {
            let mut num: i32 = ((if ((art.guinzly_hand > 0.0)) { 13 } else { 10 }));
            p[(num) as usize] = 26.0;
            p[((num + 1)) as usize] = (-(32.0) - (11.0 * guinzly::height(art)));
            p[((num + 2)) as usize] = 25.0;
        }
    } else if ((act == Act::LeftPaw) || (act == Act::RightPaw)) {
        let mut num2: i32 = ((if ((act == Act::LeftPaw)) { 13 } else { 10 }));
        p[((num2 + 1)) as usize] += ((p.clone()[(5) as usize].clone() - art.upright.clone()[(5) as usize].clone()) + ((1.5 * ((p.clone()[(2) as usize].clone() - art.upright.clone()[(2) as usize].clone()))) * ((if ((p.clone()[(2) as usize].clone() > 0.0)) { 1.0 } else { 0.0 }))));
    } else if ((p.clone()[(0) as usize].clone() == 0.0) && (p.clone()[(1) as usize].clone() == -(12.0))) {
        p[(1) as usize] = -(10.0);
        p[(5) as usize] += 2.3;
        { let _av = 27.0; p[(13) as usize] = _av; p[(10) as usize] = _av };
        { let _av = -(29.0); p[(14) as usize] = _av; p[(11) as usize] = _av };
        { let _av = 14.5; p[(15) as usize] = _av; p[(12) as usize] = _av };
        p[(17) as usize] = 7.0;
        if (act == Act::Loading) {
            p[(18) as usize] = 4.0;
        }
    }
}

pub fn body(art: &mut Art) -> Vec<f64> {
    let mut array: Vec<f64> = art.pose.clone();
    array[(1) as usize] = ((-(10.0)) as f64).min((art.pose.clone()[(1) as usize].clone()) as f64);
    array[(2) as usize] = (art.pose.clone()[(0) as usize].clone() + (((art.pose.clone()[(2) as usize].clone() - art.pose.clone()[(0) as usize].clone())) * 0.7));
    array[(3) as usize] = (array.clone()[(1) as usize].clone() + (((art.pose.clone()[(3) as usize].clone() - art.pose.clone()[(1) as usize].clone())) * 0.9));
    array[(4) as usize] = (array.clone()[(2) as usize].clone() + ((art.pose.clone()[(4) as usize].clone() - art.pose.clone()[(2) as usize].clone())));
    array[(5) as usize] = ((-(28.0)) as f64).min(((array.clone()[(3) as usize].clone() + (((art.pose.clone()[(5) as usize].clone() - art.pose.clone()[(3) as usize].clone())) * 1.505))) as f64);
    array[(17) as usize] = (art.pose.clone()[(17) as usize].clone() * 2.3);
    return array.clone();
}

pub fn build(art: &mut Art) {
    art.guinzly_b = art.v_body();
    art.guinzly_ax = (art.guinzly_b.clone()[(4) as usize].clone() - art.guinzly_b.clone()[(0) as usize].clone());
    art.guinzly_ay = (art.guinzly_b.clone()[(5) as usize].clone() - art.guinzly_b.clone()[(1) as usize].clone());
    art.guinzly_length = ((1.0) as f64).max((((((art.guinzly_ax * art.guinzly_ax) + (art.guinzly_ay * art.guinzly_ay))) as f64).sqrt()) as f64);
    art.guinzly_ax /= art.guinzly_length;
    art.guinzly_ay /= art.guinzly_length;
    art.guinzly_upright = ((0.0) as f64).max(((0.0 - art.guinzly_ay)) as f64);
    guinzly::add_tail(art);
    guinzly::add_legs(art);
    guinzly::add_shorts(art);
    guinzly::add_trunk(art);
    guinzly::add_arms(art);
    guinzly::add_beak(art);
    guinzly::add_ball(art);
}

pub fn at(art: &mut Art, mut up: f64, mut front: f64, mut side: f64, mut flat: f64) -> Point {
    return { let _ha241 = ((art.guinzly_b.clone()[(0) as usize].clone() + (art.guinzly_ax * up)) - (art.guinzly_ay * front)); let _ha242 = ((art.guinzly_b.clone()[(1) as usize].clone() + (art.guinzly_ay * up)) + (art.guinzly_ax * front)); cat::see(art, _ha241, _ha242, side, flat) };
}

pub fn floor(mut p: Point, mut y: f64) -> Point {
    return cat::p(p.x, ((p.y) as f64).min((y) as f64));
}

pub fn n(art: &mut Art, mut x: f64, mut y: f64, mut z: f64) -> Point {
    let mut num: f64 = ((x * art.tilt_cos) - (y * art.tilt_sin));
    return { let _ha243 = ((art.q.clone()[(4) as usize].clone() + (num * art.head_cos)) - (z * art.head_sin)); let _ha244 = (art.q.clone()[(5) as usize].clone() + (((((y * art.tilt_cos) + ((x * art.tilt_sin) * 0.8)) + (z * art.roll_sin))) * 0.94)); cat::p(_ha243, _ha244) };
}

pub fn turn(art: &mut Art, mut z: f64, mut back: bool) -> f64 {
    let mut num: f64 = ((((-(1.0)) as f64).max((((1.0) as f64).min(((z / 31.0)) as f64)) as f64)) as f64).asin();
    let mut num2: f64 = (art.yaw + art.head_turn);
    if !(back) {
        return ((0.0 - num) - ieee_remainder(((num2 - (std::f64::consts::PI / 2.0))) as f64, ((std::f64::consts::PI * 2.0)) as f64));
    }
    return (num - ieee_remainder(((num2 + (std::f64::consts::PI / 2.0))) as f64, ((std::f64::consts::PI * 2.0)) as f64));
}

pub fn wide(art: &mut Art, mut r: f64) -> f64 {
    return (r * ((((art.head_sin * art.head_sin) + ((0.7395999999999999 * art.head_cos) * art.head_cos))) as f64).sqrt());
}

pub fn shows(art: &mut Art, mut z: f64, mut back: bool) -> bool {
    return (((guinzly::turn(art, z, back)) as f64).cos() > 0.15);
}

pub fn on(art: &mut Art, mut z: f64, mut y: f64, mut back: bool) -> Point {
    let mut a: f64 = (((-(std::f64::consts::PI) / 2.0)) as f64).max(((((std::f64::consts::PI / 2.0)) as f64).min((guinzly::turn(art, z, back)) as f64)) as f64);
    return { let _ha245 = (art.q.clone()[(4) as usize].clone() + (guinzly::wide(art, 31.0) * ((a) as f64).sin())); let _ha246 = (art.q.clone()[(5) as usize].clone() + (((((y * art.tilt_cos) + (((((if back { (-(24)) } else { 24 }))) as f64) * art.tilt_sin)) + (z * art.roll_sin))) * 0.94)); cat::p(_ha245, _ha246) };
}

pub fn front(art: &mut Art, mut z: f64, mut y: f64) -> Point {
    return guinzly::on(art, z, y, false);
}

pub fn back(art: &mut Art, mut z: f64, mut y: f64) -> Point {
    return guinzly::on(art, z, y, true);
}

pub fn oval(art: &mut Art, mut z: f64, mut y: f64, mut rz: f64, mut ry: f64, mut lean: f64) -> Geometry {
    let mut array: Vec<Point> = vec![Point::default(); (32) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 16.0);
            let mut num2: f64 = (rz * ((num) as f64).cos());
            let mut num3: f64 = (ry * ((num) as f64).sin());
            let _ri247 = (i) as usize;
            array[_ri247] = guinzly::front(art, ((z + (num2 * ((lean) as f64).cos())) - (num3 * ((lean) as f64).sin())), ((y + (num2 * ((lean) as f64).sin())) + (num3 * ((lean) as f64).cos())));
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(true, &(array.clone()));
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
        while (i < 40) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 20.0);
            into.push(guinzly::floor(guinzly::at(art, up, ((0.86 * r) * ((num) as f64).cos()), (r * ((num) as f64).sin()), 0.25), 0.0));
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_tail(art: &mut Art) {
    let mut center: Point = guinzly::floor(guinzly::at(art, 7.0, -(30.0), 0.0, 0.3), -(5.0));
    { let _ha248 = (wolf::near(art, -(30.0), 0.0) - 0.3); wolf::add(art, _ha248, Some(guinzly::BROWN.clone()), None, &[Geometry::ellipse(center, 6.4, 6.4)]) };
}

pub fn add_legs(art: &mut Art) {
    let mut sole: f64 = ((0.0) as f64).max((((1.0) as f64).min(((((art.pose.clone()[(1) as usize].clone() + 24.0)) / 9.0)) as f64)) as f64);
    let mut ca: f64 = ((((sole * std::f64::consts::PI) / 2.0)) as f64).cos();
    let mut sa: f64 = ((((sole * std::f64::consts::PI) / 2.0)) as f64).sin();
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = ((if ((i != 0)) { 1 } else { (-(1)) }));
            let mut z: f64 = (((num) as f64) * art.guinzly_b.clone()[(17) as usize].clone());
            let mut x: f64 = (art.guinzly_b.clone()[((6 + (i * 2))) as usize].clone() + (2.0 * ((1.0 - sole))));
            let mut y: f64 = art.guinzly_b.clone()[((7 + (i * 2))) as usize].clone();
            let mut way: f64 = ((((if (!(((x < art.guinzly_b.clone()[(0) as usize].clone())))) { 1 } else { (-(1)) }))) as f64);
            let mut ct: f64 = (((0.39 * sole)) as f64).cos();
            let mut st: f64 = ((((0.39 * sole)) as f64).sin() * ((num) as f64));
            let mut flat: f64 = ((if ((way > 0.0)) { ((0.6 * ((1.0 - sole)))) } else { 0.6 }));
            let mut pad: Rc<dyn Fn(f64, f64) -> Point> = { let mut ca = ca.clone(); let mut sa = sa.clone(); let mut z = z.clone(); let mut x = x.clone(); let mut y = y.clone(); let mut ct = ct.clone(); let mut st = st.clone(); let mut flat = flat.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {
            let mut num5: f64 = ((v * ct) - (u * st));
            return { let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, (x + (num5 * ca)), ((y - (2.8 * ca)) - (((10.4 + num5)) * sa)), ((z + (u * ct)) + (v * st)), flat) };
            }) };
            let mut list: Vec<Point> = Vec::new();
            {
                let mut num2: i32 = 0;
                while (num2 < 32) {
                    let mut num3: f64 = ((((num2) as f64) * std::f64::consts::PI) / 16.0);
                    list.push(pad.clone()((((10.9 - (1.8 * sole))) * ((num3) as f64).cos()), (10.0 * ((num3) as f64).sin())));
                    list.push({ let _ha249 = (art.guinzly_b.clone()[(0) as usize].clone() + (10.5 * ((num3) as f64).cos())); let _ha250 = ((art.guinzly_b.clone()[(1) as usize].clone() + 7.0) - (5.0 * sole)); cat::see(art, _ha249, _ha250, ((z * ((1.1 - (0.1 * sole)))) + (((12.6 - (6.0 * sole))) * ((num3) as f64).sin())), 0.4) });
                    { let _o = num2; num2 += 1; _o };
                }
            }
            let mut geometry: Geometry = guinzly::hull(list.clone());
            let mut num4: f64 = wolf::near(art, x, z);
            { let _ha251 = Some({ let mut sole = sole.clone(); let mut way = way.clone(); let mut pad = pad.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            let mut num5: f64 = ((way * _art.sin) * sole);
            if (num5 > 0.15) {
                dc.push_opacity(((1.0) as f64).min(((((num5 - 0.15)) * 4.0)) as f64));
                dc.draw_geometry(Some(&(guinzly::PURPLE.clone())), None, &(guinzly::pad(pad.clone(), 0.0, -(1.0), 5.0, 4.2)));
                dc.draw_geometry(Some(&(guinzly::PURPLE.clone())), None, &(guinzly::pad(pad.clone(), -(4.2), 5.4, 1.6, 1.6)));
                dc.draw_geometry(Some(&(guinzly::PURPLE.clone())), None, &(guinzly::pad(pad.clone(), 0.0, 6.9, 1.6, 1.6)));
                dc.draw_geometry(Some(&(guinzly::PURPLE.clone())), None, &(guinzly::pad(pad.clone(), 4.2, 5.4, 1.6, 1.6)));
                dc.pop();
            }
            if ((_art.sin > 0.25) && (sole < 0.3)) {
                {
                    let mut j: i32 = -(1);
                    while (j <= 1) {
                        let mut point: Point = pad.clone()((((j) as f64) * 5.2), (9.2 - (((((j) as i32).abs()) as f64) * 1.2)));
                        dc.draw_geometry(None, Some(&(cat::line(guinzly::SHADE.clone(), 0.9))), &(wolf::bent(false, &[cat::p(point.x, (point.y - 0.6)), cat::p((point.x - 0.9), (point.y - 3.0)), cat::p((point.x + 0.5), (point.y - 5.0))])));
                        { let _o = j; j += 1; _o };
                    }
                }
            }
            }) as MoreFn }); wolf::add(art, (if ((sole < 0.5)) { (((num4 * 0.05) - 4.0)) } else { ((num4 - 1.0)) }), Some(guinzly::BROWN.clone()), _ha251, &[geometry.clone()]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn pad(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut u: f64, mut v: f64, mut ru: f64, mut rv: f64) -> Geometry {
    let mut array: Vec<Point> = vec![Point::default(); (24) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 12.0);
            let _ri252 = (i) as usize;
            array[_ri252] = at.clone()((u + (ru * ((num) as f64).cos())), (v + (rv * ((num) as f64).sin())));
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(true, &(array.clone()));
}

pub fn waist(art: &mut Art) -> f64 {
    return (23.0 + (9.5 * art.guinzly_upright));
}

pub fn add_shorts(art: &mut Art) {
    let mut list: Vec<Point> = Vec::new();
    { let _ha253 = (guinzly::waist(art) - 0.8); guinzly::ring(art, &mut list, 2.0, _ha253) };
    let mut sat: f64 = (((0.0) as f64).max((((1.0) as f64).min(((((art.pose.clone()[(1) as usize].clone() + 24.0)) / 9.0)) as f64)) as f64) * art.guinzly_upright);
    { let _ha254 = ((guinzly::waist(art) - 1.2) - (0.6 * sat)); guinzly::ring(art, &mut list, (-(8.6) + (3.6 * sat)), _ha254) };
    { let _ha255 = ((guinzly::waist(art) - 1.2) - (4.5 * sat)); guinzly::ring(art, &mut list, -(8.6), _ha255) };
    { let _ha256 = Some({ let mut sat = sat.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    if ((((_art.sin) as f64).abs() > 0.3) && (sat < 0.5)) {
        let mut front: f64 = ((((((_art.sin) as f64).signum() as i32) as f64) * guinzly::waist(_art)) * 0.86);
        dc.draw_line(&(cat::line(guinzly::FOLD.clone(), 1.0)), guinzly::floor(guinzly::at(_art, -(4.5), front, 0.0, 0.25), 0.0), guinzly::floor(guinzly::at(_art, -(8.6), front, 0.0, 0.25), 0.0));
    }
    }) as MoreFn }); wolf::add(art, -(2.5), Some(guinzly::SHORTS.clone()), _ha256, &[guinzly::hull(list.clone())]) };
}

pub fn neck(art: &mut Art, mut a: f64) -> f64 {
    let mut num: f64 = (((a - art.head_turn)) as f64).cos();
    return ((art.guinzly_length - 2.0) - ((((if ((num > 0.0)) { 16.0 } else { 10.0 })) * num) * num));
}

pub fn add_trunk(art: &mut Art) {
    let mut waist: f64 = guinzly::waist(art);
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i <= 24) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 24.0);
            list.push({ let _ha257 = (art.q.clone()[(4) as usize].clone() + (guinzly::wide(art, 29.5) * ((num) as f64).cos())); let _ha258 = (art.q.clone()[(5) as usize].clone() + (26.0 * ((num) as f64).sin())); cat::p(_ha257, _ha258) });
            { let _o = i; i += 1; _o };
        }
    }
    {
        let mut j: i32 = 0;
        while (j < (guinzly::DOME.clone().len() as i32)) {
            let mut num2: f64 = (art.q.clone()[(4) as usize].clone() - ((art.guinzly_ax * art.cos) * 6.0));
            list.push({ let _ha259 = (num2 - guinzly::wide(art, guinzly::DOME.clone()[((j + 1)) as usize].clone())); let _ha260 = (art.q.clone()[(5) as usize].clone() - guinzly::DOME.clone()[(j) as usize].clone()); cat::p(_ha259, _ha260) });
            list.push({ let _ha261 = (num2 + guinzly::wide(art, guinzly::DOME.clone()[((j + 1)) as usize].clone())); let _ha262 = (art.q.clone()[(5) as usize].clone() - guinzly::DOME.clone()[(j) as usize].clone()); cat::p(_ha261, _ha262) });
            j += 2;
        }
    }
    guinzly::ring(art, &mut list, 0.0, waist);
    let mut list2: Vec<Geometry> = Vec::new();
    list2.push(guinzly::hull(list.clone()));
    let mut list3: Vec<Geometry> = list2.clone();
    let mut tips: Vec<Point> = vec![Point::default(); (2) as usize];
    {
        let mut k: i32 = 0;
        while (k < 2) {
            let mut num3: i32 = ((if ((k != 0)) { 1 } else { (-(1)) }));
            let mut num4: f64 = (5.0 * ((-(0.3)) as f64).max((((1.0) as f64).min((art.ear.clone()[(k) as usize].clone()) as f64)) as f64));
            let _ri263 = (k) as usize;
            tips[_ri263] = guinzly::n(art, (-(1.0) - num4), (-(23.2) + (num4 * 0.6)), (((num3) as f64) * 16.9));
            let mut point: Point = guinzly::n(art, (-(1.0) - (num4 * 0.4)), -(17.2), (((num3) as f64) * 16.8));
            let mut num5: f64 = (7.5 + (1.2 * ((art.head_sin) as f64).abs()));
            let mut list4: Vec<Point> = Vec::new();
            {
                let mut l: i32 = 0;
                while (l < 48) {
                    let mut num6: f64 = ((((l) as f64) * std::f64::consts::PI) / 24.0);
                    let mut num7: f64 = ((if (((((num6) as f64).cos() * ((tips.clone()[(k) as usize].clone().x - art.q.clone()[(4) as usize].clone()))) < 0.0)) { ((num5 + (0.9 * ((art.head_sin) as f64).abs()))) } else { num5 }));
                    list4.push(cat::p((tips.clone()[(k) as usize].clone().x + (num7 * ((num6) as f64).cos())), (tips.clone()[(k) as usize].clone().y + (8.5 * ((num6) as f64).sin()))));
                    list4.push(cat::p((point.x + (((num5 - 1.0)) * ((num6) as f64).cos())), (point.y + (5.0 * ((num6) as f64).sin()))));
                    { let _o = l; l += 1; _o };
                }
            }
            list3.push(guinzly::hull(list4.clone()));
            { let _o = k; k += 1; _o };
        }
    }
    let mut outline: Geometry = wolf::group(&(list3.clone()));
    { let _ha264 = Some({ let mut waist = waist.clone(); let mut tips = tips.clone(); let mut outline = outline.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    if (_art.head_sin > 0.1) {
        {
            let mut m: i32 = 0;
            while (m < 2) {
                let mut w: f64 = (((1.0) as f64).min(((_art.head_sin * 1.3)) as f64) * ((((if ((m != 0)) { 1 } else { (-(1)) }))) as f64));
                let mut c: Point = tips.clone()[(m) as usize].clone();
                let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut w = w.clone(); let mut c = c.clone(); Rc::new(move |u: f64, v: f64| {cat::p((c.x + (u * w)), ((c.y - 0.9) + v))}) };
                dc.draw_geometry(Some(&(guinzly::PURPLE.clone())), None, &(wolf::bent(true, &[func.clone()(3.4, -(1.0)), func.clone()(4.9, -(2.1)), func.clone()(3.6, -(3.6)), func.clone()(1.9, -(4.7)), func.clone()(-(0.5), -(3.9)), func.clone()(-(3.3), -(2.8)), func.clone()(-(4.1), 0.8), func.clone()(-(4.5), 3.0), func.clone()(-(2.8), 3.2), func.clone()(-(2.1), 3.1), func.clone()(-(1.2), 2.3), func.clone()(1.0, 0.6), func.clone()(3.4, -(1.0))])));
                { let _o = m; m += 1; _o };
            }
        }
    }
    dc.push_clip(&(outline.clone()));
    guinzly::face_fn(_art, dc);
    guinzly::back_of_head(_art, dc);
    guinzly::kit(_art, dc, waist);
    dc.pop();
    }) as MoreFn }); wolf::add(art, 0.0, Some(guinzly::BROWN.clone()), _ha264, &(list3.clone())) };
}

pub fn smooth(mut i: i32, mut last: i32, mut part: i32, mut t: f64) -> f64 {
    let mut num: f64 = guinzly::MASK.clone()[(((((0) as i32).max(((i - 1)) as i32) * 2) + part)) as usize].clone();
    let mut num2: f64 = guinzly::MASK.clone()[(((i * 2) + part)) as usize].clone();
    let mut num3: f64 = guinzly::MASK.clone()[(((((i + 1)) * 2) + part)) as usize].clone();
    let mut num4: f64 = guinzly::MASK.clone()[(((((last) as i32).min(((i + 2)) as i32) * 2) + part)) as usize].clone();
    return (0.5 * (((((2.0 * num2) + (((num3 - num)) * t)) + (((((((2.0 * num) - (5.0 * num2)) + (4.0 * num3)) - num4)) * t) * t)) + ((((((((3.0 * num2) - num) - (3.0 * num3)) + num4)) * t) * t) * t))));
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut list2: Vec<Point> = Vec::new();
            let mut num: i32 = (((guinzly::MASK.clone().len() as i32) / 2) - 1);
            {
                let mut j: i32 = 0;
                while (j < num) {
                    {
                        let mut k: i32 = 0;
                        while (k < 6) {
                            list2.push(guinzly::front(art, (((i) as f64) * guinzly::smooth(j, num, 0, (((k) as f64) / 6.0))), guinzly::smooth(j, num, 1, (((k) as f64) / 6.0))));
                            { let _o = k; k += 1; _o };
                        }
                    }
                    { let _o = j; j += 1; _o };
                }
            }
            list2.push(guinzly::front(art, (((i) as f64) * 30.9), 3.5));
            list2.push(guinzly::front(art, (((i) as f64) * 30.9), 34.0));
            list2.push(guinzly::front(art, (((i) as f64) * 15.0), 34.0));
            if (i < 0) {
                list2.reverse();
            }
            list.extend(list2.clone());
            i += 2;
        }
    }
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &(list.clone()))));
    {
        let mut l: i32 = -(1);
        while (l <= 1) {
            if guinzly::shows(art, (((l) as f64) * 19.0), false) {
                dc.draw_geometry(Some(&(guinzly::PURPLE.clone())), None, &(guinzly::oval(art, (((l) as f64) * 19.0), 6.4, 4.4, 4.4, 0.0)));
            }
            if guinzly::shows(art, (((l) as f64) * 12.2), false) {
                guinzly::eye_fn(art, dc, l);
            }
            l += 2;
        }
    }
}

pub fn eye_fn(art: &mut Art, dc: &mut DrawingContext, mut side: i32) {
    let mut num: f64 = (((side) as f64) * 12.2);
    if art.swirl {
        let mut array: Vec<Point> = vec![Point::default(); (26) as usize];
        {
            let mut i: i32 = 0;
            while (i < (array.clone().len() as i32)) {
                let _ri265 = (i) as usize;
                array[_ri265] = guinzly::front(art, (num + (((((((i) as f64) * 0.55)) as f64).cos() * ((i) as f64)) * 0.18)), (-(0.4) + (((((((i) as f64) * 0.55)) as f64).sin() * ((i) as f64)) * 0.18)));
                { let _o = i; i += 1; _o };
            }
        }
        dc.draw_geometry(None, Some(&(cat::line(guinzly::RED.clone(), 1.2))), &(wolf::poly(false, &(array.clone()))));
    } else if art.closed {
        let mut y: f64 = ((if art.happy { (-(4.6)) } else { 3.8 }));
        dc.draw_geometry(None, Some(&(cat::line(guinzly::RED.clone(), 1.6))), &(wolf::bent(false, &[guinzly::front(art, (num - 3.6), 0.0), guinzly::front(art, num, y), guinzly::front(art, (num + 3.6), 0.0)])));
    } else {
        dc.draw_geometry(Some(&(guinzly::RED.clone())), None, &({ let _ha266 = (num - (art.look_x * 0.7)); let _ha267 = (-(0.6) + (art.look_y * 0.6)); guinzly::oval(art, _ha266, _ha267, 3.3, 2.8, (((side) as f64) * -(0.55))) }));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if !(((art.head_sin > 0.9))) {
        let mut pen: Pen = cat::line(guinzly::LAVENDER.clone(), 1.1);
        if guinzly::shows(art, -(10.8), true) {
            dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::bent(false, &[guinzly::back(art, -(8.9), -(17.4)), guinzly::back(art, -(10.8), -(19.2)), guinzly::back(art, -(12.5), -(16.0)), guinzly::back(art, -(13.2), -(12.4)), guinzly::back(art, -(10.6), -(12.7)), guinzly::back(art, -(8.6), -(12.9)), guinzly::back(art, -(8.8), -(15.2))])));
            dc.draw_line(&(pen.clone()), guinzly::back(art, -(8.6), -(15.3)), guinzly::back(art, -(10.6), -(15.2)));
        }
        if guinzly::shows(art, -(6.2), true) {
            dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::bent(false, &[guinzly::back(art, -(7.6), -(16.8)), guinzly::back(art, -(7.9), -(12.4)), guinzly::back(art, -(6.2), -(12.8)), guinzly::back(art, -(4.7), -(13.0)), guinzly::back(art, -(4.9), -(16.8))])));
        }
        if guinzly::shows(art, 0.0, true) {
            dc.draw_line(&(pen.clone()), guinzly::back(art, -(3.1), -(16.7)), guinzly::back(art, -(3.1), -(12.8)));
            dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[guinzly::back(art, -(1.4), -(12.8)), guinzly::back(art, -(1.2), -(16.6)), guinzly::back(art, 0.9, -(12.9)), guinzly::back(art, 1.2, -(16.8))])));
            dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[guinzly::back(art, 2.6, -(16.4)), guinzly::back(art, 4.7, -(16.7)), guinzly::back(art, 2.7, -(12.9)), guinzly::back(art, 4.9, -(13.1))])));
            let mut pen2: Pen = cat::line(guinzly::RED.clone(), 1.1);
            dc.draw_line(&(pen2.clone()), guinzly::back(art, 0.0, -(9.5)), guinzly::back(art, 0.0, 14.0));
            dc.draw_line(&(pen2.clone()), guinzly::back(art, -(2.8), -(4.6)), guinzly::back(art, 2.8, -(5.0)));
            dc.draw_line(&(pen2.clone()), guinzly::back(art, -(3.4), 0.2), guinzly::back(art, 3.6, -(0.4)));
            dc.draw_line(&(pen2.clone()), guinzly::back(art, -(2.8), 5.0), guinzly::back(art, 2.8, 5.2));
        }
        if guinzly::shows(art, 9.5, true) {
            dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[guinzly::back(art, 6.6, -(19.4)), guinzly::back(art, 6.3, -(13.1)), guinzly::back(art, 8.8, -(13.6))])));
            dc.draw_line(&(pen.clone()), guinzly::back(art, 9.0, -(18.2)), guinzly::back(art, 10.5, -(15.4)));
            dc.draw_line(&(pen.clone()), guinzly::back(art, 12.8, -(18.8)), guinzly::back(art, 8.9, -(11.2)));
        }
    }
}

pub fn cloth_fn(art: &mut Art, mut a: f64, mut up: f64) -> Point {
    let mut num: f64 = (31.5 + (((guinzly::waist(art) - 31.5)) * ((0.0) as f64).max(((1.0 - (up / art.guinzly_length))) as f64)));
    return guinzly::at(art, up, ((0.86 * num) * ((a) as f64).cos()), (num * ((a) as f64).sin()), 0.0);
}

pub fn kit(art: &mut Art, dc: &mut DrawingContext, mut waist: f64) {
    let mut num: f64 = (((0.0 - art.sin)) as f64).atan2(((0.86 * art.cos)) as f64);
    let mut array: Vec<Point> = vec![Point::default(); (33) as usize];
    let mut array2: Vec<Point> = vec![Point::default(); (33) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut a: f64 = (((((i) as f64) * std::f64::consts::PI) / 32.0) + num);
            let _ri268 = (i) as usize;
            array[_ri268] = { let _ha269 = guinzly::neck(art, a); guinzly::cloth_fn(art, a, _ha269) };
            let _ri270 = (i) as usize;
            array2[_ri270] = { let _ha271 = (guinzly::neck(art, a) - 1.8); guinzly::cloth_fn(art, a, _ha271) };
            { let _o = i; i += 1; _o };
        }
    }
    let mut list: Vec<Point> = array.clone().to_vec();
    let mut vector: Vector = (guinzly::at(art, -(14.0), 0.0, 0.0, 0.0) - guinzly::at(art, 0.0, 0.0, 0.0, 0.0));
    list.push(((array.clone()[(32) as usize].clone() + (vector * 0.2)) + Vector::new(-(8.0), 0.0)));
    list.push(((array.clone()[(32) as usize].clone() + (vector * 6.0)) + Vector::new(-(20.0), 0.0)));
    list.push(((array.clone()[(0) as usize].clone() + (vector * 6.0)) + Vector::new(20.0, 0.0)));
    list.push(((array.clone()[(0) as usize].clone() + (vector * 0.2)) + Vector::new(8.0, 0.0)));
    let mut geometry: Geometry = wolf::poly(true, &(list.clone()));
    dc.draw_geometry(Some(&(guinzly::JERSEY.clone())), None, &(geometry.clone()));
    dc.push_clip(&(geometry.clone()));
    dc.draw_geometry(None, Some(&(cat::line(guinzly::RED.clone(), 1.3))), &(wolf::poly(false, &(array2.clone()))));
    {
        let mut j: i32 = -(1);
        let mut _ff272 = true;
        loop {
            if !_ff272 { j += 2; } _ff272 = false;
            if !((j <= 1)) { break; }
            if (wolf::near(art, 0.0, ((j) as f64)) < -(0.3)) {
                continue;
            }
            {
                let mut k: i32 = 0;
                while (k < 2) {
                    let mut list2: Vec<Point> = Vec::new();
                    {
                        let mut l: i32 = 0;
                        while (l <= 24) {
                            let mut num2: f64 = ((((l) as f64) * std::f64::consts::PI) / 12.0);
                            let mut num3: f64 = ((((j) as f64) * 1.5) + (((0.29 + (0.06 * ((k) as f64)))) * ((num2) as f64).cos()));
                            if ((((num3 - num)) as f64).sin() > 0.0) {
                                list2.push({ let _ha273 = ((art.guinzly_length - 15.5) + (((11.5 + (2.0 * ((k) as f64)))) * ((num2) as f64).sin())); guinzly::cloth_fn(art, num3, _ha273) });
                            } else if ((list2.clone().len() as i32) > 1) {
                                dc.draw_geometry(None, Some(&(cat::line(guinzly::RED.clone(), 0.9))), &(wolf::poly(false, &(list2.clone()))));
                                list2.clear();
                            }
                            { let _o = l; l += 1; _o };
                        }
                    }
                    if ((list2.clone().len() as i32) > 1) {
                        dc.draw_geometry(None, Some(&(cat::line(guinzly::RED.clone(), 0.9))), &(wolf::poly(false, &(list2.clone()))));
                    }
                    { let _o = k; k += 1; _o };
                }
            }
        }
    }
    dc.pop();
    if (art.sin > 0.3) {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); guinzly::cloth_fn(&mut _sc, (((0.0 - u)) / 30.5), ((_snap.guinzly_length - 31.5) - v)) }}) };
        let mut pen: Pen = cat::line(guinzly::RED.clone(), 1.35);
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(-(6.4), -(3.0)), func.clone()(-(1.4), -(7.0)), func.clone()(-(1.0), 7.4), func.clone()(-(8.8), -(0.4))])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(6.2, -(3.0)), func.clone()(1.7, -(7.0)), func.clone()(1.2, 7.2), func.clone()(8.9, -(0.4)), func.clone()(6.9, -(2.2)), func.clone()(4.2, -(0.3))])));
    }
}

pub fn add_arms(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = ((if ((i != 0)) { 1 } else { (-(1)) }));
            let mut num2: f64 = ((art.guinzly_length - (13.6 * art.guinzly_upright)) - (9.0 * ((1.0 - art.guinzly_upright))));
            let mut num3: f64 = ((art.guinzly_b.clone()[(0) as usize].clone() + (art.guinzly_ax * num2)) - (art.guinzly_ay * 5.0));
            let mut num4: f64 = ((art.guinzly_b.clone()[(1) as usize].clone() + (art.guinzly_ay * num2)) + (art.guinzly_ax * 5.0));
            let mut num5: f64 = (((num * 28)) as f64);
            let mut num6: f64 = (art.pose.clone()[((10 + (i * 3))) as usize].clone() - num3);
            let mut num7: f64 = (art.pose.clone()[((11 + (i * 3))) as usize].clone() - num4);
            let mut num8: f64 = ((((num) as f64) * art.pose.clone()[((12 + (i * 3))) as usize].clone()) - num5);
            let mut num9: f64 = ((1.0) as f64).min(((30.0 / ((1E-06) as f64).max(((((((num6 * num6) + (num7 * num7)) + (num8 * num8))) as f64).sqrt()) as f64))) as f64);
            let mut num10: f64 = (num3 + (num6 * num9));
            let mut num11: f64 = ((-(6.0)) as f64).min(((num4 + (num7 * num9))) as f64);
            let mut num12: f64 = (num5 + (num8 * num9));
            let mut point: Point = cat::see(art, num3, num4, num5, 0.5);
            let mut point2: Point = { let _ha274 = ((-(9.0)) as f64).min((((((num4 + num11)) / 2.0) - (0.1 * art.guinzly_upright))) as f64); cat::see(art, (((num3 + num10)) / 2.0), _ha274, ((((num5 + num12)) / 2.0) + (((num) as f64) * 5.9)), 0.5) };
            let mut point3: Point = cat::see(art, num10, num11, num12, 0.5);
            let mut list: Vec<Point> = Vec::new();
            {
                let mut j: i32 = 0;
                while (j < 32) {
                    let mut vector: Vector = Vector::new(((((((j) as f64) * std::f64::consts::PI) / 16.0)) as f64).cos(), ((((((j) as f64) * std::f64::consts::PI) / 16.0)) as f64).sin());
                    list.push((point + (vector * 7.6)));
                    list.push((point2 + (vector * 9.0)));
                    list.push((point3 + (vector * 5.2)));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _ha275 = wolf::near(art, (((num3 + num10)) / 2.0), (((num5 + num12)) / 2.0)); wolf::add(art, _ha275, Some(guinzly::BROWN.clone()), None, &[guinzly::hull(list.clone())]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_beak(art: &mut Art) {
    if !(((art.head_sin < -(0.1)))) {
        let mut w: f64 = ((5.9 * ((art.head_sin) as f64).abs()) + (3.6 * ((art.head_cos) as f64).abs()));
        let mut c: Point = guinzly::n(art, 27.5, 0.0, 0.0);
        c.y = guinzly::front(art, 0.0, 1.6).y;
        let mut num: f64 = (2.6 * art.mouth);
        let mut upper: Geometry = wolf::bent(true, &[cat::p((c.x - w), c.y), cat::p((c.x - (w * 0.45)), (c.y - 3.8)), cat::p(c.x, (c.y - 3.7)), cat::p((c.x + (w * 0.45)), (c.y - 3.8)), cat::p((c.x + w), c.y), cat::p(c.x, (c.y + 0.5)), cat::p((c.x - w), c.y)]);
        let mut lower: Geometry = wolf::bent(true, &[cat::p((c.x - w), c.y), cat::p((c.x - (w * 0.5)), ((c.y + 3.4) + num)), cat::p(c.x, ((c.y + 3.5) + num)), cat::p((c.x + (w * 0.5)), ((c.y + 3.4) + num)), cat::p((c.x + w), c.y), cat::p(c.x, ((c.y + 0.4) + (num * 1.6))), cat::p((c.x - w), c.y)]);
        let mut whole: Geometry = wolf::bent(true, &[cat::p((c.x - w), c.y), cat::p((c.x - (w * 0.5)), ((c.y + 3.4) + num)), cat::p(c.x, ((c.y + 3.5) + num)), cat::p((c.x + (w * 0.5)), ((c.y + 3.4) + num)), cat::p((c.x + w), c.y), cat::p(c.x, (c.y - 0.6)), cat::p((c.x - w), c.y)]);
        let mut fang: Geometry = wolf::poly(true, &[cat::p((c.x + (w * 0.42)), (c.y + 0.1)), cat::p((c.x + (w * 0.68)), (c.y + 0.1)), cat::p((c.x + (w * 0.54)), (c.y + 1.9))]);
        { let _ha276 = Some({ let mut w = w.clone(); let mut c = c.clone(); let mut upper = upper.clone(); let mut lower = lower.clone(); let mut whole = whole.clone(); let mut fang = fang.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        dc.draw_geometry(Some(&(guinzly::SHADE.clone())), None, &(whole.clone()));
        dc.draw_geometry(Some(&(guinzly::BEAK.clone())), None, &(lower.clone()));
        dc.draw_geometry(Some(&(guinzly::BEAK.clone())), None, &(upper.clone()));
        dc.draw_geometry(None, Some(&(cat::line(guinzly::BEAK_LINE.clone(), 0.6))), &(wolf::bent(false, &[cat::p((c.x - w), c.y), cat::p(c.x, (c.y + 0.4)), cat::p((c.x + w), c.y)])));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(fang.clone()));
        }) as MoreFn }); wolf::add(art, 0.01, Some(guinzly::BEAK.clone()), _ha276, &[upper.clone()]) };
    }
}

pub fn add_ball(art: &mut Art) {
    let mut a: Point = { let _ha277 = (-(27.0) - (2.5 * ((0.0) as f64).max(((0.0 - art.head_sin)) as f64))); guinzly::n(art, 1.0, _ha277, 0.0) };
    let mut x: f64 = ((art.guinzly_b.clone()[(2) as usize].clone() + 27.0) + (12.0 * ((1.0 - ((art.guinzly_hand) as f64).abs()))));
    let mut z: f64 = (32.0 * art.guinzly_hand);
    let mut point: Point = { let _ha278 = (-(8.2) - (20.0 * guinzly::height(art))); cat::see(art, x, _ha278, z, 0.6) };
    let mut c: Point = wolf::mid(a, point, art.guinzly_carry);
    c.y -= (16.0 * (((std::f64::consts::PI * art.guinzly_carry)) as f64).sin());
    let mut depth: f64 = ((if ((art.guinzly_carry > 0.5)) { ((wolf::near(art, x, z) + 2.0)) } else { 15.8 }));
    { let _ha279 = Some({ let mut c = c.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_transform(&(Transform::Translate(c.x, c.y)));
    dc.push_transform(&(Transform::Rotate(((_art.guinzly_ball_turn * 180.0) / std::f64::consts::PI), 0.0, 0.0)));
    dc.push_transform(&(Transform::Scale(8.2, 8.2, 0.0, 0.0)));
    let mut pen: Pen = cat::line(guinzly::SHADE.clone(), 0.1);
    dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::bent(false, &[cat::p(-(0.19), -(0.86)), cat::p(0.0, -(0.2)), cat::p(0.79, -(0.1))])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::bent(false, &[cat::p(-(0.86), 0.02), cat::p(-(0.1), 0.08), cat::p(0.07, 0.77)])));
    dc.draw_line(&(pen.clone()), cat::p(-(0.52), -(0.45)), cat::p(0.64, 0.5));
    dc.draw_line(&(pen.clone()), cat::p(-(0.67), 0.54), cat::p(0.61, -(0.45)));
    dc.pop();
    dc.pop();
    dc.pop();
    }) as MoreFn }); wolf::add(art, depth, Some(guinzly::BALL_RED.clone()), _ha279, &[Geometry::ellipse(c, 8.2, 8.2)]) };
}

