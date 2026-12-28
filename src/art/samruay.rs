#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static HOODIE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#101011".to_string()));
pub static FUR: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8F706B".to_string()));
pub static TAN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F1DBC1".to_string()));
pub static COCOA: LazyLock<Brush> = LazyLock::new(|| wolf::b("#2E221A".to_string()));
pub static BRASS: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFDD4B".to_string()));
pub static RIM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#B3A230".to_string()));
pub static PAD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FAAACB".to_string()));
pub static CORD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#58585A".to_string()));
pub static SKY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#62A3CF".to_string()));
pub static CLAW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E9E0DE".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "SAMRUAY!".to_string();
    buddy::measure(art, 0.142, 0.87, 501.0, 480.0, 940.0, 842.0);
    buddy::stand_square(art);
    art.head_room = 8.0;
    art.round = 29.2;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 295.0, 70.0, 302.0, 130.0, 330.0, 175.0, 374.0, 200.0, 430.0, 206.0, 490.0, 196.0, 545.0, 170.0, 592.0, 138.0, 625.0, 85.0, 648.0, 0.0, 656.0])));
    art.bump = 2.5;
    art.bump_y = 505.0;
    art.bump_r = 10.0;
    buddy::rings(art, &[842.0, 118.0, 806.0, 122.0, 794.0, 142.0, 740.0, 150.0, 690.0, 143.0, 635.0, 120.0]);
    buddy::legs(art, 57.0, 43.0, 44.0);
    buddy::arms(art, 388.0, 665.0, 262.0, 738.0, 38.0, 21.0);
    { let _av = samruay::HOODIE.clone(); art.arm_brush = _av.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    art.leg_brush = samruay::FUR.clone();
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        let mut num: f64 = (art.bd_stride * 0.5);
        p[(4) as usize] -= 4.0;
        p[(18) as usize] -= 7.0;
        p[(19) as usize] += (4.0 * ((num) as f64).sin());
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num2: f64 = (num + (((i) as f64) * std::f64::consts::PI));
                p[((6 + (i * 2))) as usize] = (11.0 * ((num2) as f64).cos());
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((-(6.0) * ((num2) as f64).sin())) as f64);
                { let _o = i; i += 1; _o };
            }
        }
        p[(10) as usize] = 8.0;
        p[(11) as usize] = (-(52.0) - (5.0 * ((art.bd_stride) as f64).sin()));
        p[(12) as usize] = 38.0;
        p[(13) as usize] = (5.0 * ((num) as f64).cos());
        p[(14) as usize] = -(26.0);
        p[(15) as usize] = 34.0;
    } else if ((!(moving) && (act == Act::None)) && (p.clone()[(1) as usize].clone() < -(20.0))) {
        p[(10) as usize] = 5.0;
        p[(11) as usize] = (-(53.0) + (1.0 * (((now * 2.0)) as f64).sin()));
        p[(12) as usize] = 42.0;
    }
}

pub fn build(art: &mut Art) {
    art.samruay_arms = 0;
    buddy::build(art);
}

pub fn sleeve(art: &mut Art, mut shoulder: Point, mut hand: Point, mut way: Vector, mut arm: Vec<Point>) -> Geometry {
    if ({ let _o = art.samruay_arms; art.samruay_arms += 1; _o } == 0) {
        art.samruay_fist = hand;
    }
    return buddy::sleeve(art, shoulder, hand, way, arm.clone());
}

pub fn dollar(dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut size: f64) {
    let mut pen: Pen = cat::line(samruay::RIM.clone(), (0.2 * size));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[0.36, -(0.34), 0.1, -(0.52), -(0.3), -(0.44), -(0.36), -(0.16), 0.0, 0.0, 0.36, 0.16, 0.3, 0.44, -(0.1), 0.52, -(0.38), 0.34])));
    dc.draw_line(&(pen.clone()), at.clone()(0.0, -(0.74)), at.clone()(0.0, 0.74));
}

pub fn coin(mut x: f64, mut y: f64, mut rx: f64, mut ry: f64, mut lean: f64) -> Rc<dyn Fn(f64, f64) -> Point> {
    return { let mut x = x.clone(); let mut y = y.clone(); let mut rx = rx.clone(); let mut ry = ry.clone(); let mut lean = lean.clone(); Rc::new(move |u: f64, v: f64| {cat::p(((x + ((u * rx) * ((lean) as f64).cos())) - ((v * ry) * ((lean) as f64).sin())), ((y + ((u * rx) * ((lean) as f64).sin())) + ((v * ry) * ((lean) as f64).cos())))}) };
}

pub fn add_coin(art: &mut Art, mut depth: f64, mut c: Point, mut rx: f64, mut ry: f64, mut lean: f64) {
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = samruay::coin(c.x, ((-(3.0)) as f64).min(((c.y + 1.5)) as f64), rx, ry, lean);
    let mut top: Rc<dyn Fn(f64, f64) -> Point> = samruay::coin(c.x, ((-(4.5)) as f64).min((c.y) as f64), rx, ry, lean);
    { let _ha556 = Some({ let mut rx = rx.clone(); let mut ry = ry.clone(); let mut top = top.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.draw_geometry(Some(&(samruay::BRASS.clone())), None, &(buddy::oval(top.clone(), 0.0, 0.0, 1.0, 1.0, 0.0)));
    samruay::dollar(dc, top.clone(), (((rx) as f64).min((ry) as f64) + 2.0));
    }) as MoreFn }); wolf::add(art, depth, Some(samruay::RIM.clone()), _ha556, &[buddy::oval(top.clone(), 0.0, 0.0, 1.0, 1.0, 0.0), buddy::oval(at.clone(), 0.0, 0.0, 1.0, 1.0, 0.0)]) };
}

pub fn add_behind(art: &mut Art) {
    { let _ha557 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    if !(((r < 0.4))) {
        let mut num: f64 = (0.25 + (0.75 * ((((((_art.bd_clock * 5.0) + ((i) as f64))) as f64).sin()) as f64).abs()));
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = samruay::coin(x, y, (r * num), r, 0.3);
        let mut geometry: Geometry = buddy::oval(at.clone(), 0.0, 0.0, 1.0, 1.0, 0.0);
        dc.draw_geometry(Some(&(samruay::RIM.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
        dc.draw_geometry(Some(&(samruay::BRASS.clone())), Some(&(cat::line(samruay::RIM.clone(), 0.7))), &(geometry.clone()));
        if (num > 0.5) {
            samruay::dollar(dc, at.clone(), r);
        }
    }
    }) as TrailFn }; buddy::trail(art, 10, 6.0, _ha557) };
}

pub fn add_extras(art: &mut Art) {
    let mut point: Point = buddy::fix(art, 613.0, 320.0, 4.0);
    let mut num: f64 = (5.0 * ((0.0) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64));
    let mut num2: f64 = ((0.7) as f64).max((((art.head_sin) as f64).abs()) as f64);
    { let _ha558 = (if ((art.head_sin < -(0.2))) { 11.9 } else { 12.6 }); let _ha559 = (0.42 * ((if ((art.head_sin < 0.0)) { (-(1.0)) } else { 1.0 }))); samruay::add_coin(art, _ha558, cat::p(point.x, (point.y - num)), (9.6 * num2), 5.4, _ha559) };
    if (art.pose.clone()[(0) as usize].clone() > -(9.0)) {
        let mut num3: f64 = { let _ha560 = art.pose.clone()[(10) as usize].clone(); let _ha561 = (0.0 - art.pose.clone()[(12) as usize].clone()); wolf::near(art, _ha560, _ha561) };
        let mut num4: f64 = ((if ((art.sin < 0.0)) { 1.0 } else { (-(1.0)) }));
        { let _ha564 = { let _ha562 = (art.samruay_fist.x + ((num4 * 3.4) * ((art.sin) as f64).abs())); let _ha563 = (art.samruay_fist.y - 4.6); cat::p(_ha562, _ha563) }; samruay::add_coin(art, (if ((num3 > -(8.0))) { 16.8 } else { ((num3 + 0.8)) }), _ha564, 7.6, 5.4, (0.5 * num4)) };
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut geometry: Geometry = buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 502.0, 488.0, 145.0, 116.0, 0.0);
    dc.draw_geometry(Some(&(samruay::TAN.clone())), None, &(geometry.clone()));
    dc.push_clip(&(geometry.clone()));
    dc.draw_geometry(Some(&(samruay::FUR.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[340.0, 490.0, 360.0, 474.0, 388.0, 456.0, 424.0, 447.0, 452.0, 455.0, 466.0, 479.0, 456.0, 503.0, 424.0, 511.0, 392.0, 526.0, 370.0, 550.0, 370.0, 550.0, 340.0, 540.0])));
    dc.draw_geometry(Some(&(samruay::FUR.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[664.0, 490.0, 644.0, 474.0, 616.0, 456.0, 580.0, 447.0, 544.0, 455.0, 525.0, 482.0, 534.0, 508.0, 575.0, 513.0, 612.0, 524.0, 642.0, 548.0, 642.0, 548.0, 664.0, 540.0])));
    dc.draw_geometry(Some(&(samruay::FUR.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[474.0, 360.0, 474.0, 360.0, 530.0, 360.0, 530.0, 360.0, 536.0, 390.0, 556.0, 408.0, 556.0, 408.0, 524.0, 408.0, 501.0, 390.0, 501.0, 390.0, 503.0, 416.0, 503.0, 416.0, 484.0, 396.0])));
    let mut array: Vec<f64> = vec![439.0, 553.0];
    for num in array.clone().iter().cloned() {
        if (buddy::shows(art, num) && !(buddy::lid(art, dc, num, 480.0, 18.0, samruay::COCOA.clone(), 8.0))) {
            dc.draw_geometry(Some(&(samruay::COCOA.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, num, 480.0, 12.0, 16.0, 0.0)));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha565 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha566 = ((num + 3.0) + (art.look_x * 4.0)); let _ha567 = (474.0 + (art.look_y * 4.0)); buddy::oval(_ha565, _ha566, _ha567, 3.0, 4.0, 0.0) }));
        }
    }
    if buddy::shows(art, 496.0) {
        dc.draw_geometry(Some(&(samruay::COCOA.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 495.0, 489.0, 7.0, 6.0, 0.0)));
        let mut open: f64 = (1.0 + (0.3 * art.mouth));
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut open = open.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, x, (512.0 + (((y - 512.0)) * open))) }}) };
        let mut pen: Pen = buddy::ink_fn(art, samruay::COCOA.clone(), 6.0);
        dc.draw_geometry(Some(&(samruay::PAD.clone())), Some(&(pen.clone())), &(buddy::shape(at.clone(), true, &[480.0, 512.0, 480.0, 512.0, 495.0, 503.0, 495.0, 503.0, 511.0, 512.0, 511.0, 512.0, 508.0, 528.0, 496.0, 537.0, 484.0, 528.0])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[470.0, 511.0, 483.0, 511.0, 495.0, 503.0, 495.0, 503.0, 508.0, 511.0, 520.0, 511.0])));
    }
    dc.pop();
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, samruay::CORD.clone(), 4.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[372.0, 800.0, 440.0, 806.0, 501.0, 807.0, 562.0, 806.0, 630.0, 800.0])));
    if (art.sin > 0.0) {
        dc.draw_line(&(buddy::ink_fn(art, samruay::CORD.clone(), 4.0)), buddy::t(art, 501.0, 826.0), buddy::t(art, 501.0, 850.0));
    }
    let mut pen: Pen = buddy::ink_fn(art, samruay::CORD.clone(), 5.0);
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[483.0, 640.0, 474.0, 660.0, 473.0, 675.0, 477.0, 694.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[519.0, 640.0, 534.0, 660.0, 542.0, 680.0, 545.0, 699.0])));
    dc.draw_geometry(Some(&(samruay::CORD.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 477.0, 696.0, 7.0, 6.0, 0.0)));
    dc.draw_geometry(Some(&(samruay::CORD.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 545.0, 701.0, 7.0, 6.0, 0.0)));
    let mut pen2: Pen = buddy::ink_fn(art, samruay::SKY.clone(), 7.0);
    dc.draw_geometry(None, Some(&(pen2.clone())), &(wolf::poly(false, &[buddy::t(art, 392.0, 674.0), buddy::t(art, 402.0, 694.0), buddy::t(art, 420.0, 678.0), buddy::t(art, 436.0, 686.0), buddy::t(art, 424.0, 696.0), buddy::t(art, 410.0, 696.0)])));
    dc.draw_line(&(pen2.clone()), buddy::t(art, 424.0, 670.0), buddy::t(art, 456.0, 668.0));
    dc.draw_line(&(pen2.clone()), buddy::t(art, 446.0, 660.0), buddy::t(art, 428.0, 684.0));
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, samruay::CORD.clone(), 4.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, false, &[372.0, 800.0, 440.0, 806.0, 501.0, 807.0, 562.0, 806.0, 630.0, 800.0])));
    if (art.sin < 0.0) {
        { let _ha568 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; let _ha569 = buddy::ink_fn(art, samruay::SKY.clone(), 7.0); buddy::write(art, dc, _ha568, "SAMRUAY".to_string(), 505.0, 725.0, 34.0, _ha569) };
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut point: Point = ((hand + (vector * ((((i) as f64) * 3.0)))) + (way * ((art.hand_r * 0.75))));
            dc.draw_geometry(Some(&(samruay::CLAW.clone())), Some(&(cat::line(samruay::FUR.clone(), 0.4))), &(wolf::cone(point, 1.3, ((point + (way * 3.4)) + ((vector * ((i) as f64)) * 0.6)), 0.3)));
            { let _o = i; i += 1; _o };
        }
    }
    dc.draw_geometry(Some(&(samruay::FUR.clone())), None, &({ let _ha570 = art.hand_r; let _ha571 = art.hand_r; wolf::cone((hand + (way * 0.3)), _ha570, (hand - (way * 0.8)), _ha571) }));
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    if (sole > 0.5) {
        dc.draw_geometry(Some(&(samruay::PAD.clone())), None, &(buddy::oval(at.clone(), 0.0, 1.4, 2.6, 2.0, 0.0)));
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                dc.draw_geometry(Some(&(samruay::PAD.clone())), None, &(buddy::oval(at.clone(), (((i) as f64) * 2.8), (-(2.4) + (0.7 * ((((i) as f64)) as f64).abs())), 1.0, 1.2, 0.0)));
                { let _o = i; i += 1; _o };
            }
        }
    }
}

