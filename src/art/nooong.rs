#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F04E23".to_string()));
pub static RED_DEEP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C5341A".to_string()));
pub static TAN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CDB8A6".to_string()));
pub static CREAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFF1EB".to_string()));
pub static WATER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8FC8EE".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "NONG NOOONG!".to_string();
    buddy::measure(art, 0.142, 0.87, 515.0, 500.0, 968.0, 840.0);
    buddy::stand_square(art);
    art.one_piece = true;
    art.face_you = 0.5;
    art.head_room = 14.0;
    art.round = 23.2;
    art.head_low = 21.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 351.0, 0.0, 351.0, 16.0, 336.0, 30.0, 331.0, 46.0, 338.0, 78.0, 366.0, 112.0, 403.0, 140.0, 450.0, 156.0, 500.0, 161.0, 550.0, 161.0, 600.0, 150.0, 640.0, 90.0, 662.0, 0.0, 667.0])));
    art.bump = 2.5;
    art.bump_y = 565.0;
    art.bump_r = 10.0;
    buddy::rings(art, &[840.0, 126.0, 800.0, 157.0, 750.0, 170.0, 700.0, 165.0, 640.0, 161.0]);
    buddy::legs(art, 64.0, 58.0, 44.0);
    buddy::arms(art, 385.0, 690.0, 425.0, 604.0, 46.0, 20.0);
    art.hand_x = 20.0;
    { let _av = nooong::RED.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    { let _av = nooong::CREAM.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    if ((moving && run) && (act != Act::Play)) {
        yaw_target = ieee_remainder(((std::f64::consts::PI - yaw_target)) as f64, ((std::f64::consts::PI * 2.0)) as f64);
    }
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = (art.bd_go * ((2.0 + (11.0 * (((((now * 7.0)) as f64).sin()) as f64).abs()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        let mut num: f64 = (((((now * 7.0)) as f64).sin()) as f64).abs();
        p[(4) as usize] = (9.0 - (7.0 * num));
        p[(18) as usize] = (8.0 - (14.0 * num));
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((6 + (i * 2))) as usize] = (6.0 + (14.0 * num));
                p[((7 + (i * 2))) as usize] = (-(2.0) - (8.0 * num));
                p[((10 + (i * 3))) as usize] = 24.0;
                p[((11 + (i * 3))) as usize] = (-(40.0) - (14.0 * num));
                p[((12 + (i * 3))) as usize] = 16.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn lone(dc: &mut DrawingContext, mut x: f64, mut y: f64, mut r: f64) {
    dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, cat::p(x, y), (r + 1.0), (r + 1.0));
    dc.draw_ellipse(Some(&(nooong::WATER.clone())), None, cat::p(x, y), r, r);
    dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, cat::p((x - (r * 0.3)), (y - (r * 0.3))), (r * 0.35), (r * 0.35));
}

pub fn add_behind(art: &mut Art) {
    let mut num: f64 = ((5.0 * art.bd_go) * (((((art.bd_clock * 7.0)) as f64).sin()) as f64).abs());
    let mut a: Point = { let _ha437 = (art.bd_b.clone()[(0) as usize].clone() - 11.0); let _ha438 = (art.bd_b.clone()[(1) as usize].clone() - 7.0); cat::see(art, _ha437, _ha438, 0.0, 0.3) };
    let mut a2: Point = { let _ha439 = ((art.bd_b.clone()[(0) as usize].clone() - 15.0) + num); let _ha440 = ((-(8.0)) as f64).min(((art.bd_b.clone()[(1) as usize].clone() + 9.0)) as f64); cat::see(art, _ha439, _ha440, 0.0, 0.3) };
    let mut depth: f64 = (wolf::near(art, -(16.0), 0.0) - 1.0);
    let mut list: Vec<Geometry> = Vec::new();
    list.push(wolf::cone(a, 9.0, a2, 6.0));
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            list.push(wolf::cone(a2, 4.0, { let _ha441 = ((art.bd_b.clone()[(0) as usize].clone() - 19.0) + (num * 1.6)); let _ha442 = ((-(4.6)) as f64).min((((art.bd_b.clone()[(1) as usize].clone() + 15.0) - (1.5 * ((((i) as i32).abs()) as f64)))) as f64); cat::see(art, _ha441, _ha442, (((i) as f64) * 6.0), 0.3) }, 4.4));
            { let _o = i; i += 1; _o };
        }
    }
    wolf::add(art, depth, Some(nooong::RED.clone()), None, &(list.clone()));
    {
        let mut j: i32 = -(1);
        while (j <= 1) {
            let mut array: Vec<f64> = vec![754.0, 645.0, 545.0];
            let mut array2: Vec<f64> = vec![25.0, 24.0, 23.0];
            {
                let mut k: i32 = 0;
                while (k < 3) {
                    let mut num2: f64 = (((((art.bd_clock * ((2.0 + (20.0 * art.bd_go)))) + ((k) as f64))) as f64).sin() * ((0.4 + (1.6 * art.bd_go))));
                    let mut center: Point = { let _ha443 = (buddy::up(art, array.clone()[(k) as usize].clone()) + num2); buddy::at(art, _ha443, -(4.0), (((j) as f64) * array2.clone()[(k) as usize].clone()), 0.3) };
                    { let _ha444 = (if ((wolf::near(art, -(4.0), (((j) as f64) * array2.clone()[(k) as usize].clone())) > 6.0)) { 0.35 } else { (-(3.0)) }); wolf::add(art, _ha444, Some(nooong::RED.clone()), None, &[Geometry::ellipse(center, 6.6, 6.2)]) };
                    { let _o = k; k += 1; _o };
                }
            }
            j += 2;
        }
    }
    if !(((art.bd_go > 0.1))) {
        return;
    }
    { let _ha445 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_opacity(_art.bd_go);
    {
        let mut l: i32 = 0;
        while (l < 10) {
            let mut num3: f64 = ((((_art.bd_clock * 1.5) + (((l) as f64) * 0.1))) % 1.0);
            nooong::lone(dc, ((_art.cos * ((16.0 + (40.0 * num3)))) + (10.0 * (((((l) as f64) * 2.4)) as f64).sin())), ((-(8.0) - (8.0 * ((((l % 5))) as f64))) - (10.0 * num3)), (4.2 * (((std::f64::consts::PI * num3)) as f64).sin()));
            { let _o = l; l += 1; _o };
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, -(40.0), None, _ha445, &[]) };
}

pub fn add_extras(art: &mut Art) {
    let mut num: f64 = ((2.5 * ((0.0) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64)) + (0.7 * (((art.bd_clock * 2.2)) as f64).sin()));
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut m: f64 = ((((if ((i == 0)) { 1 } else { (-(1)) }))) as f64);
            let mut array: Vec<f64> = vec![28.0, 340.0, 45.0, 317.0, 52.0, 292.0, 45.0, 270.0, 28.0, 265.0, 13.0, 273.0, 4.0, 290.0];
            let mut list: Vec<f64> = Vec::new();
            let mut num2: f64 = ((if ((((art.head_sin) as f64).abs() < 0.35)) { ((0.35 * ((((if (!(((art.head_sin < 0.0)))) { 1 } else { (-(1)) }))) as f64))) } else { art.head_sin }));
            {
                let mut j: i32 = 0;
                while (j < (array.clone().len() as i32)) {
                    let mut point: Point = buddy::fix(art, 517.0, array.clone()[((j + 1)) as usize].clone(), (3.0 - ((num * ((340.0 - array.clone()[((j + 1)) as usize].clone()))) / 75.0)));
                    list.push((point.x - (((m * array.clone()[(j) as usize].clone()) * 0.142) * num2)));
                    list.push(point.y);
                    j += 2;
                }
            }
            { let _ha446 = (if ((art.head_sin > 0.0)) { 0.28 } else { 0.2 }); wolf::add(art, _ha446, Some(nooong::RED.clone()), None, &[buddy::rope(buddy::smooth(false, &(list.clone())), 2.0)]) };
            let mut num3: f64 = (515.0 - (m * 128.0));
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha447 = (0.5 * ((-(0.2)) as f64).max((art.ear.clone()[(i) as usize].clone()) as f64)); buddy::side(art, num3, (515.0 - (m * 95.0)), 430.0, 6.0, 0.7, _ha447) };
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((515.0 - (m * ((515.0 - x)))), y)}) };
            let mut flag: bool = ((((art.mid_x - num3)) * art.head_cos) < (-(0.3) * (((art.mid_x - num3)) as f64).abs()));
            { let _ha448 = (if ((flag || (art.head_sin < -(0.3)))) { 0.2 } else { 12.6 }); let _ha449 = Some({ let mut m = m.clone(); let mut side = side.clone(); let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            if !(((_art.head_sin < 0.1))) {
                dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, nooong::RED_DEEP.clone(), 8.0))), &(buddy::shape(at.clone(), false, &[413.0, 407.0, 432.0, 422.0, 443.0, 445.0])));
                if (m < 0.0) {
                    let mut pen: Pen = buddy::ink_fn(_art, buddy::COAL.clone(), 9.0);
                    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(side.clone(), false, &[649.0, 428.0, 632.0, 430.0, 628.0, 438.0, 648.0, 444.0])));
                    dc.draw_line(&(pen.clone()), side.clone()(668.0, 430.0), side.clone()(620.0, 461.0));
                    dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[side.clone()(650.0, 444.0), side.clone()(655.0, 465.0), side.clone()(665.0, 467.0)])));
                }
            }
            }) as MoreFn }); wolf::add(art, _ha448, Some(nooong::RED.clone()), _ha449, &[wolf::group(&[buddy::oval(at.clone(), 384.0, 453.0, 53.0, 56.0, 0.0), buddy::oval(at.clone(), 424.0, 454.0, 24.0, 25.0, 0.0)])]) };
            let mut num4: f64 = (515.0 - (m * 150.0));
            if (art.head_sin > -(0.1)) {
                let mut hair0: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, num4, (515.0 - (m * 130.0)), 570.0, 9.0, 0.5, 0.0);
                let mut hair1: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut hair0 = hair0.clone(); Rc::new(move |x: f64, y: f64| {hair0.clone()((515.0 - (m * ((515.0 - x)))), y)}) };
                let mut flag2: bool = ((((art.mid_x - num4)) * art.head_cos) < (-(0.3) * (((art.mid_x - num4)) as f64).abs()));
                { let _ha450 = Some({ let mut hair1 = hair1.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
                let mut pen: Pen = buddy::ink_fn(_art, buddy::COAL.clone(), 9.0);
                dc.draw_line(&(pen.clone()), hair1.clone()(342.0, 549.0), hair1.clone()(412.0, 553.0));
                dc.draw_line(&(pen.clone()), hair1.clone()(317.0, 568.0), hair1.clone()(402.0, 566.0));
                dc.draw_line(&(pen.clone()), hair1.clone()(326.0, 587.0), hair1.clone()(384.0, 583.0));
                }) as MoreFn }); wolf::add(art, (if flag2 { 0.21 } else { 12.7 }), None, _ha450, &[]) };
            }
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(nooong::TAN.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[320.0, 480.0, 380.0, 478.0, 380.0, 478.0, 448.0, 455.0, 515.0, 446.0, 585.0, 458.0, 650.0, 478.0, 650.0, 478.0, 710.0, 480.0, 710.0, 480.0, 710.0, 640.0, 710.0, 640.0, 320.0, 640.0, 320.0, 640.0])));
    dc.draw_geometry(Some(&(nooong::CREAM.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[330.0, 602.0, 330.0, 602.0, 400.0, 584.0, 450.0, 564.0, 480.0, 553.0, 480.0, 553.0, 550.0, 552.0, 550.0, 552.0, 590.0, 566.0, 640.0, 586.0, 700.0, 602.0, 700.0, 602.0, 700.0, 720.0, 700.0, 720.0, 330.0, 720.0, 330.0, 720.0])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (516.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, (516.0 + (m * 40.0))) {
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval(func2.clone(), 29.0, 384.0, 32.0, 32.0, 0.0)));
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 7.0))), &(buddy::shape(func2.clone(), false, &[14.0, 391.0, 28.0, 382.0, 46.0, 379.0])));
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 9.0)), func2.clone()(39.0, 522.0), func2.clone()(52.0, 521.0));
            if !(buddy::lid(art, dc, (516.0 + (m * 46.0)), 539.0, 13.0, buddy::COAL.clone(), 7.0)) {
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha451 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha452 = ((513.0 + (m * 47.0)) + (art.look_x * 4.0)); let _ha453 = (538.0 + (art.look_y * 4.0)); buddy::oval(_ha451, _ha452, _ha453, 11.0, 8.0, (m * 0.35)) }));
            }
        }
    }
    if buddy::shows(art, 515.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[511.0, 417.0, 518.0, 420.0, 526.0, 415.0])));
        buddy::open_mouth(art, dc, 512.0, 572.0, 14.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 8.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[485.0, 577.0, 499.0, 574.0, 509.0, 560.0, 509.0, 560.0, 513.0, 571.0, 527.0, 577.0, 546.0, 573.0])));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[489.0, 551.0, 499.0, 538.0, 512.0, 532.0, 526.0, 538.0, 535.0, 551.0, 528.0, 558.0, 512.0, 559.0, 496.0, 558.0])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 515.0) {
        { let _ha454 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha455 = buddy::ink_fn(art, nooong::CREAM.clone(), 8.0); buddy::write(art, dc, _ha454, "NONG".to_string(), 519.0, 480.0, 48.0, _ha455) };
        { let _ha456 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha457 = buddy::ink_fn(art, nooong::CREAM.clone(), 8.0); buddy::write(art, dc, _ha456, "NOOONG".to_string(), 518.0, 545.0, 48.0, _ha457) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(nooong::CREAM.clone())), None, &({ let _ha458 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha458, 590.0, 900.0) }));
    if (art.sin > 0.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nooong::TAN.clone(), 8.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[496.0, 653.0, 525.0, 654.0, 557.0, 647.0])));
        dc.draw_line(&(buddy::ink_fn(art, nooong::TAN.clone(), 8.0)), buddy::t(art, 466.0, 645.0), buddy::t(art, 483.0, 650.0));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![670.0, 735.0, 800.0];
    for num in array.clone().iter().cloned() {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nooong::CREAM.clone(), 9.0))), &(wolf::poly(false, &[buddy::tb(art, 455.0, num), buddy::tb(art, 485.0, (num - 3.0)), buddy::tb(art, 515.0, (num - 4.0)), buddy::tb(art, 545.0, (num - 3.0)), buddy::tb(art, 575.0, num)])));
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    if !(((art.sin < -(0.2)))) {
        let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                let mut point: Point = (hand + (vector * ((((i) as f64) * 2.5))));
                dc.draw_line(&(cat::line(nooong::TAN.clone(), 1.1)), (point + (way * 4.6)), (point + (way * 0.4)));
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut point: Point = at.clone()((((i) as f64) * 2.0), 6.0);
            if (art.sin > 0.1) {
                dc.draw_line(&(cat::line(nooong::TAN.clone(), 1.1)), cat::p(point.x, (point.y + 1.0)), cat::p(point.x, (point.y - 2.6)));
            }
            { let _o = i; i += 1; _o };
        }
    }
}

