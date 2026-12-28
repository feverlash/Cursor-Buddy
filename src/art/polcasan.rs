#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static BLACK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#2D2D2D".to_string()));
pub static INK2: LazyLock<Brush> = LazyLock::new(|| wolf::b("#232320".to_string()));
pub static SPOUT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8BB4E0".to_string()));
pub static FOAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D5E8FA".to_string()));
pub static SHADE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D6D7D9".to_string()));
pub static PLUME: LazyLock<Vec<f64>> = LazyLock::new(|| vec![497.0, 385.0, 480.0, 376.0, 478.0, 352.0, 472.0, 336.0, 445.0, 328.0, 424.0, 312.0, 416.0, 294.0, 424.0, 270.0, 449.0, 261.0, 476.0, 273.0, 506.0, 300.0, 506.0, 300.0, 540.0, 293.0, 563.0, 301.0, 571.0, 318.0, 560.0, 336.0, 536.0, 341.0, 521.0, 346.0, 517.0, 362.0, 515.0, 376.0]);

pub fn init(art: &mut Art) {
    art.shout = "POLCASAN!".to_string();
    buddy::measure(art, 0.142, 0.87, 496.0, 510.0, 970.0, 868.0);
    buddy::stand_square(art);
    art.head_room = 14.0;
    art.round = 27.6;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 354.0, 70.0, 365.0, 130.0, 396.0, 172.0, 445.0, 192.0, 500.0, 192.0, 545.0, 178.0, 590.0, 148.0, 626.0, 100.0, 652.0, 50.0, 662.0, 0.0, 665.0])));
    art.bump = 3.0;
    art.bump_y = 575.0;
    art.bump_r = 9.0;
    buddy::rings(art, &[868.0, 105.0, 830.0, 128.0, 780.0, 139.0, 720.0, 130.0, 660.0, 106.0]);
    buddy::legs(art, 66.0, 42.0, 48.0);
    buddy::arms(art, 385.0, 690.0, 378.0, 800.0, 38.0, 18.0);
    art.hand_x = 6.0;
    art.bd_skin = polcasan::BLACK.clone();
    { let _av = wolf::SNOW.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = (art.bd_go * ((4.0 + (3.0 * (((now * 6.0)) as f64).sin()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(0) as usize] = -(12.0);
        p[(1) as usize] = (-(24.0) + (2.0 * (((now * 6.0)) as f64).sin()));
        p[(4) as usize] = 12.0;
        p[(5) as usize] = (-(48.0) - (2.0 * (((now * 6.0)) as f64).sin()));
        p[(18) as usize] = (-(6.0) + (6.0 * (((now * 6.0)) as f64).cos()));
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((6 + (i * 2))) as usize] = -(28.0);
                p[((7 + (i * 2))) as usize] = (-(11.0) + (6.0 * ((((now * 14.0) + (((i) as f64) * std::f64::consts::PI))) as f64).sin()));
                p[((10 + (i * 3))) as usize] = (2.0 + (6.0 * (((now * 6.0)) as f64).cos()));
                p[((11 + (i * 3))) as usize] = (-(22.0) - (8.0 * (((now * 6.0)) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 31.0;
                { let _o = i; i += 1; _o };
            }
        }
    } else if ((!(moving) && (act == Act::None)) && (p.clone()[(1) as usize].clone() < -(20.0))) {
        p[(13) as usize] = 6.0;
        p[(14) as usize] = (-(54.0) + (1.5 * (((now * 5.0)) as f64).sin()));
        p[(15) as usize] = (40.0 + (2.5 * (((now * 5.0)) as f64).sin()));
    }
}

pub fn add_behind(art: &mut Art) {
    let mut beat: f64 = ((5.0 * art.bd_go) * (((art.bd_clock * 14.0)) as f64).sin());
    let mut turn: f64 = (-(1.25) * buddy::aside(art));
    let mut reach: f64 = (1.0 + (0.35 * buddy::aside(art)));
    let mut wag: f64 = (art.pose.clone()[(16) as usize].clone() * 0.13);
    let mut func: Rc<dyn Fn(f64, f64, f64) -> Point> = { let mut beat = beat.clone(); let mut turn = turn.clone(); let mut reach = reach.clone(); let mut wag = wag.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64, w: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, (((_snap.bd_b.clone()[(0) as usize].clone() - 10.0) - ((u * reach) * ((turn) as f64).cos())) - (w * ((turn) as f64).sin())), ((-(3.0)) as f64).min((((_snap.bd_b.clone()[(1) as usize].clone() - v) - ((beat * u) / 25.0))) as f64), ((((u * reach) * ((turn) as f64).sin()) - (w * ((turn) as f64).cos())) + ((wag * u) * 0.08)), 0.3) }}) };
    let mut depth: f64 = (wolf::near(art, (-(24.0) * ((turn) as f64).cos()), (24.0 * ((turn) as f64).sin())) - 2.0);
    wolf::add(art, depth, Some(polcasan::BLACK.clone()), None, &[wolf::cone(func.clone()(-(3.0), 4.0, 0.0), 8.0, func.clone()(18.0, 5.0, 0.0), 3.0), wolf::cone(func.clone()(18.0, 5.0, 0.0), 3.0, func.clone()(26.0, 16.0, 5.0), 1.0), wolf::cone(func.clone()(18.0, 5.0, 0.0), 3.0, func.clone()(29.0, 1.0, -(5.0)), 1.3)]);
    let mut fin: Vec<Point> = vec![{ let _ha487 = buddy::up(art, 655.0); let _ha488 = (-(8.0) * buddy::aside(art)); buddy::at(art, _ha487, -(10.0), _ha488, 0.3) }, { let _ha489 = buddy::up(art, 665.0); let _ha490 = (-(24.0) + (10.0 * buddy::aside(art))); let _ha491 = (-(25.0) * buddy::aside(art)); buddy::at(art, _ha489, _ha490, _ha491, 0.3) }, { let _ha492 = buddy::up(art, 690.0); let _ha493 = (-(27.0) + (13.0 * buddy::aside(art))); let _ha494 = (-(29.0) * buddy::aside(art)); buddy::at(art, _ha492, _ha493, _ha494, 0.3) }, { let _ha495 = buddy::up(art, 745.0); let _ha496 = (-(10.0) * buddy::aside(art)); buddy::at(art, _ha495, -(13.0), _ha496, 0.3) }];
    let mut num: f64 = wolf::near(art, -(20.0), 0.0);
    let mut geometry: Geometry = wolf::bent(true, &[fin.clone()[(0) as usize].clone(), wolf::mid(fin.clone()[(0) as usize].clone(), fin.clone()[(1) as usize].clone(), 0.6), fin.clone()[(2) as usize].clone(), wolf::mid(fin.clone()[(2) as usize].clone(), fin.clone()[(3) as usize].clone(), 0.35), fin.clone()[(3) as usize].clone(), fin.clone()[(3) as usize].clone(), fin.clone()[(0) as usize].clone()]);
    { let _ha497 = Some({ let mut fin = fin.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    let mut point: Point = wolf::mid(wolf::mid(fin.clone()[(0) as usize].clone(), fin.clone()[(3) as usize].clone(), 0.4), fin.clone()[(2) as usize].clone(), 0.55);
    let mut pen: Pen = cat::line(wolf::SNOW.clone(), 0.9);
    dc.draw_line(&(pen.clone()), cat::p((point.x - 3.0), (point.y - 2.4)), cat::p((point.x + 1.2), (point.y + 2.4)));
    dc.draw_line(&(pen.clone()), cat::p((point.x + 2.4), (point.y - 2.6)), cat::p((point.x - 1.2), (point.y + 2.8)));
    dc.draw_line(&(pen.clone()), cat::p((point.x - 0.4), point.y), cat::p((point.x + 3.0), (point.y + 1.4)));
    }) as MoreFn }); wolf::add(art, (if ((num > 0.0)) { ((0.5 * num)) } else { (-(3.0)) }), Some(polcasan::INK2.clone()), _ha497, &[geometry.clone()]) };
    if !(((art.bd_go > 0.05))) {
        return;
    }
    { let _ha498 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_opacity(_art.bd_go);
    {
        let mut i: i32 = 0;
        while (i < 3) {
            let mut num2: f64 = ((((_art.bd_clock * 0.9) + (((i) as f64) / 3.0))) % 1.0);
            dc.push_opacity((1.0 - num2));
            dc.draw_ellipse(None, Some(&(cat::line(polcasan::SPOUT.clone(), 1.8))), cat::p(0.0, (2.0 + _art.rise)), (22.0 + (24.0 * num2)), (5.0 + (6.0 * num2)));
            dc.pop();
            { let _o = i; i += 1; _o };
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, -(60.0), None, _ha498, &[]) };
}

pub fn add_extras(art: &mut Art) {
    let mut puff: f64 = (((0.6 * ((0.0) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64)) + (0.03 * (((art.bd_clock * 3.0)) as f64).sin())) + ((art.bd_go * 0.25) * (((((art.bd_clock * 8.0)) as f64).sin()) as f64).abs()));
    let mut jet: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, 497.0, 497.0, 380.0, 5.0, 0.6, 0.0);
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut puff = puff.clone(); let mut jet = jet.clone(); Rc::new(move |x: f64, y: f64| {jet.clone()(x, (380.0 + (((y - 380.0)) * ((1.0 + (0.35 * puff))))))}) };
    { let _ha499 = (if ((art.head_sin > -(0.3))) { 12.4 } else { 11.9 }); wolf::add(art, _ha499, Some(polcasan::SPOUT.clone()), None, &[buddy::shape(func.clone(), true, &(polcasan::PLUME.clone()))]) };
    if (art.bd_go > 0.1) {
        let mut top: Point = func.clone()(500.0, 290.0);
        { let _ha500 = Some({ let mut top = top.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        dc.push_opacity(_art.bd_go);
        {
            let mut i: i32 = 0;
            while (i < 10) {
                let mut num3: f64 = ((((_art.bd_clock * 1.6) + (((i) as f64) * 0.1))) % 1.0);
                let mut x: f64 = ((top.x + (((((if (((i % 2) == 0)) { 1 } else { (-(1)) }))) as f64) * ((3.0 + (15.0 * num3))))) - ((_art.cos * 12.0) * num3));
                let mut y: f64 = ((top.y - (((34.0 * num3) * ((1.0 - num3))) * 1.6)) + ((16.0 * num3) * num3));
                let mut num4: f64 = (2.6 * ((1.0 - (0.6 * num3))));
                dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, cat::p(x, y), (num4 + 0.9), (num4 + 0.9));
                dc.draw_ellipse(Some(&((if (((i % 3) == 0)) { polcasan::FOAM.clone() } else { polcasan::SPOUT.clone() }))), None, cat::p(x, y), num4, num4);
                { let _o = i; i += 1; _o };
            }
        }
        dc.pop();
        }) as MoreFn }); wolf::add(art, 13.0, None, _ha500, &[]) };
    }
    {
        let mut num: i32 = 0;
        while (num < 2) {
            let mut m: f64 = ((((if ((num == 0)) { 1 } else { (-(1)) }))) as f64);
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let _ha501 = (0.3 * art.ear.clone()[(num) as usize].clone()); buddy::side(art, (496.0 - (m * 134.0)), (496.0 - (m * 110.0)), 430.0, -(1.0), 0.7, _ha501) };
            wolf::add(art, 11.7, Some(wolf::SNOW.clone()), None, &[buddy::oval(at.clone(), (496.0 - (m * 134.0)), 402.0, 52.0, 58.0, 0.0)]);
            let mut num2: f64 = (496.0 - (m * 235.0));
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha502 = ((0.6 * ((-(0.25)) as f64).max((art.ear.clone()[(num) as usize].clone()) as f64)) + ((art.bd_go * 0.25) * (((art.bd_clock * 12.0)) as f64).sin())); buddy::side(art, num2, (496.0 - (m * 180.0)), 490.0, -(2.0), 0.62, _ha502) };
            let mut at2: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((496.0 - (m * ((496.0 - x)))), y)}) };
            { let _ha503 = buddy::side_depth(art, num2); wolf::add(art, _ha503, Some(polcasan::INK2.clone()), None, &[buddy::shape(at2.clone(), true, &[332.0, 442.0, 300.0, 456.0, 262.0, 460.0, 228.0, 455.0, 215.0, 464.0, 222.0, 488.0, 246.0, 511.0, 285.0, 524.0, 318.0, 531.0, 334.0, 500.0])]) };
            { let _o = num; num += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[496.0, 442.0, 555.0, 449.0, 607.0, 470.0, 648.0, 510.0, 668.0, 555.0, 664.0, 595.0, 640.0, 626.0, 600.0, 652.0, 600.0, 652.0, 600.0, 700.0, 600.0, 700.0, 392.0, 700.0, 392.0, 700.0, 392.0, 652.0, 392.0, 652.0, 352.0, 626.0, 326.0, 595.0, 321.0, 555.0, 342.0, 510.0, 383.0, 470.0, 435.0, 449.0])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (496.0 + (m * x)), y) }}) };
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, (496.0 + (m * 57.0))) {
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape(at.clone(), true, &[88.0, 403.0, 82.0, 391.0, 68.0, 387.0, 42.0, 397.0, 23.0, 412.0, 25.0, 424.0, 46.0, 428.0, 74.0, 421.0])));
            if !(buddy::lid(art, dc, (487.0 + (m * 57.0)), 555.0, 20.0, buddy::COAL.clone(), 8.0)) {
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (487.0 + (m * 57.0)), 554.0, 15.0, 22.0, 0.0)));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha504 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha505 = ((484.0 + (m * 57.0)) + (art.look_x * 4.0)); let _ha506 = (545.0 + (art.look_y * 5.0)); buddy::oval(_ha504, _ha505, _ha506, 5.0, 7.0, 0.0) }));
            }
        }
        dc.draw_geometry(Some(&(polcasan::SHADE.clone())), None, &(buddy::shape(at.clone(), true, &[98.0, 463.0, 98.0, 463.0, 92.0, 475.0, 83.0, 483.0, 98.0, 488.0, 120.0, 475.0, 120.0, 475.0])));
    }
    if buddy::shows(art, 484.0) {
        buddy::open_mouth(art, dc, 484.0, 582.0, 15.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[464.0, 586.0, 476.0, 583.0, 484.0, 570.0, 484.0, 570.0, 491.0, 583.0, 502.0, 587.0])));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 483.0, 567.0, 12.0, 7.0, 0.0)));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 496.0) {
        { let _ha507 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha508 = buddy::ink_fn(art, polcasan::SPOUT.clone(), 7.0); buddy::write(art, dc, _ha507, "POLCASAN".to_string(), 500.0, 500.0, 38.0, _ha508) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, polcasan::SHADE.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[440.0, 660.0, 412.0, 720.0, 401.0, 775.0, 412.0, 822.0, 450.0, 844.0, 495.0, 848.0, 540.0, 844.0, 562.0, 822.0, 566.0, 775.0, 556.0, 720.0, 535.0, 660.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, polcasan::SHADE.clone(), 5.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[425.0, 668.0, 460.0, 675.0, 495.0, 677.0, 530.0, 675.0, 565.0, 668.0])));
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(polcasan::BLACK.clone())), None, &({ let _ha509 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha509, 600.0, 920.0) }));
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut point: Point = (hand + (vector * ((((i) as f64) * 2.4))));
            dc.draw_line(&(cat::line(polcasan::SHADE.clone(), 1.1)), (point + (way * 4.0)), (point + (way * 0.6)));
            { let _o = i; i += 1; _o };
        }
    }
}

