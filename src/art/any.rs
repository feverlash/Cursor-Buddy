#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub const R: f64 = 29.5;
pub static CAPE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFFCEB".to_string()));
pub static SKIN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FDE9EC".to_string()));
pub static HAIR: LazyLock<Brush> = LazyLock::new(|| wolf::b("#231F20".to_string()));
pub static LIPS: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F29BB4".to_string()));
pub static WING_BLUE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#B4E6F0".to_string()));
pub static WING_PINK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F6CFE8".to_string()));
pub static MAGENTA: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E0489C".to_string()));
pub static ORANGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F47B4A".to_string()));
pub static CLIP_PINK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EE72B8".to_string()));
pub static YELLOW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F5E663".to_string()));
pub static CREAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFF3B8".to_string()));
pub static BLUSH: LazyLock<Brush> = LazyLock::new(|| any::soft(Color::from_rgb((245) as u8, (150) as u8, (185) as u8), ((190) as u8)));
pub static EAR_BLUSH: LazyLock<Brush> = LazyLock::new(|| any::soft(Color::from_rgb((240) as u8, (160) as u8, (190) as u8), ((170) as u8)));
pub static SOCK: LazyLock<Vec<Brush>> = LazyLock::new(|| vec![wolf::b("#FA9A72".to_string()), wolf::b("#E9A9DA".to_string())]);
pub static TOE: LazyLock<Vec<Brush>> = LazyLock::new(|| vec![wolf::b("#F27C50".to_string()), wolf::b("#CF86C6".to_string())]);
pub static FLOWERS: LazyLock<Vec<Brush>> = LazyLock::new(|| vec![wolf::b("#F5A94E".to_string()), wolf::b("#8CCB7E".to_string()), wolf::b("#8E7BD0".to_string()), wolf::b("#5E8FDC".to_string())]);

pub fn init(art: &mut Art) {
    art.shout = "ANY!".to_string();
    art.head_room = 7.0;
    art.face_you = 0.8;
    art.glance = 0.0;
    art.shrink = 0.84;
    art.push_reach = (36.0 * art.shrink);
    art.paw_height = (26.0 * art.shrink);
    art.impact_at *= art.shrink;
}

pub fn soft(mut c: Color, mut strength: u8) -> Brush {
    let mut radial_gradient_brush: Brush = Brush::radial(Color::from_argb((strength) as u8, (c.r) as u8, (c.g) as u8, (c.b) as u8), Color::from_argb((0) as u8, (c.r) as u8, (c.g) as u8, (c.b) as u8), &[]);
    ();
    return radial_gradient_brush.clone();
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    if (!(moving) && (((yaw_target) as f64).sin() > 0.9)) {
        yaw_target = (std::f64::consts::PI / 2.0);
    }
    wolf::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.any_clock = now;
    let mut flag: bool = ((act == Act::None) && !(moving));
    let mut num: f64 = ((if ((act == Act::Roll)) { 1.0 } else { ((if ((flag && (rest == 3))) { 0.8 } else { ((if ((flag && (rest == 2))) { 0.3 } else { 0.0 })) })) }));
    art.any_fold += (((num - art.any_fold)) * ((1.0 - (((((0.0 - dt)) * ((if ((act == Act::Roll)) { 20.0 } else { 5.0 })))) as f64).exp())));
    let mut num2: f64 = ((if ((((moving && run)) || (act == Act::Purr))) { 1.0 } else { ((if moving { 0.5 } else { 0.0 })) }));
    art.any_flutter += (((num2 - art.any_flutter)) * ((1.0 - (((((0.0 - dt)) * 8.0)) as f64).exp())));
}

pub fn body(art: &mut Art) -> Vec<f64> {
    let mut array: Vec<f64> = art.pose.clone();
    array[(1) as usize] = ((-(9.0)) as f64).min(((art.pose.clone()[(1) as usize].clone() * 0.78)) as f64);
    array[(2) as usize] = (art.pose.clone()[(0) as usize].clone() + (((art.pose.clone()[(2) as usize].clone() - art.pose.clone()[(0) as usize].clone())) * 0.8));
    array[(3) as usize] = (array.clone()[(1) as usize].clone() + (((art.pose.clone()[(3) as usize].clone() - art.pose.clone()[(1) as usize].clone())) * 0.9));
    array[(4) as usize] = (array.clone()[(2) as usize].clone() + (((art.pose.clone()[(4) as usize].clone() - art.pose.clone()[(2) as usize].clone())) * 1.1));
    array[(5) as usize] = ((-(25.0)) as f64).min(((array.clone()[(3) as usize].clone() + (((art.pose.clone()[(5) as usize].clone() - art.pose.clone()[(3) as usize].clone())) * 2.0))) as f64);
    array[(6) as usize] *= 0.8;
    array[(8) as usize] *= 0.8;
    array[(17) as usize] = (art.pose.clone()[(17) as usize].clone() * 1.5);
    return array.clone();
}

pub fn build(art: &mut Art) {
    art.any_b = art.v_body();
    art.any_ax = (art.any_b.clone()[(4) as usize].clone() - art.any_b.clone()[(0) as usize].clone());
    art.any_ay = (art.any_b.clone()[(5) as usize].clone() - art.any_b.clone()[(1) as usize].clone());
    art.any_length = ((1.0) as f64).max((((((art.any_ax * art.any_ax) + (art.any_ay * art.any_ay))) as f64).sqrt()) as f64);
    art.any_ax /= art.any_length;
    art.any_ay /= art.any_length;
    any::add_wings(art);
    any::add_legs(art);
    any::add_cape(art);
    any::add_arms(art);
}

pub fn at(art: &mut Art, mut up: f64, mut front: f64, mut side: f64, mut flat: f64) -> Point {
    return { let _ha1 = ((art.any_b.clone()[(0) as usize].clone() + (art.any_ax * up)) - (art.any_ay * front)); let _ha2 = ((art.any_b.clone()[(1) as usize].clone() + (art.any_ay * up)) + (art.any_ax * front)); cat::see(art, _ha1, _ha2, side, flat) };
}

pub fn n(art: &mut Art, mut x: f64, mut y: f64, mut z: f64) -> Point {
    let mut num: f64 = ((x * art.tilt_cos) - (y * art.tilt_sin));
    return { let _ha3 = ((art.q.clone()[(4) as usize].clone() + (num * art.head_cos)) - (z * art.head_sin)); let _ha4 = (art.q.clone()[(5) as usize].clone() + (((((y * art.tilt_cos) + ((x * art.tilt_sin) * 0.8)) + (z * art.roll_sin))) * 0.94)); cat::p(_ha3, _ha4) };
}

pub fn face_turn(art: &mut Art, mut z: f64) -> f64 {
    return (((((-(1.0)) as f64).max((((1.0) as f64).min(((z / 29.5)) as f64)) as f64)) as f64).asin() + ieee_remainder((((art.yaw + art.head_turn) - (std::f64::consts::PI / 2.0))) as f64, ((std::f64::consts::PI * 2.0)) as f64));
}

pub fn shows(art: &mut Art, mut z: f64) -> bool {
    return (((any::face_turn(art, z)) as f64).cos() > 0.12);
}

pub fn on(art: &mut Art, mut z: f64, mut y: f64) -> Point {
    let mut val: f64 = any::face_turn(art, z);
    val = (((-(std::f64::consts::PI) / 2.0)) as f64).max(((((std::f64::consts::PI / 2.0)) as f64).min((val) as f64)) as f64);
    return { let _ha5 = (art.q.clone()[(4) as usize].clone() - (29.5 * ((val) as f64).sin())); let _ha6 = (art.q.clone()[(5) as usize].clone() + (((((y * art.tilt_cos) + (22.0 * art.tilt_sin)) + (z * art.roll_sin))) * 0.94)); cat::p(_ha5, _ha6) };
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

pub fn add_cape(art: &mut Art) {
    let mut num: f64 = (24.0 + (9.5 * ((0.0) as f64).max(((0.0 - art.any_ay)) as f64)));
    let mut list: Vec<Point> = Vec::new();
    let mut list2: Vec<Geometry> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i < 40) {
            let mut num2: f64 = ((((i) as f64) * std::f64::consts::PI) / 20.0);
            list.push({ let _ha7 = (art.q.clone()[(4) as usize].clone() + (28.5 * ((num2) as f64).cos())); let _ha8 = (art.q.clone()[(5) as usize].clone() + (23.5 * ((num2) as f64).sin())); cat::p(_ha7, _ha8) });
            let mut point: Point = any::at(art, 0.0, (num * ((num2) as f64).cos()), (num * ((num2) as f64).sin()), 0.5);
            list.push(cat::p(point.x, ((point.y) as f64).min((0.0) as f64)));
            if ((i % 4) == 0) {
                let mut point2: Point = any::at(art, 1.5, (((num - 5.0)) * ((num2) as f64).cos()), (((num - 5.0)) * ((num2) as f64).sin()), 0.5);
                list2.push(Geometry::ellipse(cat::p(point2.x, ((point2.y) as f64).min((-(4.0)) as f64)), 6.6, 6.4));
            }
            { let _o = i; i += 1; _o };
        }
    }
    list2.push(any::hull(list.clone()));
    let mut tips: Vec<Point> = vec![Point::default(); (2) as usize];
    {
        let mut j: i32 = 0;
        while (j < 2) {
            let mut num3: i32 = ((if ((j != 0)) { 1 } else { (-(1)) }));
            let mut num4: f64 = ((art.any_fold) as f64).max(((((-(0.3)) as f64).max((((1.0) as f64).min((art.ear.clone()[(j) as usize].clone()) as f64)) as f64) * 0.7)) as f64);
            let mut a: Point = any::n(art, -(1.0), -(13.0), (((num3) as f64) * 17.5));
            let mut a2: Point = any::n(art, (-(1.0) - (5.0 * num4)), (-(24.0) + (2.0 * num4)), (((num3) as f64) * 18.8));
            let _ri9 = (j) as usize;
            tips[_ri9] = any::n(art, (-(1.0) - (21.0 * num4)), (-(33.5) + (15.0 * num4)), (((num3) as f64) * ((20.0 + (2.0 * num4)))));
            list2.push(wolf::cone(a, 7.4, a2, 7.4));
            list2.push(wolf::cone(a2, 7.4, tips.clone()[(j) as usize].clone(), 7.6));
            { let _o = j; j += 1; _o };
        }
    }
    let mut outline: Geometry = wolf::group(&(list2.clone()));
    { let _ha10 = Some({ let mut tips = tips.clone(); let mut outline = outline.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    let mut array: Vec<Point> = tips.clone();
    {
        let mut k: i32 = 0;
        while (k < (array.clone().len() as i32)) {
            let mut point3: Point = array.clone()[(k) as usize].clone();
            dc.draw_ellipse(Some(&(any::EAR_BLUSH.clone())), None, cat::p(point3.x, (point3.y + 0.6)), 6.8, 6.8);
            { let _o = k; k += 1; _o };
        }
    }
    dc.push_clip(&(outline.clone()));
    any::emblem(_art, dc);
    any::face_fn(_art, dc);
    dc.pop();
    }) as MoreFn }); wolf::add(art, 0.0, Some(any::CAPE.clone()), _ha10, &(list2.clone())) };
}

pub fn emblem(art: &mut Art, dc: &mut DrawingContext) {
    if !(((wolf::near(art, ((-(0.66)) as f64).cos(), ((-(0.66)) as f64).sin()) < 0.25))) {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {
        let mut num: f64 = (-(0.66) - (u / 32.0));
        return { let mut _sc = _snap.clone_proj(); any::at(&mut _sc, (7.5 - v), (31.5 * ((num) as f64).cos()), (31.5 * ((num) as f64).sin()), 0.5) };
        }) };
        dc.draw_geometry(None, Some(&(cat::line(any::ORANGE.clone(), 1.2))), &(wolf::bent(false, &[func.clone()(0.0, -(1.0)), func.clone()(-(1.5), -(6.5)), func.clone()(-(4.2), -(4.6)), func.clone()(-(5.5), -(2.5)), func.clone()(-(3.0), -(2.0)), func.clone()(-(7.5), -(1.0)), func.clone()(-(5.0), 2.2), func.clone()(-(3.0), 3.6), func.clone()(-(1.4), 1.0)])));
        dc.draw_geometry(None, Some(&(cat::line(any::MAGENTA.clone(), 1.2))), &(wolf::bent(false, &[func.clone()(2.2, -(5.5)), func.clone()(0.8, 0.0), func.clone()(-(3.0), 5.2)])));
        dc.draw_geometry(None, Some(&(cat::line(any::MAGENTA.clone(), 1.2))), &(wolf::bent(false, &[func.clone()(1.4, -(1.0)), func.clone()(5.0, -(4.5)), func.clone()(5.6, -(1.4)), func.clone()(5.6, 0.6), func.clone()(2.8, 1.0), func.clone()(6.5, 2.0), func.clone()(4.2, 4.4), func.clone()(1.8, 5.6), func.clone()(0.6, 3.0)])));
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    if (art.head_sin < -(0.5)) {
        return;
    }
    let mut array: Vec<Point> = vec![Point::default(); (48) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = (((((i) as f64) * std::f64::consts::PI) * 2.0) / (((array.clone().len() as i32)) as f64));
            let mut value: f64 = ((num) as f64).cos();
            let mut num2: f64 = ((num) as f64).sin();
            let _ri11 = (i) as usize;
            array[_ri11] = any::on(art, ((27.0 * ((((value) as f64).signum() as i32) as f64)) * ((((value) as f64).abs()) as f64).powf((0.8) as f64)), (2.0 + ((if ((num2 < 0.0)) { ((22.0 * num2)) } else { ((18.0 * ((num2) as f64).powf((0.8) as f64))) }))));
            { let _o = i; i += 1; _o };
        }
    }
    dc.draw_geometry(Some(&(any::HAIR.clone())), None, &(wolf::poly(true, &(array.clone()))));
    dc.draw_geometry(Some(&(any::SKIN.clone())), None, &(wolf::bent(true, &[any::on(art, -(18.4), 9.0), any::on(art, -(14.0), 4.5), any::on(art, -(8.6), -(0.8)), any::on(art, -(6.0), 4.0), any::on(art, -(3.2), 7.4), any::on(art, -(2.4), 6.6), any::on(art, -(2.0), 5.2), any::on(art, -(1.2), 8.0), any::on(art, 0.0, 10.2), any::on(art, 1.8, 8.0), any::on(art, 3.0, 5.2), any::on(art, 5.8, 2.6), any::on(art, 8.6, -(0.8)), any::on(art, 14.0, 4.5), any::on(art, 18.4, 9.0), any::on(art, 21.0, 20.5), any::on(art, 9.0, 21.6), any::on(art, 0.0, 22.8), any::on(art, -(9.0), 21.6), any::on(art, -(21.0), 20.5), any::on(art, -(18.4), 9.0)])));
    {
        let mut j: i32 = -(1);
        while (j <= 1) {
            let mut z: f64 = (((j) as f64) * 13.2);
            if any::shows(art, z) {
                dc.draw_ellipse(Some(&(any::BLUSH.clone())), None, any::on(art, z, 15.6), (5.0 * ((0.35) as f64).max((((any::face_turn(art, z)) as f64).cos()) as f64)), 4.6);
            }
            if any::shows(art, (((j) as f64) * 9.4)) {
                any::eye_fn(art, dc, j);
            }
            j += 2;
        }
    }
    if any::shows(art, 0.0) {
        let mut center: Point = any::on(art, 0.0, 14.6);
        let mut num3: f64 = ((0.35) as f64).max((art.head_sin) as f64);
        if (art.mouth > 0.05) {
            dc.draw_ellipse(Some(&(any::HAIR.clone())), None, cat::p(center.x, (center.y + 1.0)), (((1.4 + (1.9 * art.mouth))) * num3), (0.8 + (2.6 * art.mouth)));
            dc.draw_ellipse(Some(&(any::LIPS.clone())), None, cat::p(center.x, ((center.y + 1.0) + (1.1 * art.mouth))), (((0.8 + (1.2 * art.mouth))) * num3), (1.4 * art.mouth));
        } else {
            dc.draw_ellipse(Some(&(any::LIPS.clone())), None, center, (1.5 * num3), 0.9);
        }
    }
    any::hair_clip(art, dc, any::ORANGE.clone(), -(9.4), -(10.4), -(13.6), -(17.0));
    any::hair_clip(art, dc, any::CLIP_PINK.clone(), -(15.6), -(8.6), -(19.8), -(15.0));
}

pub fn hair_clip(art: &mut Art, dc: &mut DrawingContext, mut brush: Brush, mut z0: f64, mut y0: f64, mut z1: f64, mut y1: f64) {
    let mut num: f64 = ((any::face_turn(art, (((z0 + z1)) / 2.0))) as f64).cos();
    if (num > 0.12) {
        dc.draw_line(&(cat::line(brush.clone(), (1.6 + (2.6 * ((1.0) as f64).min(((num * 1.4)) as f64))))), any::on(art, z0, y0), any::on(art, z1, y1));
    }
}

pub fn eye_fn(art: &mut Art, dc: &mut DrawingContext, mut side: i32) {
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); let mut _snap = art.clone_proj(); Rc::new(move |z: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); any::on(&mut _sc, (z * ((side) as f64)), y) }}) };
    if art.swirl {
        let mut array: Vec<Point> = vec![Point::default(); (24) as usize];
        {
            let mut num: i32 = 0;
            while (num < (array.clone().len() as i32)) {
                let _ri12 = (num) as usize;
                array[_ri12] = func.clone()((9.4 + (((((((num) as f64) * 0.55)) as f64).cos() * ((num) as f64)) * 0.17)), (12.4 + (((((((num) as f64) * 0.55)) as f64).sin() * ((num) as f64)) * 0.17)));
                { let _o = num; num += 1; _o };
            }
        }
        dc.draw_geometry(None, Some(&(cat::line(any::HAIR.clone(), 1.1))), &(wolf::poly(false, &(array.clone()))));
    } else if art.closed {
        let mut num2: f64 = ((if art.happy { (-(3.6)) } else { 3.0 }));
        dc.draw_geometry(None, Some(&(cat::line(any::HAIR.clone(), 1.4))), &(wolf::bent(false, &[func.clone()(12.2, 12.4), func.clone()(9.4, (12.4 + num2)), func.clone()(6.6, 12.4)])));
    } else {
        dc.draw_ellipse(Some(&(any::HAIR.clone())), None, func.clone()((9.4 - ((art.look_x * ((side) as f64)) * 0.7)), (12.4 + (art.look_y * 0.6))), (2.1 * ((0.4) as f64).max((((any::face_turn(art, (((side) as f64) * 9.4))) as f64).cos()) as f64)), 2.2);
    }
}

pub fn add_arms(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = ((if ((i != 0)) { 1 } else { (-(1)) }));
            let mut num2: f64 = (art.pose.clone()[((10 + (i * 3))) as usize].clone() - art.pose.clone()[(2) as usize].clone());
            let mut num3: f64 = ((art.pose.clone()[((11 + (i * 3))) as usize].clone() - art.pose.clone()[(3) as usize].clone()) - 2.5);
            let mut num4: f64 = (art.pose.clone()[((12 + (i * 3))) as usize].clone() - 14.0);
            let mut num5: f64 = ((1.0) as f64).min(((((13.0 + (0.9 * ((0.0) as f64).max(((num2 - 12.0)) as f64)))) / ((1E-06) as f64).max(((((((num2 * num2) + (num3 * num3)) + (num4 * num4))) as f64).sqrt()) as f64))) as f64);
            let mut num6: f64 = ((9.0 * ((0.0) as f64).max(((0.0 - art.any_ay)) as f64)) * ((0.0) as f64).max(((0.0 - art.any_ay)) as f64));
            let mut num7: f64 = ((art.any_b.clone()[(2) as usize].clone() + 9.0) + (art.any_ax * num6));
            let mut num8: f64 = (art.any_b.clone()[(3) as usize].clone() + (art.any_ay * num6));
            let mut num9: f64 = (((num * 22)) as f64);
            let mut num10: f64 = (num7 + (num2 * num5));
            let mut y: f64 = ((-(5.0)) as f64).min(((num8 + (num3 * num5))) as f64);
            let mut num11: f64 = (num9 + ((((num) as f64) * num4) * num5));
            let mut a: Point = cat::see(art, num7, num8, num9, 0.5);
            let mut hand: Point = cat::see(art, num10, y, num11, 0.5);
            let mut arm: Geometry = wolf::cone(a, 5.4, hand, 6.4);
            { let _ha13 = wolf::near(art, (((num7 + num10)) / 2.0), (((num9 + num11)) / 2.0)); let _ha14 = Some({ let mut hand = hand.clone(); let mut arm = arm.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.push_clip(&(arm.clone()));
            dc.draw_ellipse(Some(&(any::YELLOW.clone())), None, cat::p(hand.x, (hand.y + 6.2)), 2.6, 2.0);
            dc.pop();
            }) as MoreFn }); wolf::add(art, _ha13, Some(any::SKIN.clone()), _ha14, &[arm.clone()]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_legs(art: &mut Art) {
    let mut across: Vector = Vector::default();
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut n: i32 = i;
            let mut z: f64 = (((((if ((i != 0)) { 1 } else { (-(1)) }))) as f64) * art.any_b.clone()[(17) as usize].clone());
            let mut num: f64 = art.any_b.clone()[((6 + (i * 2))) as usize].clone();
            let mut point: Point = { let _ha15 = art.any_b.clone()[(0) as usize].clone(); let _ha16 = (art.any_b.clone()[(1) as usize].clone() + 1.0); cat::see(art, _ha15, _ha16, z, 0.6) };
            let mut foot: Point = { let _ha17 = (art.any_b.clone()[((7 + (i * 2))) as usize].clone() - 5.4); cat::see(art, num, _ha17, z, 0.6) };
            let mut toe: Point = { let _ha18 = (art.any_b.clone()[((7 + (i * 2))) as usize].clone() - 5.0); cat::see(art, (num + 3.0), _ha18, z, 0.6) };
            let mut leg: Geometry = wolf::group(&[wolf::cone(point, 5.4, foot, 5.4), wolf::cone(foot, 5.4, toe, 5.0)]);
            let mut up: Vector = (point - foot);
            up = ((if ((up.length() < 1.0)) { Vector::new(0.0, -(1.0)) } else { ((up / up.length())) }));
            across = Vector::new((0.0 - up.y), up.x);
            let mut num2: f64 = { let _ha19 = (((num + art.any_b.clone()[(0) as usize].clone())) / 2.0); wolf::near(art, _ha19, z) };
            { let _ha20 = (if ((art.pose.clone()[(1) as usize].clone() < -(20.0))) { (((num2 * 0.05) - 2.0)) } else { ((num2 - 1.0)) }); let _ha21 = Some({ let mut across = across.clone(); let mut n = n.clone(); let mut foot = foot.clone(); let mut toe = toe.clone(); let mut leg = leg.clone(); let mut up = up.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.push_clip(&(leg.clone()));
            let mut point2: Point = (foot + (up * 4.6));
            dc.draw_geometry(Some(&(any::SOCK.clone()[(n) as usize].clone())), None, &(wolf::poly(true, &[(point2 - (across * 9.0)), (point2 + (across * 9.0)), ((point2 + (across * 12.0)) - (up * 20.0)), ((point2 - (across * 12.0)) - (up * 20.0))])));
            {
                let mut j: i32 = -(2);
                while (j <= 2) {
                    dc.draw_line(&(cat::line(any::TOE.clone()[(n) as usize].clone(), 0.6)), (point2 + (across * ((((j) as f64) * 2.1)))), ((point2 + (across * ((((j) as f64) * 2.1)))) - (up * 2.4)));
                    { let _o = j; j += 1; _o };
                }
            }
            dc.draw_ellipse(Some(&(any::TOE.clone()[(n) as usize].clone())), None, cat::p(toe.x, (toe.y + 3.6)), 5.0, 4.6);
            if (wolf::near(_art, 1.0, 0.0) > 0.2) {
                dc.draw_ellipse(Some(&(any::LIPS.clone())), None, (foot + (up * 7.4)), 2.2, 0.8);
            }
            dc.pop();
            }) as MoreFn }); wolf::add(art, _ha20, Some(any::SKIN.clone()), _ha21, &[leg.clone()]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_wings(art: &mut Art) {
    let mut num: f64 = (((0.22 + (0.1 * (((art.any_clock * 2.4)) as f64).sin())) + (art.any_flutter * ((0.3 + (0.38 * (((art.any_clock * 19.0)) as f64).sin()))))) + (0.8 * art.any_fold));
    let mut ca: f64 = ((num) as f64).cos();
    let mut sa: f64 = ((num) as f64).sin();
    let mut size: f64 = (1.0 - (0.3 * art.any_fold));
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut ca = ca.clone(); let mut sa = sa.clone(); let mut size = size.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); any::at(&mut _sc, ((_snap.any_length * 0.5) - (v * size)), (-(25.0) - ((((u) as f64).abs() * sa) * size)), ((u * ca) * size), 0.15) }}) };
    {
        let mut num2: i32 = 0;
        while (num2 < 2) {
            let mut n: i32 = num2;
            let mut side: f64 = ((((if ((num2 != 0)) { 1 } else { (-(1)) }))) as f64);
            let mut func: Rc<dyn Fn(f64, f64, f64) -> Geometry> = { let mut at = at.clone(); let mut side = side.clone(); Rc::new(move |k: f64, u0: f64, v0: f64| {
            let mut func3: Rc<dyn Fn(f64, f64) -> Point> = { let mut at = at.clone(); let mut side = side.clone(); let mut k = k.clone(); let mut u0 = u0.clone(); let mut v0 = v0.clone(); Rc::new(move |num3: f64, num4: f64| {at.clone()((side * ((u0 + (((num3 - u0)) * k)))), (v0 + (((num4 - v0)) * k)))}) };
            return wolf::bent(true, &[func3.clone()(0.0, -(4.0)), func3.clone()(13.0, -(35.0)), func3.clone()(32.0, -(35.0)), func3.clone()(47.0, -(34.0)), func3.clone()(47.0, -(18.0)), func3.clone()(46.0, -(1.0)), func3.clone()(26.0, 2.0), func3.clone()(10.0, 4.0), func3.clone()(0.0, 3.0)]);
            }) };
            let mut func2: Rc<dyn Fn(f64, f64, f64) -> Geometry> = { let mut at = at.clone(); let mut side = side.clone(); Rc::new(move |k: f64, u0: f64, v0: f64| {
            let mut func3: Rc<dyn Fn(f64, f64) -> Point> = { let mut at = at.clone(); let mut side = side.clone(); let mut k = k.clone(); let mut u0 = u0.clone(); let mut v0 = v0.clone(); Rc::new(move |num3: f64, num4: f64| {at.clone()((side * ((u0 + (((num3 - u0)) * k)))), (v0 + (((num4 - v0)) * k)))}) };
            return wolf::bent(true, &[func3.clone()(0.0, -(1.0)), func3.clone()(24.0, 0.0), func3.clone()(36.0, 11.0), func3.clone()(52.0, 25.0), func3.clone()(42.0, 26.0), func3.clone()(18.0, 28.0), func3.clone()(5.0, 13.0), func3.clone()(0.0, 8.0), func3.clone()(0.0, -(1.0))]);
            }) };
            let mut pink_upper: Geometry = func.clone()(0.74, 6.0, -(3.0));
            let mut pink_lower: Geometry = func2.clone()(0.7, 5.0, 5.0);
            { let _ha22 = wolf::near(art, -(22.0), (side * 14.0)); let _ha23 = Some({ let mut at = at.clone(); let mut n = n.clone(); let mut side = side.clone(); let mut pink_upper = pink_upper.clone(); let mut pink_lower = pink_lower.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.draw_geometry(Some(&(any::WING_PINK.clone())), None, &(pink_upper.clone()));
            dc.draw_geometry(Some(&(any::WING_PINK.clone())), None, &(pink_lower.clone()));
            if (_art.sin < 0.1) {
                any::flower(_art, dc, any::FLOWERS.clone()[(n) as usize].clone(), at.clone()((side * 36.0), -(26.0)), 3.4);
                any::flower(_art, dc, any::FLOWERS.clone()[((2 + n)) as usize].clone(), at.clone()((side * 36.5), 18.5), 3.2);
            }
            }) as MoreFn }); wolf::add(art, _ha22, Some(any::WING_BLUE.clone()), _ha23, &[func.clone()(1.0, 0.0, 0.0), func2.clone()(1.0, 0.0, 0.0)]) };
            { let _o = num2; num2 += 1; _o };
        }
    }
    if (art.sin < -(0.25)) {
        { let _ha24 = (wolf::near(art, -(28.0), 0.0) + (15.0 * ((art.cos) as f64).abs())); let _ha25 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        let mut pen: Pen = cat::line(any::CREAM.clone(), 1.5);
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(-(10.5), 4.0), at.clone()(-(7.2), -(7.0)), at.clone()(-(4.2), 4.0)])));
        dc.draw_line(&(pen.clone()), at.clone()(-(9.2), 0.6), at.clone()(-(5.0), 0.0));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(-(1.8), 4.0), at.clone()(-(1.6), -(4.0)), at.clone()(2.2, 4.0), at.clone()(2.6, -(4.0))])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::bent(false, &[at.clone()(5.2, -(5.0)), at.clone()(5.0, 0.5), at.clone()(7.8, 0.4), at.clone()(11.6, 0.0), at.clone()(11.0, -(5.0)), at.clone()(9.4, -(8.6)), at.clone()(8.0, -(4.0)), at.clone()(7.8, 0.0), at.clone()(7.8, 7.0)])));
        }) as MoreFn }); wolf::add(art, _ha24, Some(any::MAGENTA.clone()), _ha25, &[wolf::bent(true, &[at.clone()(0.0, -(5.0)), at.clone()(3.0, -(13.0)), at.clone()(9.0, -(12.5)), at.clone()(16.0, -(11.0)), at.clone()(14.0, -(3.0)), at.clone()(13.0, 0.0), at.clone()(10.0, 1.0), at.clone()(14.0, 4.0), at.clone()(11.0, 8.5), at.clone()(5.0, 12.5), at.clone()(0.0, 5.5), at.clone()(-(5.0), 12.5), at.clone()(-(11.0), 8.5), at.clone()(-(14.0), 4.0), at.clone()(-(10.0), 1.0), at.clone()(-(13.0), 0.0), at.clone()(-(14.0), -(3.0)), at.clone()(-(16.0), -(11.0)), at.clone()(-(9.0), -(12.5)), at.clone()(-(3.0), -(13.0)), at.clone()(0.0, -(5.0))])]) };
    }
}

pub fn flower(art: &mut Art, dc: &mut DrawingContext, mut brush: Brush, mut c: Point, mut r: f64) {
    let mut num: f64 = ((0.3) as f64).max((((art.sin) as f64).abs()) as f64);
    {
        let mut i: i32 = 0;
        while (i < 5) {
            let mut num2: f64 = (((((i) as f64) * std::f64::consts::PI) * 0.4) - (std::f64::consts::PI / 2.0));
            dc.draw_ellipse(Some(&(brush.clone())), None, cat::p((c.x + (((((num2) as f64).cos() * r) * 0.62) * num)), (c.y + ((((num2) as f64).sin() * r) * 0.62))), ((r * 0.5) * num), (r * 0.5));
            { let _o = i; i += 1; _o };
        }
    }
    dc.draw_ellipse(Some(&(any::CREAM.clone())), None, c, ((r * 0.3) * num), (r * 0.3));
}

