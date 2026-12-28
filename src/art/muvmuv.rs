#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static HOOD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FDB569".to_string()));
pub static HOOD_DEEP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E09543".to_string()));
pub static STRIPE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F4743F".to_string()));
pub static GREY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CFCFD1".to_string()));
pub static FLUFF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EFEDEC".to_string()));
pub static NOSE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#4A3029".to_string()));
pub static ROSE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EA4C89".to_string()));
pub static MILK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FDBFC3".to_string()));
pub static MILK_DEEP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F39AA2".to_string()));
pub static LEAF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#BFDDAF".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "MUVMUV!".to_string();
    buddy::measure(art, 0.138, 0.87, 490.0, 450.0, 948.0, 830.0);
    buddy::stand_square(art);
    art.head_room = 8.0;
    art.blend_head = true;
    art.round = 30.5;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 272.0, 70.0, 279.0, 130.0, 302.0, 178.0, 348.0, 205.0, 400.0, 222.0, 440.0, 225.0, 475.0, 215.0, 520.0, 190.0, 560.0, 140.0, 590.0, 80.0, 612.0, 0.0, 622.0])));
    art.bump = 3.0;
    art.bump_y = 470.0;
    art.bump_r = 9.0;
    buddy::rings(art, &[830.0, 134.0, 790.0, 144.0, 740.0, 150.0, 690.0, 146.0, 620.0, 118.0]);
    buddy::legs(art, 70.0, 58.0, 56.0);
    buddy::arms(art, 385.0, 628.0, 297.0, 690.0, 42.0, 18.0);
    art.bd_skin = muvmuv::HOOD.clone();
    { let _av = wolf::SNOW.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av };
}

pub fn add_behind(art: &mut Art) {
    let mut wag: f64 = ((art.pose.clone()[(16) as usize].clone() * 0.012) * ((1.0 + art.bd_go)));
    let mut turn: f64 = (-(1.2) * buddy::aside(art));
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut wag = wag.clone(); let mut turn = turn.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.bd_b.clone()[(0) as usize].clone() - 10.0) - (u * ((turn) as f64).cos())), ((-(5.0)) as f64).min(((((_snap.bd_b.clone()[(1) as usize].clone() - 2.0) - v) - (u * wag))) as f64), (u * ((turn) as f64).sin()), 0.3) }}) };
    { let _ha394 = (wolf::near(art, (-(18.0) * ((turn) as f64).cos()), (18.0 * ((turn) as f64).sin())) - 2.0); wolf::add(art, _ha394, Some(muvmuv::FLUFF.clone()), None, &[wolf::cone(func.clone()(0.0, 2.0), 5.0, func.clone()(24.0, 15.0), 5.8), wolf::cone(func.clone()(2.0, 1.0), 4.5, func.clone()(24.0, 5.5), 4.8), wolf::cone(func.clone()(2.0, 0.0), 4.0, func.clone()(17.0, -(1.5)), 3.6)]) };
    { let _ha395 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = ((if (((i % 3) == 0)) { buddy::heart(buddy::flat_fn(), x, y, (r * 1.2), 0.2) } else { buddy::shape(buddy::flat_fn(), true, &[x, (y - (r * 1.6)), x, (y - (r * 1.6)), (x + (r * 0.9)), (y + (r * 0.2)), x, (y + r), (x - (r * 0.9)), (y + (r * 0.2))]) }));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&(muvmuv::MILK.clone())), Some(&(cat::line(muvmuv::MILK_DEEP.clone(), 0.7))), &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 8, 3.6, _ha395) };
}

pub fn add_extras(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut m: f64 = ((((if ((i == 0)) { 1 } else { (-(1)) }))) as f64);
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha396 = (0.3 * art.ear.clone()[(i) as usize].clone()); buddy::side(art, (490.0 - (m * 145.0)), (490.0 - (m * 145.0)), 360.0, 0.0, 0.62, _ha396) };
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((490.0 - (m * ((490.0 - x)))), y)}) };
            wolf::add(art, 11.8, Some(muvmuv::HOOD.clone()), None, &[buddy::shape(at.clone(), true, &[282.0, 420.0, 279.0, 340.0, 286.0, 270.0, 296.0, 243.0, 296.0, 243.0, 345.0, 250.0, 430.0, 282.0, 430.0, 282.0, 420.0, 360.0, 340.0, 430.0])]);
            wolf::blend(art);
            { let _o = i; i += 1; _o };
        }
    }
    if ((art.head_sin > 0.0) && (art.pose.clone()[(0) as usize].clone() > -(9.0))) {
        let mut c: Point = buddy::fix(art, 482.0, 604.0, 15.0);
        let mut w: f64 = ((0.5) as f64).max((art.head_sin) as f64);
        let mut at2: Rc<dyn Fn(f64, f64) -> Point> = { let mut c = c.clone(); let mut w = w.clone(); Rc::new(move |x: f64, y: f64| {cat::p((c.x + ((((x - 482.0)) * 0.138) * w)), ((0.0) as f64).min(((c.y + (((y - 604.0)) * 0.147))) as f64))}) };
        { let _ha397 = Some({ let mut at2 = at2.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, muvmuv::HOOD_DEEP.clone(), 5.0))), &(buddy::shape(at2.clone(), false, &[472.0, 618.0, 460.0, 626.0, 451.0, 642.0])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, muvmuv::HOOD_DEEP.clone(), 5.0))), &(buddy::shape(at2.clone(), false, &[496.0, 616.0, 506.0, 620.0, 512.0, 628.0])));
        }) as MoreFn }); wolf::add(art, 12.7, Some(muvmuv::HOOD.clone()), _ha397, &[buddy::shape(at2.clone(), true, &[484.0, 606.0, 460.0, 606.0, 436.0, 628.0, 425.0, 668.0, 440.0, 678.0, 464.0, 664.0, 480.0, 638.0]), buddy::shape(at2.clone(), true, &[486.0, 606.0, 512.0, 602.0, 530.0, 625.0, 532.0, 652.0, 512.0, 656.0, 494.0, 636.0]), buddy::oval(at2.clone(), 482.0, 610.0, 17.0, 14.0, 0.0)]) };
    }
    if (art.pose.clone()[(0) as usize].clone() > -(9.0)) {
        muvmuv::add_milk(art);
    }
}

pub fn add_milk(art: &mut Art) {
    let mut swing: f64 = ((art.bd_go * 3.0) * ((art.bd_stride) as f64).sin());
    let mut at: Rc<dyn Fn(f64, f64, f64) -> Point> = { let mut swing = swing.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64, deep: f64| {{ let mut _sc = _snap.clone_proj(); buddy::at(&mut _sc, ((v - 1.0) + (((swing) as f64).abs() * 0.4)), (16.5 + deep), ((12.5 - u) + swing), 0.3) }}) };
    let mut list: Vec<Point> = Vec::new();
    let mut array: Vec<f64> = vec![-(3.0), 3.0];
    for arg in array.clone().iter().cloned() {
        let mut array2: Vec<Vec<f64>> = vec![vec![-(6.2), 0.0], vec![6.2, 0.0], vec![6.2, 14.5], vec![-(6.2), 14.5]];
        for array3 in array2.clone().iter().cloned() {
            list.push(at.clone()(array3.clone()[(0) as usize].clone(), array3.clone()[(1) as usize].clone(), arg));
        }
        list.push(at.clone()(-(6.0), 19.0, 0.0));
        list.push(at.clone()(6.0, 19.0, 0.0));
    }
    let mut carton: Geometry = buddy::hull(list.clone());
    let mut num3: f64 = ((if ((art.sin > -(0.15))) { 9.0 } else { (-(9.0)) }));
    wolf::add(art, (num3 - 0.1), Some(wolf::SNOW.clone()), None, &[buddy::rope(vec![at.clone()(-(2.5), 17.0, 0.0), at.clone()(-(2.5), 23.0, 0.0), at.clone()(-(5.5), 23.4, 0.0)], 2.0)]);
    { let _ha398 = Some({ let mut at = at.clone(); let mut carton = carton.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(carton.clone()));
    let mut face: Rc<dyn Fn(f64, f64) -> Point> = { let mut at = at.clone(); Rc::new(move |u: f64, v: f64| {at.clone()(u, v, 3.0)}) };
    dc.draw_geometry(Some(&(muvmuv::LEAF.clone())), None, &(buddy::shape(face.clone(), true, &[-(9.0), 1.5, -(5.0), 2.0, -(3.0), 4.5, 0.0, 2.8, 3.0, 5.5, 5.0, 7.5, 9.0, 7.0, 9.0, 7.0, 9.0, -(4.0), 9.0, -(4.0), -(9.0), -(4.0), -(9.0), -(4.0)])));
    dc.draw_line(&(cat::line(muvmuv::MILK_DEEP.clone(), 0.8)), face.clone()(-(7.0), 14.5), face.clone()(7.0, 14.5));
    dc.draw_line(&(cat::line(muvmuv::MILK_DEEP.clone(), 1.6)), at.clone()(-(7.0), 19.0, 0.0), at.clone()(7.0, 19.0, 0.0));
    if (_art.sin > 0.25) {
        dc.draw_geometry(None, Some(&(cat::line(wolf::SNOW.clone(), 1.1))), &(buddy::heart({ let mut face = face.clone(); Rc::new(move |u: f64, v: f64| {face.clone()(u, (0.0 - v))}) }, 0.3, -(8.6), 3.5, 0.0)));
    }
    dc.pop();
    }) as MoreFn }); let _ha399 = vec![carton.clone()]; wolf::add(art, num3, Some(muvmuv::MILK.clone()), _ha398, &_ha399) };
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![462.0, 487.0, 512.0];
    for num in array.clone().iter().cloned() {
        if buddy::shows(art, num) {
            dc.draw_line(&(buddy::ink_fn(art, muvmuv::STRIPE.clone(), 13.0)), buddy::f(art, num, 268.0), buddy::f(art, num, (((if ((num == 487.0)) { 325 } else { 322 })) as f64)));
        }
    }
    let mut array2: Vec<f64> = vec![450.0, 477.0];
    for py in array2.clone().iter().cloned() {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, muvmuv::STRIPE.clone(), 13.0))), &(wolf::poly(false, &[buddy::f(art, 262.0, py), buddy::f(art, 285.0, py), buddy::f(art, 312.0, py)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, muvmuv::STRIPE.clone(), 13.0))), &(wolf::poly(false, &[buddy::f(art, 718.0, py), buddy::f(art, 695.0, py), buddy::f(art, 668.0, py)])));
    }
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[488.0, 343.0, 535.0, 349.0, 585.0, 380.0, 625.0, 420.0, 645.0, 450.0, 648.0, 475.0, 642.0, 500.0, 653.0, 527.0, 653.0, 527.0, 631.0, 530.0, 628.0, 553.0, 628.0, 553.0, 588.0, 561.0, 530.0, 594.0, 488.0, 602.0, 446.0, 594.0, 388.0, 561.0, 349.0, 553.0, 349.0, 553.0, 347.0, 530.0, 325.0, 527.0, 325.0, 527.0, 335.0, 500.0, 329.0, 475.0, 332.0, 450.0, 352.0, 420.0, 392.0, 380.0, 441.0, 349.0])));
    let mut array3: Vec<f64> = vec![-(1.0), 1.0];
    for m in array3.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (487.0 + (m * x)), y) }}) };
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, (487.0 + (m * 60.0))) {
            dc.draw_line(&(buddy::ink_fn(art, muvmuv::ROSE.clone(), 6.0)), buddy::f(art, ((487.0 + (m * 90.0)) - 14.0), 466.0), buddy::f(art, ((487.0 + (m * 90.0)) - 4.0), 450.0));
            dc.draw_line(&(buddy::ink_fn(art, muvmuv::ROSE.clone(), 6.0)), buddy::f(art, ((487.0 + (m * 90.0)) + 4.0), 466.0), buddy::f(art, ((487.0 + (m * 90.0)) + 14.0), 450.0));
            if !(buddy::lid(art, dc, (487.0 + (m * 47.0)), 422.0, 21.0, buddy::COAL.clone(), 8.0)) {
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::shape(at.clone(), true, &[30.0, 418.0, 36.0, 407.0, 50.0, 405.0, 68.0, 417.0, 68.0, 417.0, 64.0, 432.0, 48.0, 440.0, 34.0, 432.0])));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha400 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha401 = ((487.0 + (m * 43.0)) + (art.look_x * 4.0)); let _ha402 = (416.0 + (art.look_y * 4.0)); buddy::oval(_ha400, _ha401, _ha402, 5.0, 5.0, 0.0) }));
            }
        }
    }
    if buddy::shows(art, 486.0) {
        dc.draw_geometry(Some(&(muvmuv::ROSE.clone())), Some(&(buddy::ink_fn(art, muvmuv::NOSE.clone(), 5.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[489.0, 485.0, 489.0, 485.0, 516.0, 486.0, 516.0, 486.0, 514.0, 502.0, 503.0, 507.0, 492.0, 500.0])));
        buddy::open_mouth(art, dc, 486.0, 490.0, 20.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, muvmuv::NOSE.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[440.0, 479.0, 456.0, 487.0, 472.0, 487.0, 486.0, 480.0, 486.0, 480.0, 502.0, 488.0, 518.0, 487.0, 532.0, 479.0])));
        dc.draw_geometry(Some(&(muvmuv::NOSE.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 486.0, 447.0, 14.0, 0.0)));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![450.0, 477.0];
    for py in array.clone().iter().cloned() {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, muvmuv::STRIPE.clone(), 13.0))), &(wolf::poly(false, &[buddy::k(art, 262.0, py), buddy::k(art, 285.0, py), buddy::k(art, 312.0, py)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, muvmuv::STRIPE.clone(), 13.0))), &(wolf::poly(false, &[buddy::k(art, 718.0, py), buddy::k(art, 695.0, py), buddy::k(art, 668.0, py)])));
    }
    if buddy::shows_back(art, 490.0) {
        { let _ha403 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha404 = buddy::ink_fn(art, muvmuv::STRIPE.clone(), 10.0); buddy::write(art, dc, _ha403, "MUV".to_string(), 494.0, 425.0, 52.0, _ha404) };
        { let _ha405 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha406 = buddy::ink_fn(art, muvmuv::STRIPE.clone(), 10.0); buddy::write(art, dc, _ha405, "MUV".to_string(), 494.0, 500.0, 52.0, _ha406) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, muvmuv::GREY.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[645.0, 585.0, 620.0, 640.0, 560.0, 695.0, 480.0, 728.0, 400.0, 745.0, 335.0, 752.0])));
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, muvmuv::GREY.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, false, &[335.0, 585.0, 370.0, 640.0, 430.0, 695.0, 510.0, 728.0, 580.0, 745.0, 645.0, 752.0])));
}

