#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static LIME: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6CBF6A".to_string()));
pub static VIOLET: LazyLock<Brush> = LazyLock::new(|| wolf::b("#593F98".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#BE1E2D".to_string()));
pub static ICE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CDD7E9".to_string()));
pub static CARROT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F58A27".to_string()));
pub static BUTTON: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFCE34".to_string()));
pub static TWIG: LazyLock<Brush> = LazyLock::new(|| wolf::b("#53372B".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "MOMO!".to_string();
    buddy::measure(art, 0.12, 0.9, 500.0, 510.0, 959.0, 858.0);
    buddy::stand_square(art);
    art.head_room = 12.0;
    art.round = 23.2;
    art.deep = 0.88;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 361.0, 53.0, 370.0, 107.0, 398.0, 137.0, 443.0, 150.0, 495.0, 150.0, 495.0, 180.0, 513.0, 193.0, 560.0, 183.0, 597.0, 153.0, 623.0, 87.0, 643.0, 0.0, 650.0])));
    buddy::rings(art, &[858.0, 50.0, 845.0, 98.0, 820.0, 135.0, 780.0, 162.0, 730.0, 176.0, 690.0, 172.0, 650.0, 150.0]);
    buddy::legs(art, 57.0, 34.0, 52.0);
    buddy::arms(art, 330.0, 690.0, 222.0, 740.0, 15.0, 17.0);
    art.upright[(14) as usize] = -(46.0);
    art.upright[(15) as usize] = 36.0;
    art.pose = art.upright.clone();
    { let _av = wolf::SNOW.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    art.leg_brush = momo::RED.clone();
    art.arm_brush = momo::TWIG.clone();
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut a: f64 = ((now * 9.0) + (((i) as f64) * std::f64::consts::PI));
                p[((10 + (i * 3))) as usize] = 26.0;
                p[((11 + (i * 3))) as usize] = (-(34.0) - (5.0 * ((a) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 22.0;
                { let _o = i; i += 1; _o };
            }
        }
        p[(18) as usize] -= 7.0;
    }
}

pub fn sleeve(art: &mut Art, mut shoulder: Point, mut hand: Point, mut way: Vector, mut arm: Vec<Point>) -> Geometry {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    let mut num: f64 = ((if ((way.x < 0.0)) { (-(1.0)) } else { 1.0 }));
    let mut point: Point = (wolf::mid(shoulder, hand, 0.55) + ((vector * num) * 2.0));
    let mut func: Rc<dyn Fn(Point) -> Point> = {  Rc::new(move |p: Point| {cat::p(p.x, ((p.y) as f64).min((-(1.0)) as f64))}) };
    let mut geometry: Geometry = wolf::group(&[buddy::rope(vec![shoulder, (wolf::mid(shoulder, point, 0.6) + ((vector * num) * 0.8)), point, hand], 2.6), buddy::rope(vec![(hand - (way * 1.0)), func.clone()((hand + (way * 6.0)))], 2.2), buddy::rope(vec![(hand - (way * 1.0)), func.clone()(((hand + (way * 3.6)) + (vector * 5.0)))], 2.2), buddy::rope(vec![(hand - (way * 1.0)), func.clone()(((hand + (way * 3.6)) - (vector * 5.0)))], 2.2)]);
    return geometry.clone().outlined();
}

pub fn add_behind(art: &mut Art) {
    { let _ha377 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    if ((i % 3) == 0) {
        {
            let mut j: i32 = 0;
            while (j < 2) {
                let mut pen: Pen = cat::line((if ((j == 0)) { wolf::SNOW.clone() } else { momo::VIOLET.clone() }), (if ((j == 0)) { 3.2 } else { 1.2 }));
                {
                    let mut k: i32 = 0;
                    while (k < 3) {
                        let mut num: f64 = (((((k) as f64) * std::f64::consts::PI) / 3.0) + _art.bd_clock);
                        dc.draw_line(&(pen.clone()), cat::p((x - (r * ((num) as f64).sin())), (y - (r * ((num) as f64).cos()))), cat::p((x + (r * ((num) as f64).sin())), (y + (r * ((num) as f64).cos()))));
                        { let _o = k; k += 1; _o };
                    }
                }
                { let _o = j; j += 1; _o };
            }
        }
    } else {
        let mut geometry: Geometry = wolf::poly(true, &[cat::p(x, (y - r)), cat::p((x + (r * 0.7)), y), cat::p(x, (y + r)), cat::p((x - (r * 0.7)), y)]);
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.2))), &(geometry.clone()));
        dc.draw_geometry(Some(&((if (((i % 3) == 1)) { momo::LIME.clone() } else { momo::BUTTON.clone() }))), None, &(geometry.clone()));
    }
    }) as TrailFn }; buddy::trail(art, 9, 4.4, _ha377) };
}

pub fn add_horn(art: &mut Art, mut side: i32) {
    let mut swing: f64 = (((0.28 * art.bd_go) * ((((art.bd_stride * 2.0) + ((side) as f64))) as f64).sin()) + (0.35 * art.ear.clone()[((if ((side <= 0)) { 1 } else { 0 })) as usize].clone()));
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, (((if ((side > 0)) { 355 } else { 640 })) as f64), (500.0 - (((side) as f64) * 70.0)), 420.0, 0.0, 0.62, swing);
    let mut num: f64 = ((if ((side > 0)) { 11.4 } else { 11.5 }));
    if (side > 0) {
        wolf::add(art, (num - 0.2), Some(momo::RED.clone()), None, &[buddy::oval(at.clone(), 208.0, 419.0, 33.0, 33.0, 0.0)]);
        wolf::add(art, num, Some(momo::LIME.clone()), None, &[buddy::shape(at.clone(), true, &[353.0, 464.0, 353.0, 464.0, 320.0, 450.0, 297.0, 418.0, 275.0, 410.0, 242.0, 422.0, 242.0, 422.0, 201.0, 387.0, 201.0, 387.0, 211.0, 350.0, 247.0, 310.0, 300.0, 279.0, 367.0, 267.0, 433.0, 277.0, 480.0, 303.0, 505.0, 330.0, 505.0, 330.0, 500.0, 430.0, 500.0, 430.0, 400.0, 480.0, 400.0, 480.0])]);
        return;
    }
    wolf::add(art, (num - 0.2), Some(momo::RED.clone()), None, &[buddy::oval(at.clone(), 791.0, 393.0, 33.0, 33.0, 0.0)]);
    { let _ha378 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    if (_art.head_sin > 0.1) {
        let mut pen: Pen = buddy::ink_fn(_art, momo::LIME.clone(), 9.0);
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::oval(at.clone(), 649.0, 378.0, 27.0, 27.0, 0.0)));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(632.0, 352.0), at.clone()(641.0, 331.0), at.clone()(651.0, 350.0)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(654.0, 375.0), at.clone()(655.0, 360.0), at.clone()(668.0, 364.0), at.clone()(688.0, 351.0), at.clone()(675.0, 384.0)])));
    }
    }) as MoreFn }); wolf::add(art, num, Some(momo::VIOLET.clone()), _ha378, &[buddy::shape(at.clone(), true, &[483.0, 362.0, 483.0, 362.0, 494.0, 328.0, 533.0, 293.0, 580.0, 273.0, 630.0, 267.0, 707.0, 290.0, 760.0, 330.0, 781.0, 367.0, 781.0, 367.0, 757.0, 388.0, 757.0, 388.0, 727.0, 379.0, 698.0, 390.0, 677.0, 430.0, 643.0, 451.0, 643.0, 451.0, 560.0, 470.0, 560.0, 470.0, 500.0, 430.0, 500.0, 430.0])]) };
}

pub fn add_scarf(art: &mut Art) {
    let mut r: f64 = 19.56;
    let mut low: f64 = buddy::up(art, 703.0);
    let mut high: f64 = buddy::up(art, 643.0);
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut r = r.clone(); let mut _snap = art.clone_proj(); Rc::new(move |a: f64, up: f64| {
    let mut point: Point = { let mut _sc = _snap.clone_proj(); buddy::at(&mut _sc, up, ((_snap.deep * r) * ((a) as f64).cos()), (r * ((a) as f64).sin()), 0.25) };
    return cat::p(point.x, ((point.y) as f64).min((0.0) as f64));
    }) };
    { let _ha379 = Some({ let mut low = low.clone(); let mut high = high.clone(); let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    {
        let mut i: i32 = 0;
        while (i < 9) {
            let mut num2: f64 = (((((((i) as f64) + 0.5)) * std::f64::consts::PI) * 2.0) / 9.0);
            if (wolf::near(_art, ((num2) as f64).cos(), ((num2) as f64).sin()) > -(0.05)) {
                dc.draw_geometry(Some(&(momo::VIOLET.clone())), None, &(wolf::poly(true, &[at.clone()((num2 - 0.17), high), at.clone()(num2, high), at.clone()((num2 + 0.17), high), at.clone()((num2 + 0.17), low), at.clone()(num2, low), at.clone()((num2 - 0.17), low)])));
            }
            { let _o = i; i += 1; _o };
        }
    }
    }) as MoreFn }); buddy::band(art, momo::LIME.clone(), 643.0, 703.0, 163.0, _ha379) };
    if (art.pose.clone()[(0) as usize].clone() < -(9.0)) {
        return;
    }
    let mut sway: f64 = ((1.2 * (((art.bd_clock * 1.7)) as f64).sin()) + ((5.0 * art.bd_go) * ((art.bd_stride) as f64).sin()));
    let mut tail: Rc<dyn Fn(f64, f64) -> Point> = { let mut sway = sway.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
    let mut num2: f64 = (((0.0) as f64).max(((y - 680.0)) as f64) / 140.0);
    let mut point: Point = { let mut _sc = _snap.clone_proj(); buddy::at(&mut _sc, { let mut _sc = _snap.clone_proj(); buddy::up(&mut _sc, y) }, (20.0 - (0.012 * (((x - 600.0)) as f64).abs())), ((((500.0 - x)) * 0.12) + (sway * num2)), 0.2) };
    return cat::p(point.x, ((point.y) as f64).min((0.0) as f64));
    }) };
    let mut num: f64 = wolf::near(art, 18.0, -(14.0));
    let mut shape: Geometry = buddy::shape(tail.clone(), true, &[555.0, 647.0, 565.0, 634.0, 613.0, 625.0, 640.0, 640.0, 652.0, 680.0, 663.0, 723.0, 669.0, 777.0, 662.0, 811.0, 662.0, 811.0, 607.0, 821.0, 600.0, 800.0, 599.0, 760.0, 587.0, 703.0, 566.0, 668.0]);
    { let _ha380 = Some({ let mut tail = tail.clone(); let mut shape = shape.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(shape.clone()));
    let mut array: Vec<Vec<f64>> = vec![vec![620.0, 648.0], vec![680.0, 706.0], vec![752.0, 786.0]];
    for array2 in array.clone().iter().cloned() {
        dc.draw_geometry(Some(&(momo::VIOLET.clone())), None, &(wolf::poly(true, &[tail.clone()(540.0, (array2.clone()[(0) as usize].clone() + 14.0)), tail.clone()(690.0, (array2.clone()[(0) as usize].clone() - 12.0)), tail.clone()(690.0, (array2.clone()[(1) as usize].clone() - 12.0)), tail.clone()(540.0, (array2.clone()[(1) as usize].clone() + 14.0))])));
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, (if ((num > 0.0)) { 10.5 } else { (-(1.0)) }), Some(momo::LIME.clone()), _ha380, &[shape.clone()]) };
}

pub fn add_extras(art: &mut Art) {
    momo::add_horn(art, 1);
    momo::add_horn(art, -(1));
    momo::add_scarf(art);
    let mut num: f64 = (art.deep * art.round);
    { let _ha383 = (if ((art.head_sin > -(0.25))) { 12.7 } else { 11.0 }); let _ha384 = vec![{ let _ha381 = buddy::fix(art, 496.0, 507.0, (num - 1.0)); let _ha382 = buddy::fix(art, 456.0, 474.0, (num + 9.0)); wolf::cone(_ha381, 2.3, _ha382, 1.0) }]; wolf::add(art, _ha383, Some(momo::CARROT.clone()), None, &_ha384) };
    if !(((art.bd_go > 0.05))) {
        return;
    }
    let mut num2: f64 = (art.q.clone()[(4) as usize].clone() + (art.cos * 24.0));
    {
        let mut i: i32 = 0;
        while (i < 3) {
            let mut num3: f64 = (((((art.bd_clock * 1.25) + (((i) as f64) / 3.0))) * std::f64::consts::PI) * 2.0);
            let mut c: Point = cat::p((num2 + (12.0 * ((num3) as f64).cos())), ((art.q.clone()[(5) as usize].clone() + 6.0) - (22.0 * ((((num3) as f64).sin()) as f64).max(((0.3 * ((num3) as f64).sin())) as f64))));
            { let _ha385 = Some({ let mut c = c.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.draw_ellipse(Some(&(momo::ICE.clone())), None, cat::p((c.x + 1.0), (c.y + 1.2)), (2.3 * _art.bd_go), (2.0 * _art.bd_go));
            }) as MoreFn }); let _ha386 = vec![Geometry::ellipse(c, (4.4 * art.bd_go), (4.4 * art.bd_go))]; wolf::add(art, (18.0 + ((i) as f64)), Some(wolf::SNOW.clone()), _ha385, &_ha386) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn brim(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    let mut clip_geometry: Geometry = buddy::shape(at.clone(), true, &[290.0, 330.0, 290.0, 330.0, 710.0, 330.0, 710.0, 330.0, 710.0, 497.0, 710.0, 497.0, 655.0, 494.0, 630.0, 455.0, 590.0, 432.0, 545.0, 417.0, 500.0, 413.0, 455.0, 417.0, 410.0, 432.0, 370.0, 455.0, 345.0, 494.0, 290.0, 497.0, 290.0, 497.0]);
    dc.push_clip(&(clip_geometry.clone()));
    {
        let mut i: i32 = -(4);
        while (i <= 4) {
            let mut a: f64 = ((((i) as f64) * std::f64::consts::PI) / 8.0);
            let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut at = at.clone(); let mut a = a.clone(); Rc::new(move |w: f64, y: f64| {at.clone()((500.0 + ((193.0 * (((((-(std::f64::consts::PI) / 2.0)) as f64).max(((((std::f64::consts::PI / 2.0)) as f64).min(((a + w)) as f64)) as f64)) as f64).sin()) * ((if ((y < 400.0)) { 0.72 } else { 1.0 })))), y)}) };
            dc.draw_geometry(Some(&(momo::ICE.clone())), None, &(wolf::poly(true, &[func.clone()(-(0.1), 340.0), func.clone()(0.1, 340.0), func.clone()(0.1, 500.0), func.clone()(-(0.1), 500.0)])));
            { let _o = i; i += 1; _o };
        }
    }
    dc.pop();
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, momo::ICE.clone(), 5.0))), &(buddy::shape(at.clone(), false, &[290.0, 497.0, 345.0, 494.0, 370.0, 455.0, 410.0, 432.0, 455.0, 417.0, 500.0, 413.0, 545.0, 417.0, 590.0, 432.0, 630.0, 455.0, 655.0, 494.0, 710.0, 497.0])));
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha387 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; momo::brim(art, dc, _ha387) };
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for num in array.clone().iter().cloned() {
        let mut num2: f64 = (500.0 + (num * 63.0));
        if (buddy::shows(art, num2) && !(buddy::lid(art, dc, num2, 505.0, 14.0, buddy::COAL.clone(), 7.0))) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha388 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha389 = (num2 + (art.look_x * 3.0)); let _ha390 = (505.0 + (art.look_y * 3.0)); buddy::oval(_ha388, _ha389, _ha390, 12.0, 9.0, 0.0) }));
        }
        if buddy::shows(art, (500.0 + (num * 70.0))) {
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 7.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[(500.0 + (num * 69.0)), 535.0, (500.0 + (num * 61.0)), 545.0, (500.0 + (num * 60.0)), 560.0, (500.0 + (num * 70.0)), 571.0])));
        }
    }
    if buddy::shows(art, 500.0) {
        buddy::open_mouth(art, dc, 500.0, 563.0, 22.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 7.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[440.0, 554.0, 470.0, 561.0, 500.0, 564.0, 531.0, 561.0, 561.0, 554.0])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha391 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; momo::brim(art, dc, _ha391) };
    if buddy::shows_back(art, 500.0) {
        { let _ha392 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha393 = buddy::ink_fn(art, momo::TWIG.clone(), 10.0); buddy::write(art, dc, _ha392, "MOMO".to_string(), 506.0, 540.0, 44.0, _ha393) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    if (art.sin > -(0.3)) {
        dc.draw_geometry(Some(&(momo::BUTTON.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 502.0, 745.0, 21.0, 21.0, 0.0)));
        dc.draw_geometry(Some(&(momo::BUTTON.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 502.0, 812.0, 21.0, 21.0, 0.0)));
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    if (sole < 0.5) {
        let mut point: Point = at.clone()(0.0, 0.0);
        dc.draw_rectangle(Some(&(momo::ICE.clone())), None, Rect::new((point.x - 9.0), (point.y - 22.0), 18.0, 10.5));
    }
}

