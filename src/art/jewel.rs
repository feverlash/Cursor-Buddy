#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8E1B21".to_string()));
pub static DEEP_RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6E1218".to_string()));
pub static BLOSSOM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FAD5D4".to_string()));
pub static ROSE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E89A9B".to_string()));
pub static LID_PINK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F3B6BA".to_string()));
pub static BROWN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6F4733".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "JEWEL!".to_string();
    buddy::measure(art, 0.148, 0.84, 489.0, 530.0, 955.0, 862.0);
    buddy::stand_square(art);
    art.face_you = 0.7;
    art.head_room = 9.0;
    art.round = 33.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 372.0, 0.0, 372.0, 24.0, 363.0, 60.0, 364.0, 112.0, 390.0, 150.0, 432.0, 188.0, 488.0, 222.0, 518.0, 234.0, 532.0, 228.0, 552.0, 214.0, 578.0, 214.0, 578.0, 210.0, 594.0, 184.0, 611.0, 184.0, 611.0, 180.0, 632.0, 156.0, 639.0, 156.0, 639.0, 138.0, 655.0, 98.0, 657.0, 70.0, 660.0, 0.0, 664.0])));
    art.bump = 2.5;
    art.bump_y = 600.0;
    art.bump_r = 8.0;
    buddy::rings(art, &[862.0, 46.0, 835.0, 82.0, 775.0, 105.0, 715.0, 94.0, 675.0, 78.0]);
    buddy::legs(art, 48.0, 43.0, 48.0);
    buddy::arms(art, 405.0, 712.0, 363.0, 782.0, 33.0, 17.0);
    { let _av = wolf::SNOW.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    let mut num: f64 = ((art.bd_go * (((now * 11.0)) as f64).sin()) + ((if (((act == Act::Purr) || (act == Act::Jump))) { ((0.6 * (((now * 9.0)) as f64).sin())) } else { 0.0 })));
    art.jewel_sweep += (((num - art.jewel_sweep)) * ((1.0 - (((((0.0 - dt)) * 25.0)) as f64).exp())));
}

pub fn add_behind(art: &mut Art) {
    let mut turn: f64 = ((-(1.15) * buddy::aside(art)) + (0.9 * art.jewel_sweep));
    let mut size: f64 = (1.12 + (0.13 * art.bd_go));
    let mut lift: f64 = ((((art.pose.clone()[(16) as usize].clone() * std::f64::consts::PI) / 180.0) * 0.6) + (0.35 * art.bd_go));
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut turn = turn.clone(); let mut size = size.clone(); let mut lift = lift.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
    let mut num: f64 = ((((x - 570.0)) * 0.148) * size);
    let mut num2: f64 = ((((y - 840.0)) * 0.157) * size);
    let mut num3: f64 = ((num * ((lift) as f64).cos()) + (num2 * ((lift) as f64).sin()));
    let mut num4: f64 = ((num2 * ((lift) as f64).cos()) - (num * ((lift) as f64).sin()));
    return { let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.bd_b.clone()[(0) as usize].clone() - 8.0) - (num3 * ((turn) as f64).cos())), ((-(3.0)) as f64).min((((_snap.bd_b.clone()[(1) as usize].clone() - 5.0) + num4)) as f64), (num3 * ((turn) as f64).sin()), 0.3) };
    }) };
    let mut tail: Geometry = buddy::shape(at.clone(), true, &[560.0, 800.0, 610.0, 782.0, 660.0, 768.0, 730.0, 785.0, 780.0, 822.0, 795.0, 868.0, 795.0, 868.0, 752.0, 866.0, 752.0, 887.0, 752.0, 887.0, 722.0, 878.0, 650.0, 900.0, 560.0, 898.0]);
    { let _ha288 = (wolf::near(art, (-(20.0) * ((turn) as f64).cos()), (20.0 * ((turn) as f64).sin())) - 2.0); let _ha289 = Some({ let mut at = at.clone(); let mut tail = tail.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(tail.clone()));
    dc.draw_geometry(Some(&(jewel::RED.clone())), None, &(buddy::shape(at.clone(), true, &[540.0, 862.0, 540.0, 862.0, 620.0, 862.0, 670.0, 843.0, 725.0, 828.0, 770.0, 845.0, 800.0, 875.0, 800.0, 875.0, 780.0, 910.0, 540.0, 915.0, 540.0, 915.0])));
    dc.draw_geometry(Some(&(jewel::RED.clone())), None, &(buddy::heart(at.clone(), 750.0, 812.0, 10.0, 0.2)));
    dc.pop();
    }) as MoreFn }); wolf::add(art, _ha288, Some(wolf::SNOW.clone()), _ha289, &[tail.clone()]) };
}

pub fn add_extras(art: &mut Art) {
    buddy::band(art, jewel::RED.clone(), 660.0, 692.0, 98.0, None);
    if (art.sin > -(0.3)) {
        let mut c: Point = buddy::t(art, 532.0, 688.0);
        let mut w: f64 = (0.35 + (0.65 * ((0.0) as f64).max((art.sin) as f64)));
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut c = c.clone(); let mut w = w.clone(); Rc::new(move |x: f64, y: f64| {cat::p((c.x + ((((x - 532.0)) * 0.148) * w)), (c.y + (((y - 686.0)) * 0.148)))}) };
        { let _ha290 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        dc.draw_geometry(Some(&(jewel::DEEP_RED.clone())), None, &(buddy::oval(at.clone(), 512.0, 690.0, 11.0, 13.0, 0.0)));
        dc.draw_geometry(Some(&(jewel::DEEP_RED.clone())), None, &(buddy::oval(at.clone(), 552.0, 690.0, 11.0, 13.0, 0.0)));
        dc.draw_geometry(Some(&(jewel::RED.clone())), None, &(buddy::oval(at.clone(), 532.0, 683.0, 8.0, 9.0, 0.0)));
        dc.draw_geometry(None, Some(&(cat::line(jewel::BLOSSOM.clone(), 0.8))), &(wolf::poly(false, &[at.clone()(478.0, 682.0), at.clone()(496.0, 722.0), at.clone()(504.0, 722.0)])));
        dc.draw_geometry(None, Some(&(cat::line(jewel::BLOSSOM.clone(), 0.8))), &(wolf::poly(false, &[at.clone()(586.0, 682.0), at.clone()(568.0, 722.0), at.clone()(560.0, 722.0)])));
        }) as MoreFn }); wolf::add(art, 10.5, Some(jewel::RED.clone()), _ha290, &[buddy::shape(at.clone(), true, &[532.0, 680.0, 505.0, 672.0, 474.0, 675.0, 482.0, 705.0, 500.0, 725.0, 532.0, 692.0, 532.0, 692.0, 564.0, 725.0, 582.0, 705.0, 590.0, 675.0, 559.0, 672.0])]) };
    }
    {
        let mut num: i32 = 0;
        while (num < 2) {
            let mut m: f64 = ((((if ((num != 0)) { 1 } else { (-(1)) }))) as f64);
            let mut back: f64 = ((-(0.3)) as f64).max((((1.0) as f64).min((art.ear.clone()[(num) as usize].clone()) as f64)) as f64);
            let mut at2: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut back = back.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
            let mut num2: f64 = ((0.0) as f64).max(((420.0 - y)) as f64);
            return { let mut _sc = _snap.clone_proj(); buddy::fix(&mut _sc, (489.0 + (m * (((489.0 - x) + ((num2 * 0.22) * back))))), (y + ((num2 * 0.18) * back)), (1.0 - ((num2 * 0.07) * back))) };
            }) };
            let mut shape: Geometry = buddy::shape(at2.clone(), true, &[444.0, 364.0, 444.0, 364.0, 400.0, 298.0, 332.0, 225.0, 332.0, 225.0, 302.0, 285.0, 293.0, 347.0, 293.0, 347.0, 281.0, 352.0, 283.0, 405.0, 320.0, 460.0, 320.0, 460.0, 400.0, 440.0]);
            { let _ha291 = Some({ let mut at2 = at2.clone(); let mut shape = shape.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            dc.push_clip(&(shape.clone()));
            if (_art.head_sin > 0.0) {
                dc.draw_geometry(Some(&(jewel::RED.clone())), None, &(buddy::shape(at2.clone(), true, &[330.0, 215.0, 330.0, 215.0, 270.0, 300.0, 265.0, 420.0, 325.0, 475.0, 325.0, 475.0, 390.0, 400.0, 390.0, 400.0, 345.0, 320.0])));
                let mut array: Vec<f64> = vec![353.0, 383.0, 414.0];
                for num2 in array.clone().iter().cloned() {
                    dc.draw_geometry(Some(&(jewel::BLOSSOM.clone())), None, &(buddy::oval(at2.clone(), (((if ((num2 == 383.0)) { 334 } else { 341 })) as f64), num2, 20.0, 19.0, 0.0)));
                }
                dc.draw_geometry(Some(&(jewel::BLOSSOM.clone())), None, &(buddy::shape(at2.clone(), true, &[340.0, 345.0, 376.0, 385.0, 350.0, 440.0, 335.0, 400.0])));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape(at2.clone(), true, &[331.0, 222.0, 331.0, 222.0, 338.0, 300.0, 376.0, 390.0, 376.0, 390.0, 470.0, 400.0, 470.0, 400.0, 440.0, 340.0])));
            } else {
                dc.draw_geometry(Some(&(jewel::RED.clone())), None, &(buddy::shape(at2.clone(), true, &[330.0, 215.0, 330.0, 215.0, 270.0, 300.0, 265.0, 420.0, 325.0, 475.0, 325.0, 475.0, 300.0, 400.0, 308.0, 300.0])));
            }
            dc.pop();
            }) as MoreFn }); wolf::add(art, 11.8, Some(wolf::SNOW.clone()), _ha291, &[shape.clone(), wolf::cone(at2.clone()(360.0, 400.0), 3.0, at2.clone()(338.0, 250.0), 0.8)]) };
            { let _o = num; num += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows(art, 489.0) {
        dc.draw_geometry(Some(&(jewel::ROSE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[436.0, 434.0, 436.0, 434.0, 540.0, 434.0, 550.0, 445.0, 555.0, 462.0, 548.0, 484.0, 535.0, 489.0, 440.0, 489.0, 430.0, 478.0, 424.0, 461.0, 430.0, 445.0])));
        dc.draw_geometry(Some(&(jewel::BLOSSOM.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 535.0, 462.0, 19.0, 27.0, 0.0)));
        {
            let mut i: i32 = 0;
            while (i < 4) {
                let mut num: f64 = (((438 + (i * 26))) as f64);
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[(num + 4.0), 430.0, (num + 4.0), 430.0, (num - 1.0), 458.0, (num + 18.0), 492.0, (num + 18.0), 492.0, (num + 27.0), 488.0, (num + 10.0), 460.0, (num + 16.0), 430.0, (num + 16.0), 430.0])));
                { let _o = i; i += 1; _o };
            }
        }
    }
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (489.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, (489.0 + (m * 72.0))) {
            dc.draw_geometry(Some(&(jewel::BLOSSOM.clone())), None, &(buddy::oval(func2.clone(), 81.0, 608.0, 20.0, 10.0, 0.0)));
            if !(buddy::lid(art, dc, (489.0 + (m * 75.0)), 562.0, 40.0, jewel::BROWN.clone(), 7.0)) {
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, jewel::LID_PINK.clone(), 8.0))), &(buddy::shape(func2.clone(), false, &[128.0, 517.0, 90.0, 519.0, 52.0, 532.0, 32.0, 556.0])));
                let mut geometry: Geometry = buddy::shape(func2.clone(), true, &[34.0, 574.0, 42.0, 550.0, 58.0, 539.0, 82.0, 536.0, 108.0, 540.0, 104.0, 566.0, 92.0, 584.0, 72.0, 593.0, 46.0, 591.0]);
                dc.push_transform(&(Transform::Translate((art.look_x * 0.7), (art.look_y * 0.5))));
                dc.draw_geometry(Some(&(jewel::BROWN.clone())), None, &(geometry.clone()));
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 5.0))), &(buddy::shape(func2.clone(), false, &[79.0, 536.0, 86.0, 562.0, 76.0, 594.0])));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::heart(func2.clone(), 57.0, 549.0, 9.0, 0.0)));
                dc.pop();
                let mut pen: Pen = buddy::ink_fn(art, jewel::BROWN.clone(), 6.0);
                dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(func2.clone(), false, &[138.0, 517.0, 100.0, 524.0, 60.0, 534.0, 36.0, 556.0, 28.0, 580.0])));
                dc.draw_line(&(pen.clone()), func2.clone()(128.0, 520.0), func2.clone()(120.0, 552.0));
                dc.draw_line(&(buddy::ink_fn(art, jewel::BROWN.clone(), 5.0)), func2.clone()(102.0, 524.0), func2.clone()(110.0, 516.0));
                dc.draw_line(&(buddy::ink_fn(art, jewel::BROWN.clone(), 5.0)), func2.clone()(84.0, 527.0), func2.clone()(90.0, 517.0));
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, jewel::BROWN.clone(), 4.0))), &(buddy::shape(func2.clone(), false, &[112.0, 578.0, 98.0, 592.0, 74.0, 600.0])));
            }
        }
    }
    if buddy::shows(art, 489.0) {
        dc.draw_geometry(Some(&(jewel::RED.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 490.0, 594.0, 8.0, 0.0)));
        buddy::open_mouth(art, dc, 489.0, 614.0, 13.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, jewel::RED.clone(), 5.0))), &(wolf::poly(false, &[buddy::f(art, 476.0, 612.0), buddy::f(art, 484.0, 612.0), buddy::f(art, 490.0, 607.0), buddy::f(art, 496.0, 612.0), buddy::f(art, 503.0, 612.0)])));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(jewel::RED.clone(), 0.5))), &(wolf::poly(true, &[buddy::f(art, 493.0, 612.0), buddy::f(art, 501.0, 612.0), buddy::f(art, 497.0, 620.0)])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 489.0) {
        { let _ha292 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha293 = buddy::ink_fn(art, jewel::RED.clone(), 8.0); buddy::write(art, dc, _ha292, "JEWEL".to_string(), 494.0, 520.0, 44.0, _ha293) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    if (art.sin > 0.1) {
        dc.draw_geometry(None, Some(&(cat::line(jewel::RED.clone(), 0.7))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[442.0, 727.0, 425.0, 716.0, 410.0, 726.0, 425.0, 736.0, 442.0, 727.0])));
        dc.draw_geometry(None, Some(&(cat::line(jewel::ROSE.clone(), 0.7))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[442.0, 727.0, 460.0, 716.0, 474.0, 726.0, 460.0, 736.0, 442.0, 727.0])));
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    if (art.sin > -(0.2)) {
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                let mut point: Point = at.clone()((((i) as f64) * 1.9), 6.2);
                dc.draw_line(&(cat::line(jewel::RED.clone(), 1.1)), cat::p(point.x, (point.y + 0.4)), cat::p(point.x, (point.y - 3.4)));
                i += 2;
            }
        }
    }
}

