#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static ORANGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#DD6924".to_string()));
pub static EDGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A92F26".to_string()));
pub static WINE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#5E0F13".to_string()));
pub static SCARF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6B1014".to_string()));
pub static TAILS: LazyLock<Brush> = LazyLock::new(|| wolf::b("#821A1D".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A81F24".to_string()));
pub static CREAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EFECE8".to_string()));
pub static SUIT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#4C4844".to_string()));
pub static SEAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#262525".to_string()));
pub static PAW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#282727".to_string()));
pub static STRIP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A9A8A9".to_string()));
pub static PAD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E4E2E2".to_string()));
pub static GLOW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F2A03A".to_string()));
pub static OUTER: LazyLock<Vec<f64>> = LazyLock::new(|| vec![232.0, 320.0, 198.0, 334.0, 160.0, 392.0, 122.0, 475.0, 92.0, 560.0, 72.0, 630.0, 65.0, 692.0, 78.0, 738.0, 114.0, 756.0, 156.0, 742.0, 194.0, 700.0]);
pub static HANGING: LazyLock<Vec<f64>> = LazyLock::new(|| vec![218.0, 650.0, 226.0, 596.0, 204.0, 545.0, 193.0, 490.0, 200.0, 436.0, 226.0, 396.0, 274.0, 367.0, 262.0, 332.0]);
pub static WHOLE: LazyLock<Vec<f64>> = LazyLock::new(|| vec![238.0, 650.0, 270.0, 592.0, 292.0, 530.0, 304.0, 468.0, 306.0, 410.0, 300.0, 372.0, 290.0, 346.0, 262.0, 326.0]);

pub fn init(art: &mut Art) {
    art.shout = "LUME!".to_string();
    buddy::measure(art, 0.16, 0.86, 380.0, 470.0, 863.0, 752.0);
    buddy::stand_square(art);
    art.head_room = 6.0;
    art.round = 31.0;
    art.head_low = 24.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 339.0, 60.0, 343.0, 118.0, 360.0, 160.0, 396.0, 183.0, 445.0, 189.0, 490.0, 182.0, 535.0, 160.0, 568.0, 115.0, 590.0, 55.0, 599.0, 0.0, 600.0])));
    art.bump = 3.0;
    art.bump_y = 530.0;
    art.bump_r = 9.0;
    buddy::rings(art, &[752.0, 112.0, 738.0, 122.0, 700.0, 117.0, 650.0, 106.0, 600.0, 88.0]);
    buddy::legs(art, 56.0, 50.0, 48.0);
    buddy::arms(art, 292.0, 655.0, 226.0, 690.0, 34.0, 17.0);
    art.bd_skin = lume::ORANGE.clone();
    { let _av = lume::SUIT.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.lume_hug += (((((if ((act == Act::Purr)) { 1.0 } else { 0.0 })) - art.lume_hug)) * ((1.0 - (((((0.0 - dt)) * 7.0)) as f64).exp())));
    art.lume_tuck += (((((if ((act == Act::Roll)) { 1.0 } else { 0.0 })) - art.lume_tuck)) * ((1.0 - (((((0.0 - dt)) * 16.0)) as f64).exp())));
    art.lume_claw = ((if ((((act == Act::LeftPaw) || (act == Act::RightPaw)) || (act == Act::BothPaws))) { art.impact } else { 0.0 }));
}

pub fn add_behind(art: &mut Art) {
    let mut num: f64 = ((art.pose.clone()[(16) as usize].clone() * std::f64::consts::PI) / 180.0);
    let mut turn: f64 = ((1.15 * buddy::aside(art)) + ((0.35 * art.bd_go) * (((art.bd_clock * 10.0)) as f64).sin()));
    let mut lift: f64 = ((num * 0.5) + (0.3 * art.bd_go));
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut turn = turn.clone(); let mut lift = lift.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
    let mut num2: f64 = (((283.0 - x)) * 0.19);
    let mut num3: f64 = (((838.0 - y)) * 0.2);
    let mut num4: f64 = ((num2 * ((lift) as f64).cos()) - (num3 * ((lift) as f64).sin()));
    let mut num5: f64 = ((num2 * ((lift) as f64).sin()) + (num3 * ((lift) as f64).cos()));
    return { let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.bd_b.clone()[(0) as usize].clone() - 9.0) - (num4 * ((turn) as f64).cos())), ((-(2.0)) as f64).min((((_snap.bd_b.clone()[(1) as usize].clone() + 13.0) - num5)) as f64), ((num4 * ((turn) as f64).sin()) + (4.0 * { let mut _sc = _snap.clone_proj(); buddy::aside(&mut _sc) })), 0.3) };
    }) };
    let mut tail: Geometry = buddy::shape(at.clone(), true, &[300.0, 742.0, 262.0, 738.0, 232.0, 752.0, 206.0, 780.0, 206.0, 780.0, 200.0, 782.0, 200.0, 782.0, 200.0, 800.0, 188.0, 822.0, 188.0, 822.0, 204.0, 824.0, 204.0, 824.0, 206.0, 840.0, 232.0, 848.0, 232.0, 848.0, 262.0, 846.0, 300.0, 836.0]);
    { let _ha340 = (wolf::near(art, (-(20.0) * ((turn) as f64).cos()), (20.0 * ((turn) as f64).sin())) - 3.0); let _ha341 = Some({ let mut at = at.clone(); let mut tail = tail.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(tail.clone()));
    dc.draw_geometry(Some(&(lume::ORANGE.clone())), None, &(buddy::shape(at.clone(), true, &[310.0, 730.0, 270.0, 736.0, 246.0, 756.0, 234.0, 782.0, 234.0, 782.0, 222.0, 796.0, 222.0, 812.0, 222.0, 812.0, 236.0, 810.0, 240.0, 828.0, 240.0, 828.0, 262.0, 830.0, 310.0, 850.0])));
    dc.pop();
    }) as MoreFn }); wolf::add(art, _ha340, Some(lume::CREAM.clone()), _ha341, &[tail.clone()]) };
    { let _ha342 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = ((if (((i % 2) == 0)) { buddy::heart(buddy::flat_fn(), x, y, r, (0.25 * ((i) as f64).sin())) } else { buddy::star(buddy::flat_fn(), x, y, r, 0.36, 4) }));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 2) == 0)) { lume::RED.clone() } else { lume::GLOW.clone() }))), None, &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 8, 4.6, _ha342) };
}

pub fn streamer(art: &mut Art, mut side: f64, mut back: f64, mut length: f64, mut wide: f64, mut spread: f64, mut beat: f64) {
    let mut num: f64 = (0.12 + (0.88 * art.bd_go));
    let mut array: Vec<Point> = vec![Point::default(); (11) as usize];
    let mut num2: f64 = (0.0 - back);
    let mut num3: f64 = side;
    let mut num4: f64 = buddy::up(art, 596.0);
    let mut num5: f64 = (length / 10.0);
    let mut num6: f64 = 0.0;
    let mut num7: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num8: f64 = (((i) as f64) / 10.0);
            let mut num9: f64 = (((((art.bd_clock * ((3.0 + (10.0 * art.bd_go)))) - (num8 * 4.0)) + beat)) as f64).sin();
            let _ri343 = (i) as usize;
            array[_ri343] = buddy::at(art, num4, num2, num3, 0.35);
            array[(i) as usize].y = ((array.clone()[(i) as usize].clone().y) as f64).min((-(1.0)) as f64);
            num6 = num2;
            num7 = num3;
            let mut num10: f64 = (((((1.0 - (0.82 * art.bd_go))) * std::f64::consts::PI) / 2.0) - ((spread * ((1.0 - (num8 * 0.4)))) * ((1.0 - art.bd_go))));
            num4 -= (((num5 * ((num10) as f64).sin()) + ((((0.55 * art.bd_go) * num5) * num9) * num8)) - ((0.12 * num) * num9));
            let mut num11: f64 = (num5 * ((num10) as f64).cos());
            num2 -= (num11 * art.bd_go);
            num3 -= ((num11 * ((1.0 - art.bd_go))) - (((((0.25 * num5) * art.bd_go) * num9) * num8) * 0.6));
            { let _o = i; i += 1; _o };
        }
    }
    let mut list: Vec<Point> = Vec::new();
    let mut list2: Vec<Point> = Vec::new();
    {
        let mut j: i32 = 0;
        while (j < (array.clone().len() as i32)) {
            let mut vector: Vector = (array.clone()[((((j + 1)) as i32).min((10) as i32)) as usize].clone() - array.clone()[((((j - 1)) as i32).max((0) as i32)) as usize].clone());
            if (vector.length() < 0.01) {
                vector = Vector::new(0.0, 1.0);
            }
            vector = vector.normalize();
            let mut num12: f64 = (wide * ((0.45 + ((0.55 * ((j) as f64)) / 10.0))));
            let mut vector2: Vector = (Vector::new((0.0 - vector.y), vector.x) * num12);
            list.push((array.clone()[(j) as usize].clone() + vector2));
            list2.insert((0) as usize, (array.clone()[(j) as usize].clone() - vector2));
            if (j == 10) {
                list.push(((array.clone()[(j) as usize].clone() + (vector2 * 0.55)) - (vector * 2.2)));
                list.push(((array.clone()[(j) as usize].clone() + (vector2 * 0.2)) + (vector * 1.2)));
                list.push(((array.clone()[(j) as usize].clone() - (vector2 * 0.15)) - (vector * 1.6)));
                list.push(((array.clone()[(j) as usize].clone() - (vector2 * 0.55)) + (vector * 1.4)));
            }
            { let _o = j; j += 1; _o };
        }
    }
    list.extend(list2.clone());
    let mut num13: f64 = wolf::near(art, (((num6 - back)) / 2.0), (((num7 + side)) / 2.0));
    wolf::add(art, (if ((num13 > -(2.0))) { 9.0 } else { ((-(1.5)) as f64).min(((num13 * 0.2)) as f64) }), Some(lume::TAILS.clone()), None, &[wolf::poly(true, &(list.clone()))]);
}

pub fn add_extras(art: &mut Art) {
    { let _ha344 = (34.0 + (18.0 * art.bd_go)); lume::streamer(art, -(14.0), 4.0, _ha344, 4.6, 0.62, 0.0) };
    { let _ha345 = (37.0 + (9.0 * art.bd_go)); lume::streamer(art, -(13.0), 6.0, _ha345, 4.0, 0.12, 1.3) };
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i < 28) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 14.0);
            let mut num2: f64 = ((num) as f64).sin();
            list.push({ let _ha346 = buddy::up(art, 578.0); buddy::at(art, _ha346, (18.5 * ((num) as f64).cos()), (23.0 * num2), 0.25) });
            list.push({ let _ha347 = buddy::up(art, ((616.0 + (22.0 * num2)) + (8.0 * ((0.0) as f64).max(((1.0 - (2.0 * ((num2) as f64).abs()))) as f64)))); buddy::at(art, _ha347, (18.5 * ((num) as f64).cos()), (23.5 * num2), 0.25) });
            { let _o = i; i += 1; _o };
        }
    }
    wolf::add(art, 10.0, Some(lume::SCARF.clone()), None, &[buddy::hull(list.clone())]);
    {
        let mut j: i32 = 0;
        while (j < 2) {
            let mut left: bool = (j == 0);
            let mut num3: f64 = ((((if left { 158 } else { 602 }))) as f64);
            let mut val: f64 = ((((0.7 * ((-(0.15)) as f64).max((art.ear.clone()[(j) as usize].clone()) as f64)) + (0.06 * ((((art.bd_clock * 2.1) + ((j) as f64))) as f64).sin())) + (art.bd_go * ((0.38 + (0.2 * ((((art.bd_clock * 11.0) + (((j) as f64) * 0.6))) as f64).sin()))))) - (0.34 * art.lume_hug));
            let mut size: f64 = (1.0 - (0.55 * art.lume_tuck));
            let mut d: f64 = ((0.0) as f64).max((((1.0) as f64).min((((((0.0 - { let _ha348 = art.mid_x; buddy::fix(art, _ha348, 352.0, 0.0) }.y) - 6.0)) / ((70.0 * size)))) as f64)) as f64);
            val = ((val) as f64).max(((((d) as f64).acos() - 0.4)) as f64);
            let mut full: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, num3, (((if left { 244 } else { 516 })) as f64), 352.0, 0.0, 0.62, val);
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let mut size = size.clone(); let mut full = full.clone(); Rc::new(move |x: f64, y: f64| {full.clone()(x, (352.0 + (((y - 352.0)) * size)))}) };
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut left = left.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((if left { x } else { ((760.0 - x)) }), y)}) };
            let mut flag: bool = ((((art.mid_x - num3)) * art.head_cos) < (-(0.3) * (((art.mid_x - num3)) as f64).abs()));
            let mut num4: f64 = ((0.0) as f64).max(((art.head_cos * ((if left { 1.0 } else { (-(1.0)) })))) as f64);
            let mut num5: f64 = ((art.lume_tuck) as f64).max((((1.0) as f64).min((((((0.0) as f64).max((val) as f64) * 1.9) + ((0.0) as f64).max((((1.6 * num4) - 0.4)) as f64))) as f64)) as f64);
            let mut array: Vec<f64> = vec![0.0; ((lume::HANGING.clone().len() as i32)) as usize];
            {
                let mut num6: i32 = 0;
                while (num6 < (array.clone().len() as i32)) {
                    array[(num6) as usize] = (lume::HANGING.clone()[(num6) as usize].clone() + (((lume::WHOLE.clone()[(num6) as usize].clone() - lume::HANGING.clone()[(num6) as usize].clone())) * num5));
                    { let _o = num6; num6 += 1; _o };
                }
            }
            let mut array2: Vec<f64> = vec![0.0; (((lume::OUTER.clone().len() as i32) + (array.clone().len() as i32))) as usize];
            for (_ci, &_cv) in lume::OUTER.iter().enumerate() { array2[(0) as usize + _ci] = _cv; };
            for (_ci, &_cv) in array.iter().enumerate() { array2[((lume::OUTER.clone().len() as i32)) as usize + _ci] = _cv; };
            let mut fold: Vec<f64> = vec![0.0; (((array.clone().len() as i32) - 2)) as usize];
            for _ci in 0..((fold.clone().len() as i32)) as usize { fold[_ci] = array[_ci]; };
            let mut shape: Geometry = buddy::shape(at.clone(), true, &(array2.clone()));
            { let _ha349 = Some({ let mut left = left.clone(); let mut side = side.clone(); let mut at = at.clone(); let mut fold = fold.clone(); let mut shape = shape.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.push_clip(&(shape.clone()));
            dc.draw_geometry(Some(&(lume::CREAM.clone())), None, &(buddy::shape(at.clone(), true, &[40.0, 588.0, 40.0, 588.0, 82.0, 582.0, 112.0, 584.0, 128.0, 606.0, 128.0, 606.0, 150.0, 600.0, 176.0, 602.0, 190.0, 624.0, 190.0, 624.0, 208.0, 616.0, 238.0, 612.0, 256.0, 626.0, 256.0, 626.0, 290.0, 610.0, 330.0, 616.0, 330.0, 616.0, 330.0, 780.0, 330.0, 780.0, 40.0, 780.0, 40.0, 780.0])));
            if (_art.head_sin < -(0.2)) {
                dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, lume::EDGE.clone(), 9.0))), &(buddy::shape(at.clone(), false, &(fold.clone()))));
            }
            dc.pop();
            if (_art.head_sin >= -(0.2)) {
                dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, lume::EDGE.clone(), 6.0))), &(buddy::shape(at.clone(), false, &(fold.clone()))));
            }
            if (left && (_art.head_sin > -(0.2))) {
                lume::emblem(_art, dc, at.clone());
            } else if (!(left) && (_art.head_sin > -(0.2))) {
                lume::plaster(_art, dc, side.clone());
            } else if !(left) {
                lume::name(_art, dc, side.clone());
            }
            }) as MoreFn }); wolf::add(art, (if flag { 11.4 } else { 12.6 }), Some(lume::ORANGE.clone()), _ha349, &[shape.clone()]) };
            { let _o = j; j += 1; _o };
        }
    }
    if !(((art.lume_claw > 0.05))) {
        return;
    }
    let mut reach: f64 = (art.impact_at / art.shrink);
    { let _ha350 = Some({ let mut reach = reach.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_opacity(((1.0) as f64).min(((_art.lume_claw * 1.6)) as f64));
    {
        let mut k: i32 = -(1);
        while (k <= 1) {
            let mut num7: f64 = (0.35 + (0.65 * ((_art.cos) as f64).abs()));
            let mut num8: f64 = ((reach * _art.cos) + ((((k) as f64) * 6.5) * num7));
            let mut num9: f64 = (-(26.0) + ((reach * _art.sin) * 0.2));
            let mut num10: f64 = (1.0 - (0.5 * _art.lume_claw));
            let mut point: Point = cat::p((num8 + (7.0 * num7)), (num9 - (15.0 * num10)));
            let mut point2: Point = cat::p((num8 - (6.0 * num7)), (num9 + (13.0 * num10)));
            let mut geometry: Geometry = wolf::bent(true, &[point, cat::p((num8 + (5.0 * num7)), (num9 + 1.0)), point2, cat::p((num8 - (0.5 * num7)), (num9 - 2.0)), point]);
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.2))), &(geometry.clone()));
            dc.draw_geometry(Some(&(lume::RED.clone())), None, &(geometry.clone()));
            { let _o = k; k += 1; _o };
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, 30.0, None, _ha350, &[]) };
}

pub fn emblem(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    dc.draw_geometry(Some(&(lume::STRIP.clone())), None, &(wolf::poly(true, &[at.clone()(136.0, 636.0), at.clone()(146.0, 645.0), at.clone()(115.0, 668.0), at.clone()(136.0, 694.0), at.clone()(130.0, 705.0), at.clone()(101.0, 670.0)])));
    dc.draw_geometry(Some(&(lume::RED.clone())), None, &(wolf::poly(true, &[at.clone()(146.0, 641.0), at.clone()(169.0, 660.0), at.clone()(168.0, 681.0), at.clone()(137.0, 706.0), at.clone()(130.0, 699.0), at.clone()(155.0, 676.0), at.clone()(155.0, 667.0), at.clone()(134.0, 684.0), at.clone()(128.0, 677.0), at.clone()(151.0, 657.0), at.clone()(146.0, 653.0), at.clone()(124.0, 671.0), at.clone()(118.0, 664.0)])));
}

pub fn plaster(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for num in array.clone().iter().cloned() {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, lume::STRIP.clone(), 25.0))), &(wolf::poly(false, &[at.clone()((611.0 - (num * 18.0)), 498.0), at.clone()((611.0 + (num * 18.0)), 538.0)])));
    }
    dc.draw_geometry(Some(&(lume::PAD.clone())), None, &(wolf::poly(true, &[at.clone()(611.0, 502.0), at.clone()(626.0, 518.0), at.clone()(611.0, 534.0), at.clone()(596.0, 518.0)])));
}

pub fn name(art: &mut Art, dc: &mut DrawingContext, mut side: Rc<dyn Fn(f64, f64) -> Point>) {
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); Rc::new(move |u: f64, v: f64| {
    let mut num: f64 = ((44.0 * u) - 6.0);
    let mut num2: f64 = (44.0 * ((v - 0.5)));
    return side.clone()((612.0 - (((num * 0.5) + (num2 * 0.87)))), ((575.0 - (num * 0.87)) + (num2 * 0.5)));
    }) };
    let mut pen: Pen = buddy::ink_fn(art, lume::WINE.clone(), 9.0);
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[0.0, 0.75, 0.4, 0.3, 0.35, -(0.05), 0.2, 0.1, 0.25, 0.8, 0.45, 1.0, 0.6, 0.85])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[0.8, 0.3, 0.8, 0.85, 1.0, 1.0, 1.2, 0.8, 1.22, 0.3, 1.22, 0.3, 1.25, 1.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[1.5, 1.0, 1.55, 0.3, 1.55, 0.3, 1.8, 0.8, 1.8, 0.8, 2.1, 0.3, 2.1, 0.3, 2.2, 1.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[2.45, 0.7, 2.85, 0.55, 2.75, 0.25, 2.5, 0.4, 2.5, 0.85, 2.7, 1.0, 3.0, 0.85])));
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(lume::CREAM.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[186.0, 640.0, 186.0, 640.0, 187.0, 540.0, 190.0, 492.0, 200.0, 472.0, 216.0, 478.0, 246.0, 499.0, 290.0, 518.0, 340.0, 526.0, 366.0, 512.0, 380.0, 508.0, 394.0, 512.0, 420.0, 526.0, 470.0, 518.0, 514.0, 499.0, 544.0, 478.0, 560.0, 472.0, 570.0, 492.0, 573.0, 540.0, 574.0, 640.0, 574.0, 640.0])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (380.0 + (m * x)), y) }}) };
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if (buddy::shows(art, (380.0 + (m * 66.0))) && !(buddy::lid(art, dc, (380.0 + (m * 68.0)), 500.0, 30.0, lume::WINE.clone(), 9.0))) {
            dc.push_transform(&(Transform::Translate((art.look_x * 0.7), (art.look_y * 0.5))));
            dc.draw_geometry(Some(&(lume::WINE.clone())), None, &(buddy::shape(at.clone(), true, &[102.0, 486.0, 92.0, 481.0, 74.0, 482.0, 48.0, 493.0, 31.0, 509.0, 27.0, 519.0, 27.0, 519.0, 44.0, 519.0, 72.0, 512.0, 94.0, 500.0])));
            dc.pop();
        }
    }
    let mut pen: Pen = buddy::ink_fn(art, lume::RED.clone(), 6.0);
    if buddy::shows(art, 256.0) {
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[234.0, 506.0, 256.0, 507.0, 272.0, 498.0, 266.0, 488.0, 252.0, 496.0, 250.0, 512.0, 260.0, 520.0, 277.0, 515.0])));
    }
    if buddy::shows(art, 490.0) {
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[471.0, 524.0, 480.0, 502.0, 480.0, 502.0, 490.0, 517.0, 490.0, 517.0, 502.0, 500.0, 502.0, 500.0, 507.0, 514.0])));
    }
    if buddy::shows(art, 380.0) {
        buddy::open_mouth(art, dc, 380.0, 545.0, 15.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, lume::WINE.clone(), 5.0))), &(wolf::poly(false, &[buddy::f(art, 365.0, 550.0), buddy::f(art, 380.0, 535.0), buddy::f(art, 395.0, 550.0)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, lume::WINE.clone(), 5.0))), &(wolf::poly(false, &[buddy::f(art, 370.0, 531.0), buddy::f(art, 380.0, 541.0), buddy::f(art, 390.0, 531.0)])));
        dc.draw_geometry(Some(&(lume::WINE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[361.0, 521.0, 370.0, 517.0, 390.0, 517.0, 399.0, 521.0, 394.0, 531.0, 380.0, 538.0, 366.0, 531.0])));
    }
}

pub fn hem(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut notch: bool) {
    let mut pen: Pen = buddy::ink_fn(art, lume::SEAM.clone(), 6.0);
    if notch {
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(255.0, 728.0), at.clone()(300.0, 735.0), at.clone()(368.0, 738.0), at.clone()(380.0, 715.0), at.clone()(392.0, 738.0), at.clone()(460.0, 735.0), at.clone()(505.0, 728.0)])));
    } else {
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(255.0, 728.0), at.clone()(300.0, 735.0), at.clone()(380.0, 738.0), at.clone()(460.0, 735.0), at.clone()(505.0, 728.0)])));
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha351 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; lume::hem(art, dc, _ha351, true) };
    if !(((art.sin <= 0.0))) {
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[buddy::t(art, 345.0, 590.0), buddy::t(art, 415.0, 590.0), buddy::t(art, 382.0, 662.0)])));
        dc.draw_geometry(Some(&(lume::SEAM.clone())), None, &(wolf::poly(true, &[buddy::t(art, 320.0, 600.0), buddy::t(art, 346.0, 600.0), buddy::t(art, 382.0, 664.0), buddy::t(art, 352.0, 648.0), buddy::t(art, 350.0, 636.0), buddy::t(art, 334.0, 640.0)])));
        dc.draw_geometry(Some(&(lume::SEAM.clone())), None, &(wolf::poly(true, &[buddy::t(art, 440.0, 600.0), buddy::t(art, 414.0, 600.0), buddy::t(art, 382.0, 664.0), buddy::t(art, 412.0, 648.0), buddy::t(art, 414.0, 636.0), buddy::t(art, 430.0, 640.0)])));
        let mut array: Vec<f64> = vec![646.0, 688.0];
        for num in array.clone().iter().cloned() {
            dc.draw_line(&(buddy::ink_fn(art, lume::SEAM.clone(), 5.0)), buddy::t(art, 373.0, (num - 7.0)), buddy::t(art, 387.0, (num + 7.0)));
            dc.draw_line(&(buddy::ink_fn(art, lume::SEAM.clone(), 5.0)), buddy::t(art, 387.0, (num - 7.0)), buddy::t(art, 373.0, (num + 7.0)));
        }
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha352 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; lume::hem(art, dc, _ha352, false) };
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    dc.draw_geometry(Some(&(lume::PAW.clone())), None, &({ let _ha353 = art.hand_r; let _ha354 = art.hand_r; wolf::cone((hand + (way * 0.6)), _ha353, (hand - (way * 0.8)), _ha354) }));
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    dc.draw_geometry(Some(&(lume::PAW.clone())), None, &(buddy::shoe(art, at.clone(), sole, 5.0)));
}

