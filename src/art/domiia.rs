#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub const W: f64 = 31.6;
pub static SKIN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBDDD6".to_string()));
pub static BLACK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#050505".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C21F2F".to_string()));
pub static FIRE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EF2430".to_string()));
pub static ORANGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FF9A1F".to_string()));
pub static YELLOW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFE04A".to_string()));
pub static SEAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#5A5A5E".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "DOMIIA!".to_string();
    art.head_room = 6.0;
    art.face_you = 0.55;
    art.glance = 0.0;
    art.push_reach = 32.0;
    art.paw_height = 20.0;
    art.upright = art.upright.clone();
    { let _av = -(44.0); art.upright[(14) as usize] = _av; art.upright[(11) as usize] = _av };
    { let _av = 28.0; art.upright[(15) as usize] = _av; art.upright[(12) as usize] = _av };
    art.pose = art.upright.clone();
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    art.domiia_clock = now;
    if (!(moving) && ((((((yaw_target) as f64).sin() > 0.9) || (act == Act::Loading)) || (((act == Act::None) && (rest == 1)))))) {
        yaw_target = (std::f64::consts::PI / 2.0);
    }
    let mut flag: bool = ((moving && run) && ((((act == Act::None) || (act == Act::Meow)) || (act == Act::Loading))));
    art.domiia_lift = (((((if flag { 1 } else { 0 }))) as f64) + { let _ha201 = (art.domiia_lift - ((((if flag { 1 } else { 0 }))) as f64)); cat::spring(_ha201, &mut art.domiia_lift_v, (((if flag { 9 } else { 7 })) as f64), ((dt) as f64).max((0.0001) as f64)) });
    wolf::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    if (act == Act::Meow) {
        art.closed = blink;
        art.happy = false;
    }
    art.rise = (((0.0) as f64).max((art.domiia_lift) as f64) * ((20.0 + (2.0 * (((now * 5.0)) as f64).sin()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    if (moving && run) {
        p[(6) as usize] = (-(15.0) + (2.0 * (((now * 9.0)) as f64).sin()));
        p[(8) as usize] = (-(15.0) - (2.0 * (((now * 9.0)) as f64).sin()));
        { let _av = -(9.0); p[(9) as usize] = _av; p[(7) as usize] = _av };
        { let _av = -(14.0); p[(13) as usize] = _av; p[(10) as usize] = _av };
        { let _av = -(40.0); p[(14) as usize] = _av; p[(11) as usize] = _av };
        { let _av = 22.0; p[(15) as usize] = _av; p[(12) as usize] = _av };
        p[(18) as usize] = -(4.0);
    } else if (act == Act::Meow) {
        p[(2) as usize] = -(2.0);
        p[(4) as usize] = -(2.0);
        p[(5) as usize] = -(64.0);
        p[(18) as usize] = (9.0 * (((t * 13.0)) as f64).sin());
        p[(10) as usize] = 14.0;
        p[(11) as usize] = (-(38.0) + (7.0 * (((t * 26.0)) as f64).sin()));
        p[(12) as usize] = 5.0;
        p[(13) as usize] = 6.0;
        p[(14) as usize] = -(58.0);
        p[(15) as usize] = 27.0;
    }
}

pub fn body(art: &mut Art) -> Vec<f64> {
    let mut pose: Vec<f64> = art.pose.clone();
    let mut array: Vec<f64> = pose.clone();
    array[(1) as usize] = (pose.clone()[(1) as usize].clone() * 0.6);
    array[(2) as usize] = (pose.clone()[(0) as usize].clone() + (((pose.clone()[(2) as usize].clone() - pose.clone()[(0) as usize].clone())) * 0.8));
    array[(3) as usize] = (array.clone()[(1) as usize].clone() + (((pose.clone()[(3) as usize].clone() - pose.clone()[(1) as usize].clone())) * 0.85));
    array[(4) as usize] = (array.clone()[(2) as usize].clone() + (((pose.clone()[(4) as usize].clone() - pose.clone()[(2) as usize].clone())) * 1.1));
    array[(5) as usize] = ((-(25.0)) as f64).min(((array.clone()[(3) as usize].clone() + (((pose.clone()[(5) as usize].clone() - pose.clone()[(3) as usize].clone())) * 1.6))) as f64);
    array[(6) as usize] *= 0.75;
    array[(8) as usize] *= 0.75;
    array[(17) as usize] = (pose.clone()[(17) as usize].clone() * 1.95);
    {
        let mut i: i32 = 10;
        while (i < 16) {
            let mut num: f64 = (pose.clone()[(i) as usize].clone() - pose.clone()[(2) as usize].clone());
            let mut num2: f64 = ((pose.clone()[((i + 1)) as usize].clone() - pose.clone()[(3) as usize].clone()) - 2.5);
            let mut num3: f64 = (pose.clone()[((i + 2)) as usize].clone() - 8.0);
            let mut num4: f64 = ((0.75) as f64).min(((15.0 / ((1E-06) as f64).max(((((((num * num) + (num2 * num2)) + (num3 * num3))) as f64).sqrt()) as f64))) as f64);
            array[(i) as usize] = (array.clone()[(2) as usize].clone() + (num * num4));
            array[((i + 1)) as usize] = ((array.clone()[(3) as usize].clone() + 4.0) + (num2 * num4));
            array[((i + 2)) as usize] = (11.0 + (num3 * num4));
            i += 3;
        }
    }
    return array.clone();
}

pub fn build(art: &mut Art) {
    art.domiia_b = art.v_body();
    domiia::add_wings(art);
    domiia::add_devil_tail(art);
    domiia::add_legs_and_fire(art);
    domiia::add_suit(art);
    domiia::add_sleeves(art);
    domiia::add_devil_head(art);
}

pub fn add_wings(art: &mut Art) {
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut f: f64 = ((0.0) as f64).max((((1.0) as f64).min((art.domiia_lift) as f64)) as f64);
            let mut num: f64 = (((0.06 * (((art.domiia_clock * 2.2)) as f64).sin()) * ((1.0 - f))) + ((((0.42 * (((art.domiia_clock * 17.0)) as f64).sin()) + 0.1)) * f));
            let mut ca: f64 = ((num) as f64).cos();
            let mut sa: f64 = ((num) as f64).sin();
            let mut side: i32 = i;
            let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut f = f.clone(); let mut ca = ca.clone(); let mut sa = sa.clone(); let mut side = side.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {
            let mut num2: f64 = (u - 8.0);
            let mut num3: f64 = ((8.0 + (num2 * ca)) + (v * sa));
            let mut num4: f64 = ((v * ca) - (num2 * sa));
            let mut num5: f64 = (1.0 + (0.3 * f));
            return { let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.domiia_b.clone()[(2) as usize].clone() - 7.0) - (((num3 - 8.0)) * ((0.55 + (0.7 * f))))), (_snap.domiia_b.clone()[(3) as usize].clone() + (num4 * num5)), (((side) as f64) * ((8.0 + (((num3 - 8.0)) * num5)))), 0.15) };
            }) };
            let mut geometry: Geometry = wolf::bent(true, &[func.clone()(37.2, -(17.5)), func.clone()(38.0, -(3.5)), func.clone()(29.0, 4.7), func.clone()(20.0, 8.5), func.clone()(8.0, 6.5), func.clone()(6.0, 1.0), func.clone()(8.0, -(3.5)), func.clone()(20.0, -(1.5)), func.clone()(25.0, -(8.5)), func.clone()(30.0, -(5.0)), func.clone()(32.5, -(11.0)), func.clone()(35.5, -(13.5)), func.clone()(37.2, -(17.5))]);
            { let _ha203 = wolf::near(art, -(16.0), (((i * 7)) as f64)); wolf::add(art, _ha203, Some((if ((i > 0)) { wolf::SNOW.clone() } else { domiia::BLACK.clone() })), None, &[geometry.clone()]) };
            i += 2;
        }
    }
}

pub fn add_devil_tail(art: &mut Art) {
    let mut w: f64 = (((art.pose.clone()[(16) as usize].clone() - 5.0)) * 0.012);
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut w = w.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.domiia_b.clone()[(0) as usize].clone() - 7.0) - (((u - 8.0)) * 0.6)), (((_snap.domiia_b.clone()[(1) as usize].clone() + 18.0) + v) + (((u - 8.0)) * w)), (0.0 - u), 0.15) }}) };
    let mut geometry: Geometry = wolf::bent(false, &[func.clone()(8.0, -(17.0)), func.clone()(17.0, -(10.0)), func.clone()(23.5, -(10.5)), func.clone()(30.0, -(11.0)), func.clone()(30.2, -(19.5))]);
    let mut geometry2: Geometry = wolf::poly(true, &[func.clone()(30.4, -(23.4)), func.clone()(34.0, -(16.0)), func.clone()(30.2, -(18.6)), func.clone()(25.8, -(17.2))]);
    let mut num: f64 = wolf::near(art, -(14.0), -(8.0));
    wolf::add(art, num, Some(domiia::RED.clone()), None, &[geometry.clone().widened((Pen::new(Some(domiia::RED.clone()), 1.7)).thickness)]);
    wolf::add(art, (num + 0.1), Some(domiia::BLACK.clone()), None, &[geometry2.clone()]);
}

pub fn add_legs_and_fire(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = ((if ((i != 0)) { 1 } else { (-(1)) }));
            let mut num2: f64 = (((num) as f64) * art.domiia_b.clone()[(17) as usize].clone());
            let mut num3: f64 = art.domiia_b.clone()[((6 + (i * 2))) as usize].clone();
            let mut y: f64 = (art.domiia_b.clone()[((7 + (i * 2))) as usize].clone() - 6.0);
            let mut a: Point = { let _ha204 = art.domiia_b.clone()[(0) as usize].clone(); let _ha205 = (art.domiia_b.clone()[(1) as usize].clone() + 1.0); cat::see(art, _ha204, _ha205, (num2 * 0.82), 0.6) };
            let mut foot: Point = cat::see(art, num3, y, num2, 0.6);
            let mut num4: f64 = ({ let _ha206 = (((num3 + art.domiia_b.clone()[(0) as usize].clone())) / 2.0); wolf::near(art, _ha206, num2) } - 1.0);
            num4 = ((if ((art.domiia_b.clone()[(1) as usize].clone() < -(12.0))) { (((num4 * 0.05) - 2.0)) } else { num4 }));
            wolf::add(art, num4, Some(domiia::BLACK.clone()), None, &[wolf::cone(a, 7.0, foot, 6.2), wolf::cone(cat::p((foot.x - 2.0), foot.y), 6.0, cat::p((foot.x + 2.0), foot.y), 6.0)]);
            let mut e: f64 = ((-(1.0)) as f64).max((((1.0) as f64).min(((2.0 * ((((((-(num))) as f64) * art.sin) - art.cos)))) as f64)) as f64);
            let mut sway: f64 = (0.7 * ((((art.domiia_clock * 11.0) + ((((i * 2))) as f64))) as f64).sin());
            let mut sway2: f64 = (0.6 * (((((art.domiia_clock * 15.0) + 1.0) + ((i) as f64))) as f64).sin());
            let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut foot = foot.clone(); let mut e = e.clone(); let mut sway = sway.clone(); let mut sway2 = sway2.clone(); Rc::new(move |u: f64, v: f64| {cat::p(((foot.x + (e * u)) + ((if ((v < -(9.0))) { sway } else { 0.0 }))), (((foot.y + 6.0) + v) + ((if ((v < -(9.0))) { sway2 } else { 0.0 }))))}) };
            let mut geometry: Geometry = wolf::poly(true, &[func.clone()(14.0, -(16.3)), func.clone()(12.2, -(11.3)), func.clone()(9.9, -(8.9)), func.clone()(8.8, -(8.9)), func.clone()(8.4, -(12.0)), func.clone()(7.6, -(9.6)), func.clone()(4.0, -(8.5)), func.clone()(3.0, -(2.6)), func.clone()(8.0, -(2.0)), func.clone()(11.5, -(2.4)), func.clone()(14.4, -(4.4)), func.clone()(15.6, -(6.4)), func.clone()(14.0, -(6.3)), func.clone()(13.5, -(8.6)), func.clone()(15.8, -(10.8)), func.clone()(14.0, -(10.6))]);
            let mut orange: Geometry = wolf::poly(true, &[func.clone()(11.7, -(8.8)), func.clone()(9.0, -(7.1)), func.clone()(7.4, -(8.6)), func.clone()(4.0, -(7.0)), func.clone()(4.0, -(2.8)), func.clone()(9.6, -(2.8)), func.clone()(12.2, -(4.9)), func.clone()(11.0, -(5.8))]);
            let mut yellow: Geometry = wolf::poly(true, &[func.clone()(8.6, -(5.4)), func.clone()(5.0, -(6.4)), func.clone()(4.0, -(2.8)), func.clone()(8.4, -(2.9))]);
            { let _ha207 = Some({ let mut orange = orange.clone(); let mut yellow = yellow.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.draw_geometry(Some(&(domiia::ORANGE.clone())), None, &(orange.clone()));
            dc.draw_geometry(Some(&(domiia::YELLOW.clone())), None, &(yellow.clone()));
            }) as MoreFn }); wolf::add(art, (num4 - 0.3), Some(domiia::FIRE.clone()), _ha207, &[geometry.clone()]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_suit(art: &mut Art) {
    let mut hip: Point = { let _ha208 = art.q.clone()[(0) as usize].clone(); let _ha209 = art.q.clone()[(1) as usize].clone(); cat::p(_ha208, _ha209) };
    let mut center: Point = { let _ha210 = art.q.clone()[(2) as usize].clone(); let _ha211 = art.q.clone()[(3) as usize].clone(); cat::p(_ha210, _ha211) };
    let mut dx: f64 = (center.x - hip.x);
    let mut dy: f64 = (center.y - hip.y);
    let mut num: f64 = ((((dx * dx) + (dy * dy))) as f64).sqrt();
    if (num < 3.0) {
        dx = 0.0;
        dy = -(1.0);
    } else {
        dx /= num;
        dy /= num;
    }
    let mut num2: f64 = (((((289.0 * art.sin) * art.sin) + ((182.0 * art.cos) * art.cos))) as f64).sqrt();
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut hip = hip.clone(); let mut dx = dx.clone(); let mut dy = dy.clone(); Rc::new(move |u: f64, v: f64| {cat::p(((hip.x + (dx * v)) - (dy * u)), ((hip.y + (dy * v)) + (dx * u)))}) };
    let mut coat: Geometry = wolf::poly(true, &[func.clone()((0.0 - num2), 0.0), func.clone()((((0.0 - num2)) * 0.68), (num + 1.0)), func.clone()((num2 * 0.68), (num + 1.0)), func.clone()(num2, 0.0)]);
    let mut hem: Geometry = wolf::cone(func.clone()(((0.0 - num2) + 3.0), 1.0), 3.4, func.clone()((num2 - 3.0), 1.0), 3.4);
    let mut collar: Geometry = Geometry::ellipse(center, (num2 * 0.68), 8.0);
    { let _ha212 = Some({ let mut coat = coat.clone(); let mut hem = hem.clone(); let mut collar = collar.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    if !(((_art.sin < 0.1))) {
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = _art.clone_proj(); Rc::new(move |z: f64, f: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.domiia_b.clone()[(0) as usize].clone() + (((_snap.domiia_b.clone()[(2) as usize].clone() - _snap.domiia_b.clone()[(0) as usize].clone())) * f)) + ((((0.0) as f64).max(((196.0 - (z * z))) as f64)) as f64).sqrt()), ((_snap.domiia_b.clone()[(1) as usize].clone() + (((_snap.domiia_b.clone()[(3) as usize].clone() - _snap.domiia_b.clone()[(1) as usize].clone())) * f)) - 1.4), z, 0.3) }}) };
        dc.push_clip(&(wolf::group(&[coat.clone(), hem.clone(), collar.clone()])));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[func2.clone()(9.0, 1.3), func2.clone()(6.3, 0.84), func2.clone()(6.3, 0.14), func2.clone()(-(6.3), 0.14), func2.clone()(-(6.3), 0.84), func2.clone()(-(9.0), 1.3)])));
        dc.draw_geometry(Some(&(domiia::BLACK.clone())), None, &(wolf::poly(true, &[func2.clone()(0.0, 1.05), func2.clone()(-(2.6), 0.88), func2.clone()(-(1.2), 0.72), func2.clone()(-(2.6), 0.4), func2.clone()(0.0, 0.2), func2.clone()(2.6, 0.4), func2.clone()(1.2, 0.72), func2.clone()(2.6, 0.88)])));
        let mut pen: Pen = cat::line(domiia::SEAM.clone(), 0.6);
        {
            let mut num3: i32 = -(1);
            while (num3 <= 1) {
                dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func2.clone()((((num3) as f64) * 11.5), 1.1), func2.clone()((((num3) as f64) * 10.4), 0.76), func2.clone()((((num3) as f64) * 7.3), 0.86), func2.clone()((((num3) as f64) * 8.6), 0.64), func2.clone()((((num3) as f64) * 6.4), 0.36)])));
                dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func2.clone()((((num3) as f64) * 6.3), 0.3), func2.clone()((((num3) as f64) * 6.3), -(0.12)), func2.clone()((((num3) as f64) * 13.5), 0.02)])));
                num3 += 2;
            }
        }
        dc.pop();
    }
    }) as MoreFn }); wolf::add(art, 0.0, Some(domiia::BLACK.clone()), _ha212, &[coat.clone(), hem.clone(), collar.clone()]) };
}

pub fn add_sleeves(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = ((if ((i != 0)) { 1 } else { (-(1)) }));
            let mut x: f64 = art.domiia_b.clone()[(2) as usize].clone();
            let mut num2: f64 = (art.domiia_b.clone()[(3) as usize].clone() + 4.5);
            let mut z: f64 = (((num * 13)) as f64);
            let mut x2: f64 = art.domiia_b.clone()[((10 + (i * 3))) as usize].clone();
            let mut num3: f64 = art.domiia_b.clone()[((11 + (i * 3))) as usize].clone();
            let mut z2: f64 = (((num) as f64) * art.domiia_b.clone()[((12 + (i * 3))) as usize].clone());
            let mut a: Point = cat::see(art, x, num2, z, 0.5);
            let mut center: Point = cat::see(art, x2, num3, z2, 0.5);
            let mut num4: f64 = wolf::near(art, x2, z2);
            let mut num5: f64 = ((if ((((num4 > 6.0) && (num3 < (num2 + 9.0))) && (art.domiia_b.clone()[(5) as usize].clone() < -(40.0)))) { 16.0 } else { (((((num4 + wolf::near(art, x, z))) / 2.0) - 1.5)) }));
            wolf::add(art, num5, Some(domiia::SKIN.clone()), None, &[Geometry::ellipse(center, 4.3, 4.3)]);
            wolf::add(art, (num5 + 0.05), Some(domiia::BLACK.clone()), None, &[wolf::cone(a, 5.2, wolf::mid(a, center, 0.72), 5.5)]);
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn n(art: &mut Art, mut x: f64, mut y: f64, mut z: f64) -> Point {
    return { let _ha213 = ((art.q.clone()[(4) as usize].clone() + (x * art.head_cos)) - (z * art.head_sin)); let _ha214 = (art.q.clone()[(5) as usize].clone() + (((((y * art.tilt_cos) + ((x * art.tilt_sin) * 0.8)) + (z * art.roll_sin))) * 0.94)); cat::p(_ha213, _ha214) };
}

pub fn toward(art: &mut Art, mut x: f64, mut z: f64) -> f64 {
    return ((x * art.head_sin) + (z * art.head_cos));
}

pub fn on(art: &mut Art, mut z: f64, mut y: f64) -> Point {
    z = ((-(1.0)) as f64).max((((1.0) as f64).min(((z / 31.6)) as f64)) as f64);
    let mut num: f64 = (((1.0 - (z * z))) as f64).sqrt();
    let mut num2: f64 = ((num * art.head_cos) - (z * art.head_sin));
    if (domiia::toward(art, num, z) < 0.0) {
        num2 = ((((if (!(((num2 < 0.0)))) { 1 } else { (-(1)) }))) as f64);
    }
    return { let _ha215 = (art.q.clone()[(4) as usize].clone() + (num2 * 31.6)); let _ha216 = (art.q.clone()[(5) as usize].clone() + (((((y * art.tilt_cos) + (25.28 * art.tilt_sin)) + ((z * 31.6) * art.roll_sin))) * 0.94)); cat::p(_ha215, _ha216) };
}

pub fn add_devil_head(art: &mut Art) {
    let mut num: f64 = (11.0 * ((art.head_sin) as f64).abs());
    let mut radius_x: f64 = (((((424.36000000000007 * art.head_sin) * art.head_sin) + ((841.0 * art.head_cos) * art.head_cos))) as f64).sqrt();
    let mut num2: f64 = (8.0 * ((art.head_sin) as f64).abs());
    let mut radius_x2: f64 = (((((400.0 * art.head_sin) * art.head_sin) + ((676.0 * art.head_cos) * art.head_cos))) as f64).sqrt();
    let mut array: Vec<Geometry> = vec![Geometry::ellipse({ let _ha217 = (art.q.clone()[(4) as usize].clone() - num); let _ha218 = (art.q.clone()[(5) as usize].clone() - 4.5); cat::p(_ha217, _ha218) }, radius_x, 22.0), Geometry::ellipse({ let _ha219 = (art.q.clone()[(4) as usize].clone() + num); let _ha220 = (art.q.clone()[(5) as usize].clone() - 4.5); cat::p(_ha219, _ha220) }, radius_x, 22.0), Geometry::ellipse({ let _ha221 = (art.q.clone()[(4) as usize].clone() - num2); let _ha222 = (art.q.clone()[(5) as usize].clone() + 6.0); cat::p(_ha221, _ha222) }, radius_x2, 18.0), Geometry::ellipse({ let _ha223 = (art.q.clone()[(4) as usize].clone() + num2); let _ha224 = (art.q.clone()[(5) as usize].clone() + 6.0); cat::p(_ha223, _ha224) }, radius_x2, 18.0)];
    let mut outline: Geometry = wolf::group(&(array.clone()));
    { let _ha225 = Some({ let mut outline = outline.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(outline.clone()));
    domiia::back_of_head(_art, dc);
    domiia::face_fn(_art, dc);
    dc.pop();
    }) as MoreFn }); wolf::add(art, 15.0, Some(domiia::RED.clone()), _ha225, &(array.clone())) };
    {
        let mut num3: i32 = -(1);
        while (num3 <= 1) {
            let mut side: i32 = num3;
            let mut geometry: Geometry = wolf::bent(true, &[domiia::n(art, 3.0, 5.0, (((num3 * 25)) as f64)), domiia::n(art, -(5.0), 2.0, (((num3 * 31)) as f64)), domiia::n(art, -(15.0), -(1.0), (((num3) as f64) * 35.6)), domiia::n(art, -(9.0), 9.0, (((num3 * 32)) as f64)), domiia::n(art, -(2.0), 16.5, (((num3 * 26)) as f64)), domiia::n(art, 3.0, 18.0, (((num3 * 23)) as f64)), domiia::n(art, 8.0, 17.0, (((num3 * 19)) as f64)), domiia::n(art, 7.0, 9.0, (((num3 * 21)) as f64)), domiia::n(art, 3.0, 5.0, (((num3 * 25)) as f64))]);
            let mut flag: bool = ((domiia::toward(art, 0.0, ((num3) as f64)) > -(0.2)) && (((art.head_sin >= 0.0) || (domiia::toward(art, 0.6, (0.8 * ((num3) as f64))) > -(0.2)))));
            { let _ha226 = Some({ let mut side = side.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            let mut center: Point = domiia::n(_art, -(4.0), 15.5, (((side) as f64) * 28.2));
            dc.draw_ellipse(None, Some(&(cat::line(domiia::BLACK.clone(), 1.0))), center, (0.8 + (1.3 * ((_art.head_sin) as f64).abs())), 2.3);
            }) as MoreFn }); wolf::add(art, (if flag { 15.4 } else { 14.0 }), Some(domiia::SKIN.clone()), _ha226, &[geometry.clone()]) };
            let mut point: Point = domiia::n(art, -(1.0), -(40.0), (((num3) as f64) * 8.8));
            let mut point2: Point = domiia::n(art, 0.0, -(23.5), (((num3) as f64) * 10.3));
            { let _ha227 = (15.5 + (0.1 * domiia::toward(art, 0.0, ((num3) as f64)))); wolf::add(art, _ha227, Some(domiia::BLACK.clone()), None, &[wolf::bent(true, &[cat::p((point2.x - 4.4), (point2.y + 0.3)), cat::p(((((point2.x + point.x)) / 2.0) - 3.2), (((point2.y + point.y)) / 2.0)), cat::p((point.x - 0.9), point.y), cat::p(point.x, (point.y - 1.2)), cat::p((point.x + 0.9), point.y), cat::p(((((point2.x + point.x)) / 2.0) + 3.2), (((point2.y + point.y)) / 2.0)), cat::p((point2.x + 4.4), (point2.y + 0.3)), cat::p(point2.x, (point2.y + 3.6)), cat::p((point2.x - 4.4), (point2.y + 0.3))])]) };
            let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); let mut _snap = art.clone_proj(); Rc::new(move |z: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); domiia::n(&mut _sc, ((((((0.0) as f64).max(((998.5600000000001 - (z * z))) as f64)) as f64).sqrt() - 2.0) + (((0.0) as f64).max(((0.0 - y)) as f64) * 0.45)), y, (((side) as f64) * z)) }}) };
            let mut num4: f64 = domiia::toward(art, 27.0, (((num3 * 13)) as f64));
            if (num4 > -(8.0)) {
                wolf::add(art, (if ((num4 > 9.0)) { 15.7 } else { 13.0 }), Some(domiia::BLACK.clone()), None, &[wolf::bent(true, &[func.clone()(15.9, -(15.6)), func.clone()(19.6, -(14.5)), func.clone()(19.2, -(8.8)), func.clone()(19.0, -(2.0)), func.clone()(15.0, 1.0), func.clone()(12.6, 3.0), func.clone()(9.8, 0.0), func.clone()(6.3, -(3.0)), func.clone()(8.2, -(6.0)), func.clone()(13.6, -(7.5)), func.clone()(14.0, -(12.0)), func.clone()(14.2, -(14.0)), func.clone()(14.6, -(15.4)), func.clone()(15.2, -(16.4)), func.clone()(15.9, -(15.6))])]);
            }
            num3 += 2;
        }
    }
}

pub fn half(art: &mut Art, mut side: i32) -> bool {
    return (domiia::toward(art, 0.94, (0.34 * ((side) as f64))) > 0.45);
}

pub fn back_turn(art: &mut Art, mut z: f64) -> f64 {
    return (((((-(1.0)) as f64).max((((1.0) as f64).min(((z / 31.6)) as f64)) as f64)) as f64).asin() - ieee_remainder((((art.yaw + art.head_turn) + (std::f64::consts::PI / 2.0))) as f64, ((std::f64::consts::PI * 2.0)) as f64));
}

pub fn back_shows(art: &mut Art, mut z: f64) -> bool {
    return (((domiia::back_turn(art, z)) as f64).cos() > 0.2);
}

pub fn back(art: &mut Art, mut z: f64, mut y: f64) -> Point {
    let mut a: f64 = (((-(std::f64::consts::PI) / 2.0)) as f64).max(((((std::f64::consts::PI / 2.0)) as f64).min((domiia::back_turn(art, z)) as f64)) as f64);
    return { let _ha228 = (art.q.clone()[(4) as usize].clone() + (31.6 * ((a) as f64).sin())); let _ha229 = (art.q.clone()[(5) as usize].clone() + (((((y * art.tilt_cos) - (25.28 * art.tilt_sin)) + (z * art.roll_sin))) * 0.94)); cat::p(_ha228, _ha229) };
}

pub fn back_oval(art: &mut Art, mut z: f64, mut y: f64, mut rz: f64, mut ry: f64) -> Geometry {
    let mut array: Vec<Point> = vec![Point::default(); (28) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = (((((i) as f64) * std::f64::consts::PI) * 2.0) / (((array.clone().len() as i32)) as f64));
            let _ri230 = (i) as usize;
            array[_ri230] = domiia::back(art, (z + (rz * ((num) as f64).cos())), (y + (ry * ((num) as f64).sin())));
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(true, &(array.clone()));
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if (art.head_sin > 0.95) {
        return;
    }
    dc.draw_geometry(Some(&(domiia::SKIN.clone())), None, &(wolf::poly(true, &[domiia::back(art, -(31.6), 14.5), domiia::back(art, -(26.0), 14.8), domiia::back(art, -(21.0), 15.8), domiia::back(art, -(14.0), 16.2), domiia::back(art, -(9.0), 20.0), domiia::back(art, -(4.8), 22.0), domiia::back(art, -(3.8), 21.6), domiia::back(art, 0.0, 15.8), domiia::back(art, 3.8, 21.6), domiia::back(art, 4.8, 22.0), domiia::back(art, 9.0, 20.0), domiia::back(art, 14.0, 16.2), domiia::back(art, 21.0, 15.8), domiia::back(art, 26.0, 14.8), domiia::back(art, 31.6, 14.5), domiia::back(art, 31.6, 45.0), domiia::back(art, 16.0, 45.0), domiia::back(art, 0.0, 45.0), domiia::back(art, -(16.0), 45.0), domiia::back(art, -(31.6), 45.0)])));
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            if domiia::back_shows(art, (((i) as f64) * 9.6)) {
                dc.draw_geometry(Some(&(domiia::BLACK.clone())), None, &(domiia::back_oval(art, (((i) as f64) * 9.6), 2.2, 5.7, 7.2)));
            }
            i += 2;
        }
    }
    if domiia::back_shows(art, 0.0) {
        dc.draw_geometry(Some(&(domiia::BLACK.clone())), None, &(domiia::back_oval(art, 0.0, 7.2, 2.5, 1.9)));
    }
    if domiia::back_shows(art, 19.2) {
        dc.draw_geometry(Some(&(domiia::BLACK.clone())), None, &(wolf::bent(true, &[domiia::back(art, 19.0, -(4.6)), domiia::back(art, 19.6, -(6.6)), domiia::back(art, 21.2, -(5.8)), domiia::back(art, 23.0, -(4.4)), domiia::back(art, 21.4, -(2.6)), domiia::back(art, 20.4, -(1.2)), domiia::back(art, 19.0, -(0.6)), domiia::back(art, 17.0, -(2.2)), domiia::back(art, 16.6, -(4.0)), domiia::back(art, 16.4, -(6.0)), domiia::back(art, 17.8, -(5.8)), domiia::back(art, 18.8, -(5.6)), domiia::back(art, 19.0, -(4.6))])));
    }
    domiia::back_name(art, dc);
}

pub fn back_name(art: &mut Art, dc: &mut DrawingContext) {
    let mut pen: Pen = cat::line(wolf::SNOW.clone(), 1.3);
    if domiia::back_shows(art, -(12.0)) {
        dc.draw_line(&(pen.clone()), domiia::back(art, -(14.6), -(15.8)), domiia::back(art, -(14.6), -(9.3)));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::bent(false, &[domiia::back(art, -(15.5), -(15.8)), domiia::back(art, -(9.9), -(16.8)), domiia::back(art, -(9.6), -(13.1)), domiia::back(art, -(9.9), -(9.5)), domiia::back(art, -(14.9), -(9.3))])));
    }
    if domiia::back_shows(art, -(6.4)) {
        dc.draw_geometry(None, Some(&(pen.clone())), &(domiia::back_oval(art, -(6.4), -(12.3), 1.9, 1.9)));
    }
    if domiia::back_shows(art, 1.0) {
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[domiia::back(art, -(3.5), -(8.9)), domiia::back(art, -(1.4), -(16.5)), domiia::back(art, 1.3, -(13.1)), domiia::back(art, 3.6, -(16.7)), domiia::back(art, 5.6, -(8.5))])));
        dc.draw_geometry(None, Some(&(cat::line(wolf::SNOW.clone(), 0.6))), &(wolf::bent(false, &[domiia::back(art, -(1.3), -(11.0)), domiia::back(art, -(0.2), -(9.9)), domiia::back(art, 0.8, -(10.9)), domiia::back(art, 1.9, -(9.9)), domiia::back(art, 3.0, -(11.0))])));
    }
    if domiia::back_shows(art, 7.5) {
        dc.draw_line(&(pen.clone()), domiia::back(art, 6.7, -(15.1)), domiia::back(art, 6.8, -(10.7)));
        dc.draw_line(&(pen.clone()), domiia::back(art, 8.9, -(14.5)), domiia::back(art, 8.9, -(10.2)));
        dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, domiia::back(art, 6.4, -(17.0)), 0.75, 0.75);
        dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, domiia::back(art, 8.8, -(16.4)), 0.75, 0.75);
    }
    if domiia::back_shows(art, 13.0) {
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[domiia::back(art, 10.3, -(10.4)), domiia::back(art, 12.7, -(16.5)), domiia::back(art, 15.6, -(10.4))])));
        dc.draw_line(&(pen.clone()), domiia::back(art, 10.6, -(12.4)), domiia::back(art, 15.2, -(13.2)));
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    if (domiia::toward(art, 1.0, 0.0) > -(0.9)) {
        let mut array: Vec<i32> = vec![1, -(1)];
        let mut array2: Vec<i32> = array.clone();
        for num in array2.clone().iter().cloned() {
            let mut ear: f64 = (ieee_remainder((((((((num) as f64) * 1.6) + art.yaw) + art.head_turn) - (std::f64::consts::PI / 2.0))) as f64, ((std::f64::consts::PI * 2.0)) as f64) - (((num) as f64) * 1.6));
            let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut ear = ear.clone(); let mut _snap = art.clone_proj(); Rc::new(move |turn: f64, y: f64| {{ let _ha231 = (_snap.q.clone()[(4) as usize].clone() - (31.6 * (((((-(std::f64::consts::PI) / 2.0)) as f64).max(((((std::f64::consts::PI / 2.0)) as f64).min(((turn + ear)) as f64)) as f64)) as f64).sin())); let _ha232 = (_snap.q.clone()[(5) as usize].clone() + (((((y * _snap.tilt_cos) + (25.28 * _snap.tilt_sin)) + ((((turn) as f64).sin() * 31.6) * _snap.roll_sin))) * 0.94)); cat::p(_ha231, _ha232) }}) };
            let mut array3: Vec<Vec<f64>> = vec![vec![0.0, -(1.0)], vec![3.0, -(3.2)], vec![8.0, -(6.0)], vec![13.0, -(6.0)], vec![17.0, -(2.0)], vec![21.0, 3.0], vec![24.5, 6.0]];
            let mut list: Vec<Point> = Vec::new();
            list.push(func.clone()(((((-(num))) as f64) * 0.02), -(1.0)));
            {
                let mut num2: i32 = 0;
                while (num2 < 7) {
                    list.push(func.clone()((((num) as f64) * (((array3.clone()[(num2) as usize][(0) as usize].clone() / 31.6)) as f64).asin()), array3.clone()[(num2) as usize][(1) as usize].clone()));
                    { let _o = num2; num2 += 1; _o };
                }
            }
            {
                let mut num3: i32 = 0;
                while (num3 < 6) {
                    list.push(func.clone()((((num) as f64) * ((1.0 + (((num3) as f64) * 0.12)))), (7.0 + (((num3) as f64) * 1.5))));
                    { let _o = num3; num3 += 1; _o };
                }
            }
            {
                let mut num4: i32 = 6;
                while (num4 >= 0) {
                    list.push(func.clone()((((((num * num4))) as f64) * 0.27), 45.0));
                    { let _o = num4; num4 -= 1; _o };
                }
            }
            list.push(func.clone()(((((-(num))) as f64) * 0.02), 45.0));
            dc.draw_geometry(Some(&(domiia::SKIN.clone())), None, &(wolf::poly(true, &(list.clone()))));
        }
    }
    {
        let mut num5: i32 = -(1);
        while (num5 <= 1) {
            let mut side: i32 = num5;
            let mut func2: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); let mut _snap = art.clone_proj(); Rc::new(move |z: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); domiia::on(&mut _sc, (z * ((side) as f64)), y) }}) };
            if domiia::half(art, num5) {
                domiia::devil_eye(art, dc, func2.clone(), num5);
            }
            if (domiia::toward(art, 0.8, (0.6 * ((num5) as f64))) > 0.0) {
                dc.draw_geometry(Some(&(domiia::RED.clone())), None, &(wolf::poly(true, &[func2.clone()(14.5, -(5.0)), func2.clone()(16.2, 0.5), func2.clone()(17.6, 9.0), func2.clone()(18.0, 15.6), func2.clone()(18.9, 16.8), func2.clone()(19.8, 15.6), func2.clone()(21.3, 10.0), func2.clone()(23.0, 5.4), func2.clone()(23.5, 8.0), func2.clone()(25.0, 6.0), func2.clone()(25.0, -(5.0))])));
            }
            num5 += 2;
        }
    }
    if !(((domiia::toward(art, 1.0, 0.0) < 0.25))) {
        dc.draw_geometry(Some(&(domiia::BLACK.clone())), None, &(wolf::poly(true, &[domiia::on(art, 0.6, -(18.7)), domiia::on(art, 2.1, -(17.0)), domiia::on(art, 1.6, -(15.3)), domiia::on(art, 3.2, -(14.9)), domiia::on(art, 5.9, -(10.4)), domiia::on(art, 2.6, -(13.1)), domiia::on(art, 0.2, -(13.1))])));
        dc.draw_geometry(Some(&(domiia::BLACK.clone())), None, &(wolf::poly(true, &[domiia::on(art, -(0.4), -(18.7)), domiia::on(art, -(3.6), -(12.4)), domiia::on(art, -(1.0), -(12.6))])));
        dc.draw_geometry(Some(&(domiia::BLACK.clone())), None, &(wolf::poly(true, &[domiia::on(art, 5.4, -(9.7)), domiia::on(art, 2.3, -(12.4)), domiia::on(art, -(3.0), -(12.2)), domiia::on(art, -(5.2), -(9.0)), domiia::on(art, 1.1, -(10.8))])));
        if (art.mouth > 0.05) {
            let mut center: Point = domiia::on(art, 0.0, 18.4);
            let mut num6: f64 = (0.45 + (0.55 * ((art.head_sin) as f64).abs()));
            dc.draw_ellipse(Some(&(domiia::BLACK.clone())), None, center, (((1.8 + (2.4 * art.mouth))) * num6), (1.0 + (3.0 * art.mouth)));
            dc.draw_ellipse(Some(&(cat::TONGUE.clone())), None, cat::p(center.x, (center.y + (1.3 * art.mouth))), (((1.0 + (1.4 * art.mouth))) * num6), (1.6 * art.mouth));
            return;
        }
        dc.draw_geometry(None, Some(&(cat::line(domiia::BLACK.clone(), 1.3))), &(wolf::bent(false, &[domiia::on(art, 0.9, 16.0), domiia::on(art, -(1.2), 14.4), domiia::on(art, -(2.3), 16.3), domiia::on(art, -(2.8), 18.0), domiia::on(art, -(0.8), 18.2), domiia::on(art, -(3.4), 18.2), domiia::on(art, -(3.0), 20.0), domiia::on(art, -(2.0), 21.8), domiia::on(art, 0.9, 20.2)])));
    }
}

pub fn devil_eye(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32) {
    let mut pen: Pen = cat::line(domiia::BLACK.clone(), 1.4);
    dc.draw_line(&(pen.clone()), at.clone()(7.9, (if art.happy { 3.0 } else { 4.7 })), at.clone()(4.3, (if art.happy { 2.4 } else { 6.8 })));
    if art.swirl {
        let mut array: Vec<Point> = vec![Point::default(); (27) as usize];
        {
            let mut i: i32 = 0;
            while (i < (array.clone().len() as i32)) {
                let _ri233 = (i) as usize;
                array[_ri233] = at.clone()((10.4 + (((((((i) as f64) * 0.5)) as f64).cos() * ((i) as f64)) * 0.22)), (10.6 + (((((((i) as f64) * 0.5)) as f64).sin() * ((i) as f64)) * 0.22)));
                { let _o = i; i += 1; _o };
            }
        }
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &(array.clone()))));
        return;
    }
    if art.closed {
        dc.draw_geometry(None, Some(&(cat::line(domiia::BLACK.clone(), 1.7))), &((if art.happy { wolf::bent(false, &[at.clone()(15.5, 12.5), at.clone()(10.4, 4.5), at.clone()(5.0, 12.5)]) } else { wolf::bent(false, &[at.clone()(16.0, 9.5), at.clone()(10.0, 15.5), at.clone()(3.8, 11.5)]) })));
        return;
    }
    let mut geometry: Geometry = wolf::bent(true, &[at.clone()(17.2, 3.6), at.clone()(9.5, 7.0), at.clone()(2.0, 10.4), at.clone()(4.0, 16.6), at.clone()(10.0, 16.6), at.clone()(17.4, 16.0), at.clone()(18.0, 9.0), at.clone()(18.0, 6.0), at.clone()(17.2, 3.6)]);
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(geometry.clone()));
    dc.push_clip(&(geometry.clone()));
    let mut center: Point = at.clone()((10.8 - ((art.look_x * ((side) as f64)) * 0.8)), (9.6 + (art.look_y * 0.6)));
    let mut point: Point = at.clone()((7.2 - ((art.look_x * ((side) as f64)) * 0.8)), 9.6);
    dc.draw_ellipse(Some(&(domiia::BLACK.clone())), None, center, (((point.x - center.x)) as f64).abs(), 5.2);
    dc.pop();
    dc.draw_geometry(None, Some(&(pen.clone())), &(geometry.clone()));
}

