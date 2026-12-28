#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static HAIR: LazyLock<Brush> = LazyLock::new(|| wolf::b("#1F1F20".to_string()));
pub static CLOTH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#060607".to_string()));
pub static PEACH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FED7B1".to_string()));
pub static ROBE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#1F2B4B".to_string()));
pub static BROWN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#5D3B2A".to_string()));
pub static BRASS: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBB95D".to_string()));
pub static BALL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CB843B".to_string()));
pub static IRIS: LazyLock<Brush> = LazyLock::new(|| wolf::b("#AF1C25".to_string()));
pub static LASH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#2A1313".to_string()));
pub static LEAF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#36513B".to_string()));
pub static LEAF_LIGHT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6FAA7D".to_string()));
pub static STEEL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#9B9B9D".to_string()));
pub static JAW: LazyLock<Vec<f64>> = LazyLock::new(|| vec![430.0, 138.0, 23.6, 465.0, 138.0, 23.8, 500.0, 132.0, 23.4, 525.0, 120.0, 22.0, 545.0, 101.0, 19.4, 560.0, 81.0, 16.0, 572.0, 53.0, 11.0, 580.0, 5.0, 1.0]);

pub fn init(art: &mut Art) {
    art.shout = "RENJIN!".to_string();
    buddy::measure(art, 0.129, 0.87, 491.0, 410.0, 948.0, 888.0);
    buddy::stand_square(art);
    art.head_room = 6.0;
    art.round = 27.0;
    art.deep = 0.9;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 230.0, 80.0, 234.0, 135.0, 229.0, 177.0, 208.0, 177.0, 208.0, 166.0, 250.0, 141.0, 279.0, 141.0, 279.0, 185.0, 333.0, 242.0, 371.0, 242.0, 371.0, 172.0, 379.0, 172.0, 379.0, 190.0, 417.0, 218.0, 445.0, 218.0, 445.0, 181.0, 440.0, 181.0, 440.0, 188.0, 466.0, 205.0, 489.0, 205.0, 489.0, 164.0, 476.0, 164.0, 476.0, 160.0, 521.0, 160.0, 521.0, 138.0, 494.0, 138.0, 494.0, 122.0, 522.0, 88.0, 556.0, 45.0, 575.0, 0.0, 580.0])));
    buddy::rings(art, &[888.0, 136.0, 850.0, 130.0, 800.0, 116.0, 745.0, 106.0, 690.0, 106.0, 630.0, 98.0, 590.0, 88.0]);
    buddy::legs(art, 62.0, 44.0, 55.0);
    buddy::arms(art, 405.0, 636.0, 326.0, 736.0, 42.0, 18.0);
    art.bd_skin = renjin::HAIR.clone();
    { let _av = renjin::ROBE.clone(); art.arm_brush = _av.clone(); art.body_brush = _av };
    art.leg_brush = renjin::HAIR.clone();
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(0) as usize] = -(5.0);
        p[(4) as usize] = 14.0;
        p[(5) as usize] = (-(56.0) + (1.5 * (((art.bd_stride * 2.0)) as f64).sin()));
        p[(18) as usize] = 3.0;
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num: f64 = (art.bd_stride + (((i) as f64) * std::f64::consts::PI));
                p[((6 + (i * 2))) as usize] = (-(3.0) + (15.0 * ((num) as f64).cos()));
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((-(9.0) * ((num) as f64).sin())) as f64);
                p[((10 + (i * 3))) as usize] = -(27.0);
                p[((11 + (i * 3))) as usize] = (-(27.0) + (2.0 * ((((art.bd_stride * 2.0) + ((i) as f64))) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 21.0;
                { let _o = i; i += 1; _o };
            }
        }
    } else if (act == Act::Jump) {
        p[(0) as usize] = -(8.0);
        p[(4) as usize] = -(17.0);
        p[(5) as usize] += 7.0;
        p[(8) as usize] = 40.0;
        p[(9) as usize] = -(15.0);
        p[(6) as usize] = -(2.0);
        p[(7) as usize] = 2.0;
        p[(10) as usize] = 14.0;
        p[(11) as usize] = -(37.0);
        p[(12) as usize] = 17.0;
        p[(13) as usize] = 4.0;
        p[(14) as usize] = -(31.0);
        p[(15) as usize] = 25.0;
    }
}

pub fn add_behind(art: &mut Art) {
    let mut turn: f64 = (-(1.25) * buddy::aside(art));
    let mut reach: f64 = (1.0 + (0.3 * buddy::aside(art)));
    let mut wag: f64 = (art.pose.clone()[(16) as usize].clone() * 0.13);
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut turn = turn.clone(); let mut reach = reach.clone(); let mut wag = wag.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.bd_b.clone()[(0) as usize].clone() - 13.0) - ((u * reach) * ((turn) as f64).cos())), ((-(4.0)) as f64).min(((_snap.bd_b.clone()[(1) as usize].clone() - v)) as f64), (((u * reach) * ((turn) as f64).sin()) + ((wag * u) * 0.08)), 0.3) }}) };
    let mut array: Vec<Point> = buddy::smooth(false, &[-(4.0), 5.0, 5.0, 0.5, 13.0, -(1.0), 20.0, 2.0, 22.5, 8.0, 22.5, 13.0]);
    {
        let mut num: i32 = 0;
        while (num < (array.clone().len() as i32)) {
            let _ri518 = (num) as usize;
            array[_ri518] = func.clone()(array.clone()[(num) as usize].clone().x, array.clone()[(num) as usize].clone().y);
            { let _o = num; num += 1; _o };
        }
    }
    { let _ha519 = (wolf::near(art, (-(24.0) * ((turn) as f64).cos()), (24.0 * ((turn) as f64).sin())) - 2.0); wolf::add(art, _ha519, Some(renjin::BALL.clone()), None, &[buddy::rope(array.clone(), 5.4)]) };
    { let _ha520 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut a: f64 = ((((i) as f64) * 1.1) + (_art.bd_clock * 3.0));
    let mut func2: Rc<dyn Fn(f64, f64) -> Point> = { let mut x = x.clone(); let mut y = y.clone(); let mut r = r.clone(); let mut a = a.clone(); Rc::new(move |u: f64, v: f64| {cat::p((x + ((((u * ((a) as f64).cos()) - (v * ((a) as f64).sin()))) * r)), (y + ((((u * ((a) as f64).sin()) + (v * ((a) as f64).cos()))) * r)))}) };
    let mut geometry: Geometry = buddy::shape(func2.clone(), true, &[-(1.2), 0.0, -(1.2), 0.0, 0.0, -(0.6), 1.2, 0.0, 1.2, 0.0, 0.0, 0.6]);
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 2) == 0)) { renjin::LEAF.clone() } else { renjin::LEAF_LIGHT.clone() }))), None, &(geometry.clone()));
    dc.draw_line(&(cat::line((if (((i % 2) == 0)) { renjin::LEAF_LIGHT.clone() } else { renjin::LEAF.clone() }), (0.14 * r))), func2.clone()(-(0.9), 0.0), func2.clone()(0.9, 0.0));
    }) as TrailFn }; buddy::trail(art, 8, 5.0, _ha520) };
}

pub fn head_shapes(art: &mut Art) -> Vec<Geometry> {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i < (renjin::JAW.clone().len() as i32)) {
            {
                let mut j: i32 = 0;
                while (j <= 12) {
                    let mut num: f64 = ((((((j) as f64) / 12.0) - 0.5)) * std::f64::consts::PI);
                    list.push(buddy::fix(art, (491.0 + (renjin::JAW.clone()[((i + 1)) as usize].clone() * ((num) as f64).sin())), renjin::JAW.clone()[(i) as usize].clone(), (renjin::JAW.clone()[((i + 2)) as usize].clone() * ((num) as f64).cos())));
                    { let _o = j; j += 1; _o };
                }
            }
            i += 3;
        }
    }
    return vec![buddy::head_shapes(art)[(0) as usize].clone(), buddy::hull(list.clone())];
}

pub fn profile(art: &mut Art) -> f64 {
    let mut num: f64 = ((0.0) as f64).max((((1.0) as f64).min(((((((art.head_cos) as f64).abs() - 0.25)) / 0.35)) as f64)) as f64);
    return ((num * num) * ((3.0 - (2.0 * num))));
}

pub fn add_ear(art: &mut Art) {
    let mut size: f64 = (renjin::profile(art) * ((0.0) as f64).max((((1.0) as f64).min(((((art.head_sin + 0.55)) / 0.3)) as f64)) as f64));
    if !(((size < 0.35))) {
        let mut num: f64 = ((if ((art.head_cos > 0.0)) { (-(1.0)) } else { 1.0 }));
        let mut c: Point = buddy::fix(art, (491.0 + (num * 134.0)), 500.0, -(1.0));
        let mut turn: f64 = (((((art.pose.clone()[(19) as usize].clone() * std::f64::consts::PI) / 180.0)) as f64).sin() * 0.5);
        let mut way: f64 = ((if ((art.head_cos > 0.0)) { 1.0 } else { (-(1.0)) }));
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut size = size.clone(); let mut c = c.clone(); let mut turn = turn.clone(); let mut way = way.clone(); Rc::new(move |u: f64, v: f64| {cat::p((c.x + ((((u - (v * turn))) * way) * size)), ((0.0) as f64).min(((c.y + (((v + (u * turn))) * size))) as f64))}) };
        { let _ha521 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        dc.draw_geometry(None, Some(&(cat::line(renjin::BROWN.clone(), 0.8))), &(buddy::shape(at.clone(), false, &[1.4, -(2.0), -(0.8), -(2.6), -(2.2), -(0.6), -(1.4), 1.6, 0.4, 1.8])));
        }) as MoreFn }); wolf::add(art, 12.6, Some(renjin::PEACH.clone()), _ha521, &[buddy::shape(at.clone(), true, &[2.6, -(3.6), -(0.6), -(5.2), -(4.0), -(3.8), -(4.8), 0.2, -(3.4), 3.8, -(0.4), 5.0, 2.4, 3.4, 3.2, 0.0])]) };
    }
}

pub fn add_extras(art: &mut Art) {
    renjin::add_ear(art);
    buddy::band(art, renjin::BROWN.clone(), 560.0, 606.0, 108.0, None);
    let mut leaf: Rc<dyn Fn(f64, f64) -> Point> = { let _ha522 = (0.3 * art.ear.clone()[(0) as usize].clone()); buddy::side(art, 462.0, 462.0, 262.0, 7.0, 0.75, _ha522) };
    { let _ha523 = (if ((art.head_sin > -(0.1))) { 12.4 } else { 11.9 }); let _ha524 = Some({ let mut leaf = leaf.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.draw_geometry(Some(&(renjin::LEAF_LIGHT.clone())), None, &(buddy::shape(leaf.clone(), true, &[408.0, 257.0, 408.0, 257.0, 430.0, 243.0, 433.0, 253.0, 433.0, 253.0, 445.0, 246.0, 470.0, 240.0, 462.0, 252.0, 462.0, 252.0, 485.0, 236.0, 516.0, 222.0, 516.0, 222.0, 486.0, 228.0, 478.0, 221.0, 478.0, 221.0, 474.0, 233.0, 455.0, 222.0, 455.0, 222.0, 440.0, 236.0, 455.0, 238.0, 430.0, 245.0])));
    }) as MoreFn }); wolf::add(art, _ha523, Some(renjin::LEAF.clone()), _ha524, &[buddy::shape(leaf.clone(), true, &[404.0, 259.0, 404.0, 259.0, 428.0, 236.0, 456.0, 217.0, 490.0, 220.0, 526.0, 216.0, 526.0, 216.0, 508.0, 243.0, 488.0, 265.0, 445.0, 267.0])]) };
    let mut num: f64 = ((0.12 * (((art.bd_clock * 3.0)) as f64).sin()) + ((art.bd_go * 0.35) * (((art.bd_clock * 15.0)) as f64).sin()));
    let mut knot: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, 705.0, 665.0, 430.0, -(10.0), 0.85, (0.0 - num));
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut knot = knot.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
    let mut point: Point = knot.clone()(x, y);
    let mut num2: f64 = (((x - 665.0)) * 0.129);
    return cat::p((point.x - ((((_snap.cos * num2) * 1.9) * ((1.0) as f64).min(((1.4 * ((_snap.cos) as f64).abs())) as f64)) * _snap.bd_go)), point.y);
    }) };
    { let _ha525 = (if ((art.head_sin < -(0.1))) { 12.5 } else { 11.3 }); wolf::add(art, _ha525, Some(renjin::CLOTH.clone()), None, &[buddy::shape(at.clone(), true, &[650.0, 412.0, 650.0, 412.0, 700.0, 423.0, 753.0, 416.0, 753.0, 416.0, 760.0, 442.0, 754.0, 468.0, 754.0, 468.0, 712.0, 468.0, 676.0, 444.0, 650.0, 440.0, 650.0, 440.0]), buddy::shape(at.clone(), true, &[648.0, 432.0, 648.0, 432.0, 684.0, 482.0, 720.0, 508.0, 720.0, 508.0, 667.0, 524.0, 667.0, 524.0, 650.0, 490.0, 640.0, 445.0])]) };
    if (art.sin > 0.05) {
        let mut pin: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
        let mut point: Point = { let mut _sc = _snap.clone_proj(); buddy::t(&mut _sc, 562.0, 606.0) };
        return cat::p((point.x + ((((x - 565.0)) * 0.129) * ((0.5) as f64).max((_snap.sin) as f64))), (point.y + (((y - 606.0)) * 0.137)));
        }) };
        { let _ha526 = Some({ let mut pin = pin.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        dc.draw_line(&(buddy::ink_fn(_art, buddy::COAL.clone(), 3.0)), pin.clone()(577.0, 630.0), pin.clone()(594.0, 660.0));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(pin.clone(), 577.0, 630.0, 5.0, 5.0, 0.0)));
        }) as MoreFn }); wolf::add(art, 10.5, Some(renjin::STEEL.clone()), _ha526, &[wolf::poly(true, &[pin.clone()(558.0, 625.0), pin.clone()(582.0, 608.0), pin.clone()(601.0, 620.0), pin.clone()(596.0, 664.0), pin.clone()(558.0, 643.0)])]) };
        { let _ha527 = Some({ let mut pin = pin.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        let mut pen: Pen = buddy::ink_fn(_art, renjin::BROWN.clone(), 3.0);
        dc.draw_line(&(pen.clone()), pin.clone()(543.0, 604.0), pin.clone()(580.0, 591.0));
        dc.draw_line(&(pen.clone()), pin.clone()(555.0, 581.0), pin.clone()(570.0, 617.0));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(pin.clone(), false, &[545.0, 590.0, 558.0, 596.0, 560.0, 616.0])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(pin.clone(), false, &[566.0, 580.0, 566.0, 593.0, 581.0, 602.0])));
        }) as MoreFn }); wolf::add(art, 10.6, Some(renjin::BALL.clone()), _ha527, &[buddy::oval(pin.clone(), 562.0, 599.0, 20.0, 20.0, 0.0)]) };
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut side: f64 = renjin::profile(art);
    dc.draw_geometry(Some(&(renjin::PEACH.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[335.0, 400.0, 335.0, 400.0, 647.0, 400.0, 647.0, 400.0, 640.0, 480.0, 618.0, 523.0, 580.0, 558.0, 540.0, 580.0, 491.0, 600.0, 442.0, 580.0, 402.0, 558.0, 364.0, 523.0, 342.0, 480.0])));
    if (side > 0.02) {
        let mut array: Vec<f64> = vec![-(1.0), 1.0];
        for num in array.clone().iter().cloned() {
            let mut px: f64 = (491.0 + (num * ((140.0 + (72.0 * side)))));
            dc.draw_geometry(Some(&(renjin::PEACH.clone())), None, &(wolf::poly(true, &[buddy::f(art, 491.0, 440.0), buddy::f(art, (491.0 + (num * 140.0)), 440.0), buddy::f(art, px, 440.0), buddy::f(art, px, 500.0), buddy::f(art, px, 560.0), buddy::f(art, px, 600.0), buddy::f(art, (491.0 + (num * 140.0)), 600.0), buddy::f(art, 491.0, 600.0)])));
        }
    }
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[378.0, 446.0, 408.0, 439.0, 442.0, 444.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[523.0, 449.0, 560.0, 439.0, 602.0, 444.0])));
    let mut array2: Vec<f64> = vec![-(1.0), 1.0];
    for m in array2.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (491.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if (buddy::shows(art, (491.0 + (m * 68.0))) && !(buddy::lid(art, dc, (491.0 + (m * 70.0)), 484.0, 38.0, buddy::COAL.clone(), 9.0))) {
            let mut geometry: Geometry = buddy::shape(func2.clone(), true, &[25.0, 469.0, 25.0, 469.0, 116.0, 467.0, 116.0, 467.0, 98.0, 489.0, 68.0, 500.0, 40.0, 491.0]);
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(geometry.clone()));
            dc.push_clip(&(geometry.clone()));
            let mut num2: f64 = (67.0 + ((m * art.look_x) * 8.0));
            dc.draw_geometry(Some(&(renjin::IRIS.clone())), None, &(buddy::oval(func2.clone(), num2, 475.0, 25.0, 17.0, 0.0)));
            dc.draw_geometry(Some(&(renjin::LASH.clone())), None, &(buddy::oval(func2.clone(), num2, 467.0, 25.0, 11.0, 0.0)));
            dc.draw_geometry(Some(&(renjin::PEACH.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, ((491.0 + (m * num2)) - 9.0), 484.0, 5.0, 3.0, 0.0)));
            dc.pop();
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 6.0))), &(geometry.clone()));
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 8.0)), func2.clone()(25.0, 469.0), func2.clone()(116.0, 467.0));
        }
    }
    if buddy::shows(art, 491.0) {
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let _ha528 = ({ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, x, y) }.x - (1.4 * _snap.head_cos)); let _ha529 = { let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, x, y) }.y; cat::p(_ha528, _ha529) }}) };
        let mut at2: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let _ha530 = ({ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, x, y) }.x - (5.4 * _snap.head_cos)); let _ha531 = { let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, x, y) }.y; cat::p(_ha530, _ha531) }}) };
        dc.draw_geometry(Some(&(renjin::BALL.clone())), None, &(buddy::shape(at.clone(), true, &[466.0, 512.0, 473.0, 507.0, 491.0, 499.0, 510.0, 507.0, 517.0, 512.0, 515.0, 523.0, 515.0, 523.0, 491.0, 518.0, 468.0, 523.0, 468.0, 523.0])));
        dc.draw_geometry(Some(&(renjin::BRASS.clone())), None, &(buddy::shape(at.clone(), true, &[480.0, 513.0, 491.0, 506.0, 503.0, 513.0, 503.0, 513.0, 491.0, 513.0])));
        if (art.mouth > 0.05) {
            dc.draw_geometry(Some(&(renjin::LASH.clone())), None, &({ let _ha532 = (547.0 + (9.0 * art.mouth)); let _ha533 = (12.0 * art.mouth); buddy::oval(at2.clone(), 491.0, _ha532, 13.0, _ha533, 0.0) }));
        }
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, renjin::BROWN.clone(), 4.0))), &(buddy::shape(at2.clone(), false, &[476.0, 548.0, 491.0, 545.0, 507.0, 549.0])));
    }
    dc.draw_geometry(Some(&(renjin::HAIR.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[300.0, 330.0, 300.0, 330.0, 682.0, 330.0, 682.0, 330.0, 672.0, 520.0, 672.0, 520.0, 642.0, 476.0, 602.0, 433.0, 602.0, 433.0, 594.0, 474.0, 594.0, 474.0, 575.0, 446.0, 545.0, 415.0, 545.0, 415.0, 524.0, 440.0, 512.0, 479.0, 512.0, 479.0, 502.0, 463.0, 502.0, 463.0, 499.0, 494.0, 499.0, 494.0, 466.0, 478.0, 440.0, 450.0, 423.0, 421.0, 423.0, 421.0, 408.0, 444.0, 396.0, 475.0, 396.0, 475.0, 396.0, 433.0, 396.0, 433.0, 362.0, 462.0, 330.0, 521.0, 330.0, 521.0, 310.0, 470.0])));
    if (side > 0.02) {
        let mut array3: Vec<f64> = vec![-(1.0), 1.0];
        for m2 in array3.clone().iter().cloned() {
            let mut func3: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); let mut m2 = m2.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (491.0 + (m2 * ((150.0 + (x * side))))), y) }}) };
            let mut func4: Rc<dyn Fn(f64, f64) -> Point> = func3.clone();
            dc.draw_geometry(Some(&(renjin::HAIR.clone())), None, &(wolf::poly(true, &[func4.clone()(0.0, 330.0), func4.clone()(64.0, 330.0), func4.clone()(64.0, 462.0), func4.clone()(50.0, 492.0), func4.clone()(40.0, 456.0), func4.clone()(24.0, 506.0), func4.clone()(10.0, 462.0), func4.clone()(0.0, 480.0)])));
            dc.draw_geometry(Some(&(renjin::CLOTH.clone())), None, &(wolf::poly(true, &[func4.clone()(0.0, 372.0), func4.clone()(30.0, 378.0), func4.clone()(64.0, 384.0), func4.clone()(64.0, 445.0), func4.clone()(30.0, 440.0), func4.clone()(0.0, 430.0)])));
        }
    }
    dc.draw_geometry(Some(&(renjin::CLOTH.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[318.0, 376.0, 318.0, 376.0, 396.0, 350.0, 470.0, 336.0, 512.0, 336.0, 590.0, 350.0, 664.0, 376.0, 664.0, 376.0, 664.0, 432.0, 664.0, 432.0, 575.0, 406.0, 491.0, 399.0, 407.0, 406.0, 318.0, 432.0, 318.0, 432.0])));
    dc.draw_geometry(Some(&(renjin::HAIR.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[396.0, 349.0, 396.0, 349.0, 390.0, 378.0, 398.0, 405.0, 398.0, 405.0, 425.0, 366.0, 465.0, 336.0, 465.0, 336.0, 430.0, 330.0])));
    dc.draw_geometry(Some(&(renjin::HAIR.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[516.0, 336.0, 516.0, 336.0, 540.0, 365.0, 556.0, 398.0, 556.0, 398.0, 555.0, 352.0, 555.0, 352.0, 566.0, 375.0, 580.0, 392.0, 580.0, 392.0, 590.0, 349.0, 590.0, 349.0, 555.0, 330.0])));
    if buddy::shows(art, 600.0) {
        let mut pen: Pen = buddy::ink_fn(art, renjin::BRASS.clone(), 7.0);
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[599.0, 354.0, 596.0, 370.0, 606.0, 392.0, 622.0, 420.0])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[600.0, 384.0, 612.0, 370.0, 632.0, 370.0, 634.0, 378.0, 620.0, 384.0, 596.0, 383.0, 576.0, 386.0, 567.0, 396.0, 574.0, 405.0, 588.0, 402.0, 598.0, 390.0])));
        dc.draw_geometry(Some(&(renjin::BRASS.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[612.0, 396.0, 612.0, 396.0, 628.0, 390.0, 648.0, 394.0, 648.0, 394.0, 632.0, 404.0])));
    }
    let mut array4: Vec<f64> = vec![-(1.0), 1.0];
    for m3 in array4.clone().iter().cloned() {
        let mut func5: Rc<dyn Fn(f64, f64) -> Point> = { let mut m3 = m3.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (491.0 + (m3 * x)), y) }}) };
        let mut at3: Rc<dyn Fn(f64, f64) -> Point> = func5.clone();
        let mut geometry2: Geometry = buddy::shape(at3.clone(), true, &[85.0, 291.0, 85.0, 291.0, 97.0, 280.0, 113.0, 276.0, 122.0, 286.0, 122.0, 300.0, 116.0, 313.0, 116.0, 313.0, 100.0, 306.0]);
        dc.draw_geometry(Some(&(renjin::BRASS.clone())), None, &(geometry2.clone()));
        dc.push_clip(&(geometry2.clone()));
        let mut pen2: Pen = buddy::ink_fn(art, renjin::BALL.clone(), 4.0);
        dc.draw_geometry(None, Some(&(pen2.clone())), &(buddy::shape(at3.clone(), false, &[100.0, 276.0, 104.0, 294.0, 118.0, 302.0])));
        dc.draw_geometry(None, Some(&(pen2.clone())), &(buddy::shape(at3.clone(), false, &[90.0, 298.0, 104.0, 294.0, 122.0, 282.0])));
        dc.pop();
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(renjin::CLOTH.clone())), None, &({ let _ha534 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha534, 385.0, 445.0) }));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, renjin::CLOTH.clone(), 4.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, false, &[420.0, 470.0, 430.0, 510.0, 425.0, 550.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, renjin::CLOTH.clone(), 4.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, false, &[520.0, 470.0, 512.0, 515.0, 522.0, 560.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, renjin::CLOTH.clone(), 4.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, false, &[430.0, 260.0, 440.0, 310.0, 425.0, 360.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, renjin::CLOTH.clone(), 4.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, false, &[550.0, 260.0, 542.0, 310.0, 556.0, 360.0])));
    if buddy::shows_back(art, 491.0) {
        { let _ha535 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha536 = buddy::ink_fn(art, renjin::BRASS.clone(), 7.0); buddy::write(art, dc, _ha535, "RENJIN".to_string(), 495.0, 414.0, 34.0, _ha536) };
    }
}

pub fn sash(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    dc.draw_geometry(Some(&(renjin::BROWN.clone())), None, &(buddy::cover(art, at.clone(), 872.0, 912.0)));
    dc.draw_geometry(Some(&(renjin::HAIR.clone())), None, &(buddy::cover(art, at.clone(), 724.0, 784.0)));
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha537 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; renjin::sash(art, dc, _ha537) };
    if !(((art.sin < 0.0))) {
        dc.draw_geometry(Some(&(renjin::BROWN.clone())), None, &(wolf::poly(true, &[buddy::t(art, 481.0, 610.0), buddy::t(art, 501.0, 610.0), buddy::t(art, 501.0, 724.0), buddy::t(art, 481.0, 724.0)])));
        dc.draw_geometry(Some(&(renjin::BROWN.clone())), None, &(wolf::poly(true, &[buddy::t(art, 481.0, 784.0), buddy::t(art, 501.0, 784.0), buddy::t(art, 511.0, 900.0), buddy::t(art, 471.0, 900.0)])));
        dc.draw_line(&(buddy::ink_fn(art, renjin::HAIR.clone(), 4.0)), buddy::t(art, 491.0, 625.0), buddy::t(art, 491.0, 724.0));
        dc.draw_geometry(Some(&(renjin::HAIR.clone())), None, &(wolf::poly(true, &[buddy::t(art, 488.0, 784.0), buddy::t(art, 494.0, 784.0), buddy::t(art, 500.0, 900.0), buddy::t(art, 482.0, 900.0)])));
        let mut array: Vec<f64> = vec![643.0, 674.0, 706.0, 794.0];
        for py in array.clone().iter().cloned() {
            dc.draw_line(&(buddy::ink_fn(art, renjin::BRASS.clone(), 4.0)), buddy::t(art, 466.0, py), buddy::t(art, 516.0, py));
            dc.draw_geometry(Some(&(renjin::BRASS.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 466.0, py, 6.5, 6.5, 0.0)));
            dc.draw_geometry(Some(&(renjin::BRASS.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 516.0, py, 6.5, 6.5, 0.0)));
        }
        dc.draw_geometry(Some(&(renjin::HAIR.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[530.0, 770.0, 530.0, 770.0, 535.0, 820.0, 546.0, 866.0, 546.0, 866.0, 580.0, 868.0, 612.0, 860.0, 612.0, 860.0, 590.0, 815.0, 578.0, 768.0, 578.0, 768.0])));
        dc.draw_geometry(Some(&(renjin::CLOTH.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[520.0, 726.0, 520.0, 726.0, 555.0, 738.0, 598.0, 724.0, 598.0, 724.0, 586.0, 748.0, 592.0, 768.0, 592.0, 768.0, 566.0, 766.0, 568.0, 802.0, 568.0, 802.0, 548.0, 770.0, 512.0, 766.0, 512.0, 766.0, 532.0, 750.0])));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha538 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; renjin::sash(art, dc, _ha538) };
    if (art.sin < 0.0) {
        { let _ha539 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; let _ha540 = buddy::ink_fn(art, renjin::STEEL.clone(), 5.0); buddy::write(art, dc, _ha539, "TEE".to_string(), 495.0, 754.0, 22.0, _ha540) };
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    dc.draw_geometry(Some(&(renjin::BROWN.clone())), None, &({ let _ha541 = art.hand_r; let _ha542 = art.hand_r; wolf::cone((hand + (way * 0.4)), _ha541, (hand - (way * 3.2)), _ha542) }));
    dc.draw_geometry(Some(&(renjin::HAIR.clone())), None, &({ let _ha543 = art.hand_r; let _ha544 = art.hand_r; wolf::cone((hand + (way * 0.4)), _ha543, (hand - (way * 2.4)), _ha544) }));
    dc.draw_geometry(Some(&(renjin::PEACH.clone())), None, &({ let _ha545 = (art.hand_r * 0.82); let _ha546 = (art.hand_r * 0.82); wolf::cone((hand + (way * 1.1)), _ha545, (hand + (way * 0.6)), _ha546) }));
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    dc.draw_geometry(Some(&(renjin::BROWN.clone())), None, &(buddy::shoe(art, at.clone(), sole, 3.4)));
    dc.draw_geometry(Some(&(renjin::CLOTH.clone())), None, &({ let _ha547 = { let mut at = at.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {at.clone()(u, (v + (_snap.foot_r * 0.35)))}) }; buddy::shoe(art, _ha547, sole, 2.2) }));
}

