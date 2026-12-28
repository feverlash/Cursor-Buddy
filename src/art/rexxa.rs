#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static TEAL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6FC1BC".to_string()));
pub static SHADE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#4F9C98".to_string()));
pub static DEEP2: LazyLock<Brush> = LazyLock::new(|| wolf::b("#1F5A66".to_string()));
pub static FIN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#3F8A9C".to_string()));
pub static YELLOW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F0EB72".to_string()));
pub static BROWN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#623F27".to_string()));
pub static IRIS: LazyLock<Brush> = LazyLock::new(|| wolf::b("#5B3D2B".to_string()));
pub static ORANGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C27F43".to_string()));
pub static FOAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#BFE9F2".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "REXXA!".to_string();
    buddy::measure(art, 0.155, 0.87, 477.0, 490.0, 935.0, 845.0);
    buddy::stand_square(art);
    art.steady_arms = true;
    art.face_you = 0.7;
    art.head_room = 4.0;
    art.round = 23.8;
    art.deep = 0.95;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 337.0, 60.0, 346.0, 108.0, 380.0, 140.0, 432.0, 152.0, 490.0, 144.0, 548.0, 112.0, 598.0, 60.0, 629.0, 0.0, 638.0])));
    art.bump = 6.5;
    art.bump_y = 562.0;
    art.bump_r = 11.0;
    buddy::rings(art, &[845.0, 74.0, 800.0, 98.0, 750.0, 104.0, 700.0, 90.0, 670.0, 71.0, 625.0, 69.0]);
    buddy::legs(art, 49.0, 47.0, 47.0);
    buddy::arms(art, 400.0, 705.0, 362.0, 805.0, 27.0, 18.0);
    { let _av = rexxa::TEAL.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.bd_skin = _av };
    art.body_brush = rexxa::BROWN.clone();
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = (art.bd_go * ((8.0 + (2.5 * (((now * 6.0)) as f64).sin()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        let mut num: f64 = (((now * 6.0)) as f64).sin();
        p[(6) as usize] = 10.0;
        p[(8) as usize] = -(10.0);
        { let _av = 0.0; p[(9) as usize] = _av; p[(7) as usize] = _av };
        p[(1) as usize] = -(25.0);
        p[(2) as usize] = 1.0;
        p[(3) as usize] = -(43.0);
        p[(4) as usize] = (2.0 + (2.0 * num));
        p[(5) as usize] = -(59.0);
        p[(10) as usize] = 9.0;
        p[(13) as usize] = -(9.0);
        p[(11) as usize] = (-(36.0) - (6.0 * num));
        p[(14) as usize] = (-(36.0) + (6.0 * num));
        { let _av = 32.0; p[(15) as usize] = _av; p[(12) as usize] = _av };
        p[(19) as usize] += (4.0 * num);
    }
}

pub fn add_behind(art: &mut Art) {
    let mut num: f64 = (art.pose.clone()[(16) as usize].clone() * 0.1);
    let mut a: Point = buddy::at(art, 4.0, -(12.0), 0.0, 0.3);
    let mut a2: Point = buddy::at(art, -(3.0), -(19.0), (-(12.0) - (num * 0.5)), 0.3);
    let mut point: Point = buddy::at(art, 6.0, -(25.0), (-(21.0) - num), 0.3);
    a.y = ((a.y) as f64).min((-(7.0)) as f64);
    a2.y = ((a2.y) as f64).min((-(6.0)) as f64);
    point.y = ((point.y) as f64).min((-(5.0)) as f64);
    { let _ha548 = (wolf::near(art, -(20.0), -(8.0)) - 1.0); wolf::add(art, _ha548, Some(rexxa::TEAL.clone()), None, &[wolf::cone(a, 7.0, a2, 5.6), wolf::cone(a2, 5.6, point, 3.6)]) };
    {
        let mut i: i32 = 0;
        while (i < 4) {
            let mut num2: f64 = (31.0 - (7.2 * ((i) as f64)));
            let mut root: Point = buddy::at(art, (num2 + 3.4), -(11.5), 0.0, 0.2);
            let mut low: Point = buddy::at(art, (num2 - 3.0), -(12.5), 0.0, 0.2);
            let mut tip: Point = buddy::at(art, (num2 - 2.2), -(20.5), 0.0, 0.2);
            let mut num3: f64 = (((art.sin) as f64).abs() * 2.6);
            let mut point2: Point = buddy::at(art, num2, -(12.0), (0.0 - num3), 0.2);
            let mut point3: Point = buddy::at(art, num2, -(12.0), num3, 0.2);
            { let _ha549 = ((wolf::near(art, -(13.0), 0.0) + 0.4) - (0.05 * ((i) as f64))); let _ha550 = Some({ let mut root = root.clone(); let mut low = low.clone(); let mut tip = tip.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.draw_geometry(Some(&(rexxa::FIN.clone())), None, &(wolf::poly(true, &[root, wolf::mid(tip, low, 0.15), wolf::mid(root, low, 0.45)])));
            dc.draw_line(&(cat::line(rexxa::DEEP2.clone(), 0.7)), wolf::mid(root, low, 0.45), tip);
            }) as MoreFn }); wolf::add(art, _ha549, Some(rexxa::YELLOW.clone()), _ha550, &[wolf::poly(true, &[root, tip, low]), wolf::poly(true, &[root, point2, low, point3])]) };
            { let _o = i; i += 1; _o };
        }
    }
    if (art.bd_go > 0.03) {
        rexxa::add_board(art);
    }
}

pub fn add_board(art: &mut Art) {
    let mut num: f64 = (2.0 * ((((art.bd_clock * 6.0) + 0.8)) as f64).sin());
    let mut p: Vec<Point> = Vec::new();
    let mut stripe: Vec<Point> = Vec::new();
    let mut num2: f64 = ((1.0) as f64).min(((art.bd_go * 1.4)) as f64);
    {
        let mut i: i32 = 0;
        while (i < 40) {
            let mut num3: f64 = ((((i) as f64) * std::f64::consts::PI) / 20.0);
            let mut num4: f64 = ((33.0 * num2) * ((num3) as f64).cos());
            let mut num5: f64 = ((0.0) as f64).max((((num3) as f64).cos()) as f64);
            let mut y: f64 = ((3.2 - ((5.0 * num5) * num5)) - ((num * ((num3) as f64).cos()) * 0.6));
            p.push(cat::see(art, num4, y, ((11.0 * num2) * ((num3) as f64).sin()), 1.0));
            stripe.push(cat::see(art, (num4 * 0.86), y, (3.0 * ((num3) as f64).sin()), 1.0));
            { let _o = i; i += 1; _o };
        }
    }
    let mut list: Vec<Point> = p.clone().to_vec();
    for item in p.clone().iter().cloned() {
        list.push(cat::p(item.x, (item.y + 2.2)));
    }
    { let _ha551 = Some({ let mut p = p.clone(); let mut stripe = stripe.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.draw_geometry(Some(&(rexxa::YELLOW.clone())), None, &(wolf::poly(true, &(p.clone()))));
    dc.draw_geometry(Some(&(rexxa::ORANGE.clone())), None, &(wolf::poly(true, &(stripe.clone()))));
    }) as MoreFn }); wolf::add(art, -(60.0), Some(rexxa::FIN.clone()), _ha551, &[buddy::hull(list.clone())]) };
    { let _ha552 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_opacity(_art.bd_go);
    {
        let mut j: i32 = 0;
        while (j < 10) {
            let mut num6: f64 = ((((_art.bd_clock * 2.2) + (((j) as f64) * 0.37))) % 1.0);
            let mut x: f64 = (-(28.0) - (20.0 * num6));
            let mut y2: f64 = (6.0 - (((14.0 + (5.0 * ((((j % 3))) as f64)))) * (((std::f64::consts::PI * ((0.15 + (0.8 * num6))))) as f64).sin()));
            let mut center: Point = cat::see(_art, x, y2, (9.0 * (((((j) as f64) * 1.9)) as f64).sin()), 1.0);
            let mut num7: f64 = (3.4 * ((1.0 - (0.7 * num6))));
            dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, center, (num7 + 1.0), (num7 + 1.0));
            dc.draw_ellipse(Some(&(rexxa::FOAM.clone())), None, center, num7, num7);
            { let _o = j; j += 1; _o };
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, -(61.0), None, _ha552, &[]) };
}

pub fn add_extras(art: &mut Art) {
    let mut a: Point = buddy::fix(art, 461.0, 346.0, 0.0);
    let mut point: Point = buddy::fix(art, 493.0, 346.0, 0.0);
    let mut num: f64 = ((2.2) as f64).max((((((point.x - a.x)) as f64).abs() / 2.0)) as f64);
    let mut point2: Point = wolf::mid(a, point, 0.5);
    let mut point3: Point = { let _ha553 = (-(2.0) - (3.0 * ((0.0) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64))); buddy::fix(art, 476.0, 303.0, _ha553) };
    wolf::add(art, 11.6, Some(rexxa::DEEP2.clone()), None, &[wolf::bent(true, &[cat::p((point2.x - num), (point2.y + 3.0)), cat::p((point2.x - (num * 0.7)), (point2.y - 4.0)), point3, cat::p((point2.x + (num * 0.9)), (point2.y - 4.0)), cat::p((point2.x + num), (point2.y + 3.0))])]);
    if (art.head_sin > -(0.75)) {
        let mut c: Point = buddy::fix(art, 436.0, 362.0, 9.0);
        let mut w: f64 = ((0.55) as f64).max((art.head_sin) as f64);
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut c = c.clone(); let mut w = w.clone(); Rc::new(move |x: f64, y: f64| {cat::p((c.x + ((((x - 436.0)) * 0.155) * w)), (c.y + (((y - 362.0)) * 0.155)))}) };
        wolf::add(art, 12.5, Some(rexxa::YELLOW.clone()), None, &[buddy::shape(at.clone(), true, &[383.0, 382.0, 386.0, 374.0, 402.0, 362.0, 397.0, 352.0, 415.0, 345.0, 430.0, 348.0, 455.0, 332.0, 469.0, 334.0, 464.0, 346.0, 486.0, 350.0, 485.0, 361.0, 455.0, 364.0, 447.0, 368.0, 453.0, 380.0, 444.0, 390.0, 430.0, 384.0, 424.0, 374.0, 400.0, 384.0])]);
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (477.0 + (m * x)), y) }}) };
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if (buddy::shows(art, (477.0 + (m * 82.0))) && !(buddy::lid(art, dc, (477.0 + (m * 84.0)), 492.0, 32.0, rexxa::IRIS.clone(), 8.0))) {
            let mut geometry: Geometry = buddy::shape(at.clone(), true, &[38.0, 512.0, 40.0, 486.0, 58.0, 456.0, 92.0, 444.0, 120.0, 450.0, 127.0, 470.0, 114.0, 512.0, 80.0, 537.0]);
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(geometry.clone()));
            dc.push_clip(&(geometry.clone()));
            let mut num: f64 = ((477.0 + (m * 72.0)) + (art.look_x * 4.0));
            dc.draw_geometry(Some(&(rexxa::IRIS.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, num, 494.0, 31.0, 40.0, 0.0)));
            dc.draw_geometry(Some(&(rexxa::FIN.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (num - (m * 2.0)), 512.0, 17.0, 23.0, 0.0)));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (num - (m * 1.0)), 478.0, 19.0, 0.35, 4)));
            dc.pop();
        }
    }
    if (!(art.closed) && !(art.swirl)) {
        dc.draw_geometry(Some(&(rexxa::TEAL.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[392.0, 541.0, 392.0, 541.0, 430.0, 510.0, 477.0, 501.0, 524.0, 510.0, 560.0, 541.0, 560.0, 541.0, 540.0, 580.0, 477.0, 590.0, 414.0, 580.0])));
    }
    if buddy::shows(art, 477.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, rexxa::SHADE.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[392.0, 541.0, 430.0, 510.0, 477.0, 501.0, 524.0, 510.0, 560.0, 541.0])));
        dc.draw_geometry(Some(&(rexxa::SHADE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 456.0, 544.0, 9.0, 5.0, -(0.9))));
        dc.draw_geometry(Some(&(rexxa::SHADE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 491.0, 544.0, 9.0, 5.0, 0.9)));
        buddy::open_mouth(art, dc, 474.0, 568.0, 14.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, rexxa::DEEP2.clone(), 5.0))), &(wolf::poly(false, &[buddy::f(art, 463.0, 575.0), buddy::f(art, 475.0, 560.0), buddy::f(art, 483.0, 572.0)])));
    }
    if buddy::shows(art, 362.0) {
        dc.draw_geometry(Some(&(rexxa::SHADE.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 362.0, 559.0, 11.0, 0.5, 5)));
        dc.draw_geometry(Some(&(rexxa::SHADE.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 358.0, 539.0, 6.0, 0.5, 5)));
        dc.draw_geometry(Some(&(rexxa::SHADE.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 383.0, 563.0, 6.0, 0.5, 5)));
        dc.draw_geometry(Some(&(rexxa::SHADE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 344.0, 551.0, 4.0, 4.0, 0.0)));
        dc.draw_geometry(Some(&(rexxa::SHADE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 379.0, 542.0, 3.0, 3.0, 0.0)));
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::t(&mut _sc, (477.0 + (m * x)), y) }}) };
        dc.draw_geometry(Some(&(rexxa::TEAL.clone())), None, &(buddy::shape(at.clone(), true, &[104.0, 818.0, 104.0, 818.0, 62.0, 826.0, 10.0, 852.0, 10.0, 852.0, 10.0, 880.0, 110.0, 880.0, 110.0, 880.0])));
    }
    if (art.sin > 0.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, rexxa::TEAL.clone(), 18.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[482.0, 714.0, 456.0, 718.0, 442.0, 738.0, 450.0, 760.0, 480.0, 758.0])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, rexxa::ORANGE.clone(), 18.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[472.0, 744.0, 496.0, 734.0, 511.0, 744.0, 504.0, 770.0, 471.0, 784.0])));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    if (art.sin < -(0.3)) {
        { let _ha554 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; let _ha555 = buddy::ink_fn(art, rexxa::DEEP2.clone(), 4.0); buddy::write(art, dc, _ha554, "REXXA".to_string(), 428.0, 730.0, 20.0, _ha555) };
    }
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::tb(&mut _sc, (477.0 + (m * x)), y) }}) };
        dc.draw_geometry(Some(&(rexxa::TEAL.clone())), None, &(buddy::shape(at.clone(), true, &[104.0, 818.0, 104.0, 818.0, 62.0, 826.0, 10.0, 852.0, 10.0, 852.0, 10.0, 880.0, 110.0, 880.0, 110.0, 880.0])));
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    if !(((art.sin < -(0.2)))) {
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                let mut point: Point = at.clone()((((i) as f64) * 3.3), 6.4);
                dc.draw_rounded_rectangle(Some(&(wolf::SNOW.clone())), None, Rect::new((point.x - 1.4), (point.y - 2.2), 2.8, 4.6), 1.1, 1.1);
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut point: Point = ((hand + ((vector * ((i) as f64)) * 2.5)) + (way * ((3.9 - (0.6 * ((((i) as i32).abs()) as f64))))));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[((point - (vector * 1.2)) - (way * 2.0)), ((point + (vector * 1.2)) - (way * 2.0)), (point + (way * 0.6))])));
            { let _o = i; i += 1; _o };
        }
    }
}

