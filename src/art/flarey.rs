#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static GREY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D1D2D4".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A9231F".to_string()));
pub static WINE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#5E1117".to_string()));
pub static STRIPE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#4A4648".to_string()));
pub static HORN: LazyLock<Vec<f64>> = LazyLock::new(|| vec![378.0, 290.0, 386.0, 316.0, 410.0, 327.0, 431.0, 310.0, 426.0, 288.0, 424.0, 268.0, 440.0, 246.0, 448.0, 216.0, 441.0, 206.0, 434.0, 214.0, 424.0, 228.0, 400.0, 236.0, 383.0, 256.0]);

pub fn init(art: &mut Art) {
    art.shout = "FLAREY!".to_string();
    buddy::measure(art, 0.135, 0.86, 500.0, 455.0, 962.0, 850.0);
    buddy::stand_square(art);
    art.face_you = 0.7;
    art.head_room = 9.0;
    art.round = 30.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 275.0, 45.0, 283.0, 112.0, 306.0, 112.0, 306.0, 138.0, 252.0, 150.0, 244.0, 156.0, 256.0, 160.0, 300.0, 188.0, 341.0, 188.0, 341.0, 229.0, 318.0, 229.0, 318.0, 236.0, 365.0, 212.0, 422.0, 212.0, 422.0, 214.0, 468.0, 232.0, 500.0, 232.0, 500.0, 190.0, 536.0, 190.0, 536.0, 176.0, 575.0, 130.0, 607.0, 70.0, 623.0, 0.0, 628.0])));
    art.bump = 2.5;
    art.bump_y = 535.0;
    art.bump_r = 10.0;
    buddy::rings(art, &[850.0, 62.0, 815.0, 112.0, 760.0, 131.0, 700.0, 124.0, 640.0, 92.0]);
    buddy::legs(art, 62.0, 56.0, 55.0);
    buddy::arms(art, 388.0, 672.0, 338.0, 732.0, 38.0, 19.0);
    { let _av = wolf::SNOW.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = (art.bd_go * ((13.0 + (3.0 * (((now * 9.0)) as f64).sin()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((6 + (i * 2))) as usize] = (-(15.0) + (2.0 * ((((now * 7.0) + (((i) as f64) * 2.0))) as f64).sin()));
                p[((7 + (i * 2))) as usize] = -(7.0);
                p[((10 + (i * 3))) as usize] = 20.0;
                p[((11 + (i * 3))) as usize] = -(40.0);
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn add_behind(art: &mut Art) {
    let mut beat: f64 = (art.bd_go * (((art.bd_clock * 16.0)) as f64).sin());
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut wide: f64 = (1.0 + (0.45 * art.bd_go));
            let mut way: i32 = i;
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut beat = beat.clone(); let mut wide = wide.clone(); let mut way = way.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
            let mut num2: f64 = ((x * 0.135) * wide);
            let mut num3: f64 = (num2 * (((0.25 * _snap.bd_go) + (0.55 * beat))));
            return { let mut _sc = _snap.clone_proj(); buddy::at(&mut _sc, ((((850.0 - y)) * 0.1436) + num3), (-(13.0) - (num2 * 0.25)), (((way) as f64) * num2), 0.3) };
            }) };
            let mut geometry: Geometry = buddy::shape(at.clone(), true, &[0.0, 632.0, 0.0, 632.0, 118.0, 628.0, 200.0, 676.0, 287.0, 741.0, 287.0, 741.0, 225.0, 750.0, 176.0, 768.0, 176.0, 768.0, 172.0, 796.0, 172.0, 796.0, 152.0, 772.0, 118.0, 776.0, 118.0, 776.0, 96.0, 806.0, 96.0, 806.0, 78.0, 772.0, 40.0, 768.0, 40.0, 768.0, 26.0, 792.0, 26.0, 792.0, 0.0, 764.0, 0.0, 764.0]);
            { let _ha234 = (wolf::near(art, -(14.0), (((i) as f64) * 6.0)) - 2.0); let _ha235 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.draw_geometry(None, Some(&(cat::line(flarey::RED.clone(), 0.7))), &(wolf::poly(false, &[at.clone()(20.0, 640.0), at.clone()(118.0, 772.0)])));
            dc.draw_geometry(None, Some(&(cat::line(flarey::RED.clone(), 0.7))), &(wolf::poly(false, &[at.clone()(60.0, 636.0), at.clone()(176.0, 764.0)])));
            }) as MoreFn }); wolf::add(art, _ha234, Some(flarey::WINE.clone()), _ha235, &[geometry.clone()]) };
            i += 2;
        }
    }
    let mut num: f64 = (art.pose.clone()[(16) as usize].clone() * 0.12);
    let mut a: Point = buddy::at(art, 3.0, -(11.0), -(3.0), 0.3);
    let mut a2: Point = buddy::at(art, -(3.0), -(19.0), (-(11.0) + (num * 0.5)), 0.3);
    let mut point: Point = buddy::at(art, -(9.0), -(27.0), (-(24.0) + num), 0.3);
    { let _ha236 = (wolf::near(art, -(18.0), -(8.0)) - 1.0); wolf::add(art, _ha236, Some(wolf::SNOW.clone()), None, &[wolf::cone(a, 7.0, a2, 4.2), wolf::cone(a2, 4.2, point, 0.6)]) };
}

pub fn add_extras(art: &mut Art) {
    { let _ha237 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    if (_art.sin > -(0.2)) {
        let mut array3: Vec<f64> = vec![395.0, 460.0, 538.0, 604.0];
        for num2 in array3.clone().iter().cloned() {
            dc.draw_geometry(Some(&(flarey::RED.clone())), None, &(buddy::star({ let _s = _art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, num2, (634.0 - ((((num2 - 500.0)) as f64).abs() * 0.1)), 9.0, 0.7, 4)));
        }
    }
    }) as MoreFn }); buddy::band(art, buddy::COAL.clone(), 603.0, 648.0, 124.0, _ha237) };
    let mut array: Vec<Vec<f64>> = vec![flarey::HORN.clone(), buddy::flip(art, flarey::HORN.clone())];
    for array2 in array.clone().iter().cloned() {
        let mut horn: Vec<f64> = array2.clone();
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::fix(&mut _sc, x, y, 3.0) }}) };
        let mut a: Point = buddy::fix(art, (((horn.clone()[(0) as usize].clone() + horn.clone()[(6) as usize].clone())) / 2.0), 300.0, 3.0);
        let mut point: Point = buddy::fix(art, (((horn.clone()[(0) as usize].clone() + horn.clone()[(6) as usize].clone())) / 2.0), 245.0, 3.0);
        { let _ha238 = Some({ let mut horn = horn.clone(); let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        let mut num2: f64 = ((if ((horn.clone()[(0) as usize].clone() < 500.0)) { 1.0 } else { (-(1.0)) }));
        let mut num3: f64 = ((if ((horn.clone()[(0) as usize].clone() < 500.0)) { 0.0 } else { 1000.0 }));
        dc.draw_geometry(None, Some(&(cat::line(flarey::STRIPE.clone(), 0.7))), &(wolf::poly(false, &[at.clone()((num3 + (num2 * 390.0)), 303.0), at.clone()((num3 + (num2 * 404.0)), 306.0), at.clone()((num3 + (num2 * 418.0)), 302.0)])));
        dc.draw_geometry(None, Some(&(cat::line(flarey::STRIPE.clone(), 0.7))), &(wolf::poly(false, &[at.clone()((num3 + (num2 * 383.0)), 276.0), at.clone()((num3 + (num2 * 398.0)), 281.0), at.clone()((num3 + (num2 * 410.0)), 279.0)])));
        dc.draw_geometry(None, Some(&(cat::line(flarey::STRIPE.clone(), 0.7))), &(wolf::poly(false, &[at.clone()((num3 + (num2 * 398.0)), 249.0), at.clone()((num3 + (num2 * 411.0)), 254.0)])));
        }) as MoreFn }); wolf::add(art, 12.4, Some(buddy::COAL.clone()), _ha238, &[buddy::shape(at.clone(), true, &(horn.clone())), wolf::cone(a, 2.6, point, 2.0)]) };
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(flarey::GREY.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[285.0, 500.0, 285.0, 500.0, 341.0, 559.0, 341.0, 559.0, 338.0, 527.0, 338.0, 527.0, 404.0, 569.0, 404.0, 569.0, 443.0, 546.0, 443.0, 546.0, 500.0, 568.0, 500.0, 568.0, 557.0, 546.0, 557.0, 546.0, 596.0, 569.0, 596.0, 569.0, 662.0, 527.0, 662.0, 527.0, 659.0, 559.0, 659.0, 559.0, 715.0, 500.0, 715.0, 500.0, 700.0, 560.0, 650.0, 615.0, 600.0, 650.0, 400.0, 650.0, 350.0, 615.0, 300.0, 560.0])));
    dc.draw_geometry(Some(&(flarey::GREY.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[494.0, 336.0, 506.0, 336.0, 536.0, 366.0, 536.0, 378.0, 506.0, 408.0, 494.0, 408.0, 464.0, 378.0, 464.0, 366.0])));
    dc.draw_geometry(Some(&(flarey::GREY.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[500.0, 274.0, 517.0, 292.0, 500.0, 309.0, 483.0, 292.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, flarey::GREY.clone(), 8.0))), &(wolf::bent(false, &[buddy::f(art, 470.0, 480.0), buddy::f(art, 500.0, 462.0), buddy::f(art, 530.0, 480.0)])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (500.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        let mut pen: Pen = buddy::ink_fn(art, flarey::RED.clone(), 8.0);
        dc.draw_line(&(pen.clone()), func2.clone()(133.0, 330.0), func2.clone()(166.0, 326.0));
        dc.draw_line(&(pen.clone()), func2.clone()(139.0, 317.0), func2.clone()(160.0, 340.0));
        dc.draw_line(&(pen.clone()), func2.clone()(177.0, 368.0), func2.clone()(205.0, 380.0));
        dc.draw_line(&(pen.clone()), func2.clone()(198.0, 365.0), func2.clone()(190.0, 398.0));
        if buddy::shows(art, (500.0 + (m * 85.0))) {
            dc.draw_geometry(Some(&(flarey::GREY.clone())), None, &(buddy::oval(func2.clone(), 112.0, 517.0, 27.0, 15.0, 0.1)));
            if !(buddy::lid(art, dc, (500.0 + (m * 86.0)), 482.0, 42.0, buddy::COAL.clone(), 9.0)) {
                let mut geometry: Geometry = buddy::shape(func2.clone(), true, &[39.0, 498.0, 43.0, 480.0, 100.0, 431.0, 118.0, 431.0, 130.0, 448.0, 131.0, 488.0, 124.0, 517.0, 92.0, 526.0, 54.0, 520.0]);
                dc.draw_geometry(Some(&(flarey::WINE.clone())), None, &(buddy::shape(func2.clone(), true, &[135.0, 424.0, 135.0, 424.0, 105.0, 432.0, 105.0, 432.0, 130.0, 452.0, 130.0, 452.0])));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(geometry.clone()));
                dc.push_clip(&(geometry.clone()));
                let mut num: f64 = (art.look_x * 6.0);
                let mut num2: f64 = (art.look_y * 5.0);
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, ((500.0 + (m * 85.0)) + num), (478.0 + num2), 34.0, 34.0, 0.0)));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (((500.0 + (m * 85.0)) + 13.0) + num), (473.0 + num2), 12.0, 13.0, 0.6)));
                dc.pop();
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0))), &(geometry.clone()));
            }
        }
    }
    if buddy::shows(art, 500.0) {
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 8.0)), buddy::f(art, 484.0, 497.0), buddy::f(art, 516.0, 509.0));
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 8.0)), buddy::f(art, 516.0, 497.0), buddy::f(art, 484.0, 509.0));
        buddy::open_mouth(art, dc, 500.0, 562.0, 24.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, flarey::RED.clone(), 7.0))), &(wolf::bent(false, &[buddy::f(art, 468.0, 554.0), buddy::f(art, 486.0, 563.0), buddy::f(art, 500.0, 564.0), buddy::f(art, 514.0, 563.0), buddy::f(art, 532.0, 554.0)])));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[buddy::f(art, 444.0, 546.0), buddy::f(art, 470.0, 553.0), buddy::f(art, 458.0, 578.0)])));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[buddy::f(art, 556.0, 546.0), buddy::f(art, 530.0, 553.0), buddy::f(art, 542.0, 578.0)])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![300.0, 352.0, 404.0];
    for py in array.clone().iter().cloned() {
        dc.draw_geometry(Some(&(flarey::GREY.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 500.0, py, 24.0, 0.7, 4)));
    }
    if buddy::shows_back(art, 500.0) {
        { let _ha239 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha240 = buddy::ink_fn(art, flarey::RED.clone(), 8.0); buddy::write(art, dc, _ha239, "FLAREY".to_string(), 500.0, 480.0, 40.0, _ha240) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(flarey::GREY.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 500.0, 735.0, 103.0, 113.0, 0.0)));
    if (art.sin > 0.0) {
        dc.draw_geometry(Some(&(flarey::RED.clone())), None, &(wolf::poly(true, &[buddy::t(art, 500.0, 668.0), buddy::t(art, 522.0, 698.0), buddy::t(art, 500.0, 736.0), buddy::t(art, 478.0, 698.0)])));
        dc.draw_line(&(cat::line(flarey::GREY.clone(), 0.6)), buddy::t(art, 493.0, 672.0), buddy::t(art, 493.0, 732.0));
        dc.draw_line(&(cat::line(flarey::GREY.clone(), 0.6)), buddy::t(art, 507.0, 672.0), buddy::t(art, 507.0, 732.0));
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    if !(((art.sin < -(0.2)))) {
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                let mut point: Point = at.clone()((((i) as f64) * 4.7), (6.3 - (((((i) as i32).abs()) as f64) * 0.7)));
                dc.draw_ellipse(Some(&(buddy::COAL.clone())), None, cat::p(point.x, ((point.y - 1.0) + (1.0 * sole))), 2.1, 2.5);
                { let _o = i; i += 1; _o };
            }
        }
    }
}

