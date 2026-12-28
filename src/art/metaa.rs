#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static FUR: LazyLock<Brush> = LazyLock::new(|| wolf::b("#777674".to_string()));
pub static SEAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#5E5D5C".to_string()));
pub static GREEN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#B3DDBB".to_string()));
pub static BLOSSOM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F8C6DC".to_string()));
pub static GLITTER: LazyLock<Vec<Brush>> = LazyLock::new(|| vec![wolf::b("#9ADBA8".to_string()), wolf::b("#F59CC4".to_string()), wolf::b("#FFD75E".to_string())]);

pub fn init(art: &mut Art) {
    art.shout = "METAA!".to_string();
    buddy::measure(art, 0.152, 0.82, 478.0, 545.0, 940.0, 868.0);
    buddy::stand_square(art);
    art.face_you = 0.7;
    art.head_room = 16.0;
    art.round = 34.0;
    art.hand_x = 21.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 394.0, 60.0, 398.0, 108.0, 412.0, 170.0, 446.0, 214.0, 500.0, 227.0, 565.0, 212.0, 622.0, 160.0, 672.0, 90.0, 690.0, 0.0, 693.0])));
    art.bump = 2.0;
    art.bump_y = 590.0;
    art.bump_r = 9.0;
    buddy::rings(art, &[868.0, 122.0, 800.0, 138.0, 740.0, 146.0, 690.0, 140.0]);
    buddy::legs(art, 64.0, 58.0, 58.0);
    buddy::arms(art, 345.0, 712.0, 432.0, 712.0, 42.0, 22.0);
    { let _av = metaa::FUR.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = ((art.bd_go * 15.0) * (((((now * 7.5)) as f64).sin()) as f64).abs());
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        let mut num: f64 = (((((now * 7.5)) as f64).sin()) as f64).abs();
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((6 + (i * 2))) as usize] = (7.0 - (16.0 * num));
                p[((7 + (i * 2))) as usize] = (-(4.0) * num);
                { let _o = i; i += 1; _o };
            }
        }
        p[(1) as usize] += (5.0 * ((1.0 - num)));
        p[(5) as usize] += (5.0 * ((1.0 - num)));
    }
}

pub fn add_behind(art: &mut Art) {
    let mut center: Point = buddy::at(art, 5.0, -(20.0), 0.0, 0.3);
    { let _ha368 = wolf::near(art, -(20.0), 0.0); wolf::add(art, _ha368, Some(metaa::FUR.clone()), None, &[Geometry::ellipse(center, 5.5, 5.5)]) };
}

pub fn add_extras(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut m: f64 = ((((if ((i != 0)) { 1 } else { (-(1)) }))) as f64);
            let mut back: f64 = ((-(0.3)) as f64).max((((1.0) as f64).min((art.ear.clone()[(i) as usize].clone()) as f64)) as f64);
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut back = back.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
            let mut num: f64 = ((0.0) as f64).max(((420.0 - y)) as f64);
            return { let mut _sc = _snap.clone_proj(); buddy::fix(&mut _sc, (478.0 + (m * (((478.0 - x) + ((num * 0.12) * back))))), (y + (((num * num) * 0.0012) * back)), (0.0 - ((num * 0.13) * back))) };
            }) };
            let mut geometry: Geometry = buddy::shape(at.clone(), true, &[372.0, 440.0, 372.0, 440.0, 372.0, 325.0, 388.0, 262.0, 432.0, 221.0, 464.0, 236.0, 471.0, 270.0, 471.0, 440.0, 471.0, 440.0]);
            { let _ha369 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            if (_art.head_sin > 0.1) {
                dc.draw_geometry(Some(&(metaa::GREEN.clone())), None, &(buddy::shape(at.clone(), true, &[427.0, 267.0, 427.0, 267.0, 418.0, 249.0, 402.0, 254.0, 399.0, 285.0, 410.0, 340.0, 428.0, 395.0, 428.0, 395.0, 446.0, 335.0, 453.0, 280.0, 444.0, 253.0, 432.0, 252.0])));
            }
            }) as MoreFn }); wolf::add(art, 11.8, Some(metaa::FUR.clone()), _ha369, &[geometry.clone(), wolf::cone(at.clone()(422.0, 420.0), 6.0, at.clone()(426.0, 256.0), 4.6)]) };
            { let _o = i; i += 1; _o };
        }
    }
    if !(((art.bd_go > 0.1))) {
        return;
    }
    { let _ha370 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    {
        let mut j: i32 = 0;
        while (j < 9) {
            let mut num: f64 = ((((_art.bd_clock * 1.4) + (((j) as f64) / 9.0))) % 1.0);
            let mut num2: f64 = (((((j) as f64) * 2.4)) as f64).sin();
            let mut px: f64 = ((((0.0 - _art.cos)) * ((16.0 + (34.0 * num)))) + (num2 * ((8.0 + (24.0 * ((_art.sin) as f64).abs())))));
            let mut py: f64 = ((-(12.0) - (9.0 * ((((j % 5))) as f64))) - (8.0 * num));
            let mut r: f64 = (4.4 * (((std::f64::consts::PI * num)) as f64).sin());
            let mut at2: Rc<dyn Fn(f64, f64) -> Point> = {  Rc::new(move |u: f64, v: f64| {cat::p(u, v)}) };
            dc.push_opacity(_art.bd_go);
            let mut geometry2: Geometry = ((if (((j % 3) == 1)) { buddy::heart(at2.clone(), px, py, r, 0.2) } else { buddy::star(at2.clone(), px, py, r, (if (((j % 3) == 0)) { 0.5 } else { 0.25 }), (if (((j % 3) == 0)) { 5 } else { 4 })) }));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 1.6))), &(geometry2.clone()));
            dc.draw_geometry(Some(&(metaa::GLITTER.clone()[((j % 3)) as usize].clone())), None, &(geometry2.clone()));
            dc.pop();
            { let _o = j; j += 1; _o };
        }
    }
    }) as MoreFn }); wolf::add(art, -(30.0), None, _ha370, &[]) };
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows(art, 372.0) {
        dc.draw_geometry(Some(&(metaa::BLOSSOM.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 372.0, 598.0, 33.0, 33.0, 0.0)));
    }
    if buddy::shows(art, 565.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, metaa::BLOSSOM.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[542.0, 615.0, 562.0, 602.0, 560.0, 617.0, 586.0, 605.0])));
    }
    if buddy::shows(art, 470.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, metaa::GREEN.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[441.0, 459.0, 441.0, 476.0, 452.0, 487.0, 468.0, 470.0, 482.0, 487.0, 496.0, 478.0, 503.0, 459.0])));
    }
    if (buddy::shows(art, 410.0) && !(buddy::lid(art, dc, 412.0, 552.0, 32.0, buddy::COAL.clone(), 10.0))) {
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 405.0, 549.0, 31.0, 58.0, 0.0)));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha371 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha372 = (415.0 + (art.look_x * 3.0)); buddy::oval(_ha371, _ha372, 548.0, 28.0, 57.0, 0.0) }));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 422.0, 518.0, 9.0, 9.0, 0.0)));
        dc.draw_geometry(Some(&(metaa::BLOSSOM.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 404.0, 542.0, 12.0, -(0.2))));
        dc.draw_geometry(Some(&(metaa::GREEN.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 415.0, 576.0, 14.0, 0.5, 5)));
    }
    if (buddy::shows(art, 540.0) && !(buddy::lid(art, dc, 538.0, 552.0, 32.0, buddy::COAL.clone(), 10.0))) {
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 543.0, 549.0, 31.0, 58.0, 0.0)));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha373 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha374 = (533.0 + (art.look_x * 3.0)); buddy::oval(_ha373, _ha374, 548.0, 28.0, 57.0, 0.0) }));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 526.0, 517.0, 9.0, 9.0, 0.0)));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 7.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[541.0, 525.0, 550.0, 542.0, 550.0, 560.0])));
    }
    if buddy::shows(art, 478.0) {
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 478.0, 572.0, 6.0, 6.0, 0.0)));
        buddy::open_mouth(art, dc, 478.0, 594.0, 15.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 7.0))), &(wolf::poly(false, &[buddy::f(art, 459.0, 588.0), buddy::f(art, 478.0, 606.0), buddy::f(art, 498.0, 586.0)])));
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(metaa::GREEN.clone())), Some(&(buddy::ink_fn(art, metaa::GREEN.clone(), 8.0))), &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 383.0, 819.0, 19.0, 0.5, 5)));
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    if (art.sin < 0.0) {
        { let _ha375 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; let _ha376 = buddy::ink_fn(art, buddy::COAL.clone(), 6.0); buddy::write(art, dc, _ha375, "METAA".to_string(), 482.0, 765.0, 36.0, _ha376) };
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    if (art.sin < 0.1) {
        return;
    }
    if (sole > 0.5) {
        dc.draw_geometry(Some(&(metaa::GREEN.clone())), None, &(buddy::star({ let mut at = at.clone(); Rc::new(move |x: f64, y: f64| {at.clone()(x, (0.0 - y))}) }, 0.0, 0.0, 4.6, 0.5, 5)));
        return;
    }
    {
        let mut num: i32 = -(1);
        while (num <= 1) {
            let mut point: Point = at.clone()((((num) as f64) * 2.0), 8.0);
            dc.draw_line(&(cat::line(buddy::COAL.clone(), 0.7)), cat::p(point.x, (point.y + 1.0)), cat::p(point.x, (point.y - 2.4)));
            num += 2;
        }
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    if (art.sin > 0.1) {
        let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                let mut point: Point = (hand + ((vector * ((i) as f64)) * 1.8));
                dc.draw_line(&(cat::line(buddy::COAL.clone(), 0.7)), (point + (way * 1.2)), (point + (way * 5.4)));
                i += 2;
            }
        }
    }
}

