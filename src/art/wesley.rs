#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static BLUE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#59738F".to_string()));
pub static FIN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6987A7".to_string()));
pub static NAVY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#33475C".to_string()));
pub static WHITE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F8F7F3".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A01E24".to_string()));
pub static TAN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#DBAF93".to_string()));
pub static TAN_DEEP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#9A705C".to_string()));
pub static CREAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F3E6D3".to_string()));
pub static PEACH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F5CDB9".to_string()));
pub static EYE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#3F2B26".to_string()));
pub static LICK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D4667A".to_string()));
pub static PICK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#DB4A5B".to_string()));
pub static LINE2: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CFC8B4".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "WESLEY!".to_string();
    buddy::measure(art, 0.142, 0.88, 500.0, 590.0, 950.0, 900.0);
    buddy::stand_square(art);
    art.one_piece = true;
    art.face_you = 0.5;
    art.head_room = 6.0;
    art.round = 34.0;
    art.head_low = 24.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 330.0, 70.0, 341.0, 130.0, 380.0, 175.0, 430.0, 210.0, 490.0, 232.0, 560.0, 243.0, 630.0, 244.0, 685.0, 222.0, 722.0, 140.0, 744.0, 0.0, 750.0])));
    art.bump = 4.0;
    art.bump_y = 610.0;
    art.bump_r = 18.0;
    buddy::rings(art, &[900.0, 125.0, 880.0, 165.0, 840.0, 208.0, 780.0, 236.0, 700.0, 246.0, 640.0, 243.0]);
    buddy::legs(art, 43.0, 27.0, 30.0);
    buddy::arms(art, 282.0, 640.0, 335.0, 755.0, 33.0, 21.0);
    art.hand_x = 21.0;
    art.arm_r = 5.4;
    art.hand_r = 4.2;
    { let _av = wesley::BLUE.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    art.arm_brush = wesley::FIN.clone();
    art.leg_brush = wesley::RED.clone();
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if (moving && (act != Act::Play)) {
        p[(19) as usize] += (((((if run { 11 } else { 6 }))) as f64) * ((art.bd_stride) as f64).sin());
        { let _av = 25.0; p[(13) as usize] = _av; p[(10) as usize] = _av };
        { let _av = 17.0; p[(15) as usize] = _av; p[(12) as usize] = _av };
    }
}

pub fn add_behind(art: &mut Art) {
    let mut wag: f64 = (art.pose.clone()[(16) as usize].clone() * 0.13);
    let mut turn: f64 = (-(0.9) * buddy::aside(art));
    let mut func: Rc<dyn Fn(f64, f64, f64) -> Point> = { let mut wag = wag.clone(); let mut turn = turn.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64, w: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, (((_snap.bd_b.clone()[(0) as usize].clone() - 24.0) - (u * ((turn) as f64).cos())) - (w * ((turn) as f64).sin())), ((-(3.0)) as f64).min((((_snap.bd_b.clone()[(1) as usize].clone() - 1.0) - v)) as f64), (((u * ((turn) as f64).sin()) - (w * ((turn) as f64).cos())) + ((wag * u) * 0.08)), 0.3) }}) };
    let mut num: f64 = (wolf::near(art, (-(30.0) * ((turn) as f64).cos()), (30.0 * ((turn) as f64).sin())) - 2.0);
    wolf::add(art, num, Some(wesley::FIN.clone()), None, &[wolf::cone(func.clone()(-(4.0), 4.0, 0.0), 6.0, func.clone()(9.0, 6.0, 0.0), 2.6)]);
    let mut low: Point = func.clone()(9.0, 6.0, 0.0);
    let mut point: Point = func.clone()(15.0, 19.0, 0.0);
    let mut along: Vector = (point - low);
    let mut side: Vector = Vector::default();
    side = Vector::new((0.0 - along.y), along.x);
    side = side.normalize();
    let mut list: Vec<Geometry> = Vec::new();
    {
        let mut num2: i32 = 0;
        while (num2 < 3) {
            let mut point2: Point = (low + (along * ((0.35 + (0.27 * ((num2) as f64))))));
            list.push(Geometry::ellipse((point2 + (side * 5.6)), 1.5, 1.5));
            list.push(Geometry::ellipse((point2 - (side * 5.6)), 1.5, 1.5));
            { let _o = num2; num2 += 1; _o };
        }
    }
    wolf::add(art, (num - 0.2), Some(wesley::WHITE.clone()), None, &(list.clone()));
    { let _ha656 = Some({ let mut low = low.clone(); let mut along = along.clone(); let mut side = side.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    {
        let mut i: i32 = 0;
        while (i < 3) {
            let mut point3: Point = (low + (along * ((0.35 + (0.27 * ((i) as f64))))));
            dc.draw_ellipse(Some(&(wesley::WHITE.clone())), None, (point3 + (side * 2.0)), 0.7, 0.7);
            dc.draw_ellipse(Some(&(wesley::WHITE.clone())), None, (point3 - (side * 2.0)), 0.7, 0.7);
            { let _o = i; i += 1; _o };
        }
    }
    }) as MoreFn }); wolf::add(art, (num + 0.1), Some(wesley::BLUE.clone()), _ha656, &[wolf::poly(true, &[(low - (side * 2.4)), ((low + (along * 0.2)) - (side * 4.4)), (point - (side * 3.6)), (point + (along * 0.08)), (point + (side * 3.6)), ((low + (along * 0.2)) + (side * 4.4)), (low + (side * 2.4))])]) };
    { let _ha657 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = buddy::heart(buddy::flat_fn(), x, y, r, (0.2 * ((i) as f64).sin()));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 2) == 0)) { wesley::PICK.clone() } else { wesley::FIN.clone() }))), None, &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 8, 5.0, _ha657) };
}

pub fn add_extras(art: &mut Art) {
    let mut num: f64 = (3.6 * ((art.head_sin) as f64).abs());
    let mut list: Vec<Point> = Vec::new();
    let mut array: Vec<Vec<f64>> = vec![vec![372.0, -(14.0), 0.0, 1.6], vec![372.0, -(33.0), 1.0, 3.0], vec![372.0, -(33.0), -(1.0), 3.0], vec![490.0, -(27.0), 0.0, 1.6]];
    for array2 in array.clone().iter().cloned() {
        let mut point: Point = buddy::fix(art, 500.0, array2.clone()[(0) as usize].clone(), array2.clone()[(1) as usize].clone());
        {
            let mut j: i32 = 0;
            while (j < 16) {
                list.push(cat::p(((point.x + (array2.clone()[(2) as usize].clone() * num)) + (array2.clone()[(3) as usize].clone() * ((((((j) as f64) * std::f64::consts::PI) / 8.0)) as f64).cos())), (point.y + (array2.clone()[(3) as usize].clone() * ((((((j) as f64) * std::f64::consts::PI) / 8.0)) as f64).sin()))));
                { let _o = j; j += 1; _o };
            }
        }
    }
    { let _ha658 = (if ((art.head_sin < -(0.1))) { 12.8 } else { (-(9.0)) }); wolf::add(art, _ha658, Some(wesley::PICK.clone()), None, &[buddy::hull(list.clone())]) };
    {
        let mut k: i32 = 0;
        let mut _ff659 = true;
        loop {
            if !_ff659 { { let _o = k; k += 1; _o }; } _ff659 = false;
            if !((k < 2)) { break; }
            let mut m: f64 = ((((if ((k == 0)) { 1 } else { (-(1)) }))) as f64);
            let mut cx: f64 = (500.0 - (m * 205.0));
            let mut num2: f64 = ((20.0 * art.head_sin) + ((m * 28.0) * art.head_cos));
            if (num2 < -(4.0)) {
                continue;
            }
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha660 = (0.7 * ((-(0.15)) as f64).max((art.ear.clone()[(k) as usize].clone()) as f64)); buddy::side(art, cx, (500.0 - (m * 130.0)), 475.0, 14.0, 0.7, _ha660) };
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((500.0 - (m * ((500.0 - x)))), y)}) };
            { let _ha661 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            if (_art.head_sin > 0.2) {
                dc.draw_geometry(Some(&(wesley::PEACH.clone())), None, &(buddy::shape(at.clone(), true, &[392.0, 488.0, 392.0, 488.0, 372.0, 484.0, 358.0, 492.0, 345.0, 540.0, 345.0, 540.0, 366.0, 522.0])));
            }
            }) as MoreFn }); wolf::add(art, 12.6, Some(wesley::TAN.clone()), _ha661, &[buddy::shape(at.clone(), true, &[397.0, 490.0, 385.0, 463.0, 345.0, 449.0, 306.0, 459.0, 301.0, 459.0, 294.0, 463.0, 284.0, 456.0, 277.0, 470.0, 281.0, 488.0, 267.0, 489.0, 264.0, 500.0, 270.0, 512.0, 250.0, 562.0, 237.0, 612.0, 245.0, 648.0, 280.0, 664.0, 313.0, 650.0, 329.0, 602.0, 342.0, 547.0, 366.0, 522.0])]) };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(wesley::WHITE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[500.0, 377.0, 555.0, 392.0, 595.0, 435.0, 625.0, 490.0, 672.0, 580.0, 703.0, 700.0, 703.0, 900.0, 703.0, 900.0, 297.0, 900.0, 297.0, 900.0, 297.0, 700.0, 328.0, 580.0, 375.0, 490.0, 405.0, 435.0, 445.0, 392.0])));
    if buddy::shows(art, 500.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wesley::EYE.clone(), 10.0))), &(wolf::poly(false, &[buddy::f(art, 467.0, 368.0), buddy::f(art, 484.0, 363.0)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wesley::EYE.clone(), 10.0))), &(wolf::poly(false, &[buddy::f(art, 516.0, 363.0), buddy::f(art, 533.0, 368.0)])));
        dc.draw_geometry(Some(&(wesley::RED.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[461.0, 400.0, 461.0, 400.0, 539.0, 400.0, 539.0, 400.0, 540.0, 410.0, 530.0, 420.0, 470.0, 420.0, 460.0, 410.0])));
        {
            let mut i: i32 = 0;
            while (i < 6) {
                let mut num: f64 = (((461 + (i * 13))) as f64);
                dc.draw_geometry(Some(&(wesley::WHITE.clone())), None, &(wolf::poly(true, &[buddy::f(art, num, 396.0), buddy::f(art, (num + 13.0), 396.0), buddy::f(art, (num + 6.5), 408.0)])));
                { let _o = i; i += 1; _o };
            }
        }
    }
    let mut array: Vec<f64> = vec![422.0, 577.0];
    for num2 in array.clone().iter().cloned() {
        if buddy::shows(art, num2) {
            {
                let mut k: i32 = -(1);
                while (k <= 1) {
                    let mut num3: f64 = ((((if ((k == 0)) { 13 } else { 7 }))) as f64);
                    dc.draw_line(&(buddy::ink_fn(art, wesley::NAVY.clone(), 4.0)), buddy::f(art, ((num2 + (11.0 * ((k) as f64))) - 2.0), (381.0 - num3)), buddy::f(art, ((num2 + (11.0 * ((k) as f64))) + 2.0), (381.0 + num3)));
                    { let _o = k; k += 1; _o };
                }
            }
        }
    }
    let mut geometry: Geometry = buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[500.0, 446.0, 575.0, 460.0, 632.0, 505.0, 666.0, 570.0, 671.0, 630.0, 645.0, 685.0, 585.0, 725.0, 500.0, 739.0, 415.0, 725.0, 355.0, 685.0, 329.0, 630.0, 334.0, 570.0, 368.0, 505.0, 425.0, 460.0]);
    dc.draw_geometry(Some(&(wesley::TAN.clone())), None, &(geometry.clone()));
    dc.push_clip(&(geometry.clone()));
    dc.draw_geometry(Some(&(wesley::CREAM.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[447.0, 430.0, 447.0, 430.0, 553.0, 430.0, 553.0, 430.0, 550.0, 490.0, 530.0, 540.0, 510.0, 580.0, 508.0, 605.0, 522.0, 632.0, 560.0, 645.0, 690.0, 640.0, 690.0, 640.0, 690.0, 770.0, 690.0, 770.0, 310.0, 770.0, 310.0, 770.0, 310.0, 640.0, 310.0, 640.0, 440.0, 645.0, 478.0, 632.0, 492.0, 605.0, 490.0, 580.0, 470.0, 540.0, 450.0, 490.0])));
    dc.pop();
    let mut array2: Vec<f64> = vec![-(1.0), 1.0];
    for m in array2.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (500.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, (500.0 + (m * 75.0))) {
            dc.draw_geometry(Some(&(wesley::TAN_DEEP.clone())), None, &(buddy::oval(func2.clone(), 62.0, 553.0, 15.0, 9.0, 0.2)));
            if !(buddy::lid(art, dc, (500.0 + (m * 75.0)), 600.0, 36.0, wesley::EYE.clone(), 9.0)) {
                dc.draw_geometry(Some(&(wesley::TAN_DEEP.clone())), None, &(buddy::oval(func2.clone(), 75.0, 604.0, 40.0, 32.0, 0.0)));
                dc.draw_geometry(Some(&(wesley::EYE.clone())), None, &(buddy::oval(func2.clone(), 75.0, 597.0, 41.0, 31.0, 0.0)));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha662 = (64.0 + ((m * art.look_x) * 5.0)); let _ha663 = (593.0 + (art.look_y * 5.0)); buddy::oval(func2.clone(), _ha662, _ha663, 13.0, 13.0, 0.0) }));
            }
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wesley::TAN_DEEP.clone(), 5.0))), &(wolf::poly(false, &[func2.clone()(94.0, 687.0), func2.clone()(75.0, 683.0), func2.clone()(79.0, 704.0), func2.clone()(60.0, 692.0), func2.clone()(66.0, 712.0), func2.clone()(47.0, 701.0), func2.clone()(48.0, 718.0)])));
        }
    }
    if buddy::shows(art, 500.0) {
        dc.draw_geometry(Some(&(wesley::PEACH.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 500.0, 660.0, 43.0, 36.0, 0.0)));
        buddy::open_mouth(art, dc, 501.0, 664.0, 20.0);
        dc.draw_geometry(Some(&(wesley::LICK.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[484.0, 662.0, 484.0, 662.0, 502.0, 657.0, 522.0, 662.0, 522.0, 662.0, 520.0, 678.0, 503.0, 685.0, 487.0, 678.0])));
        dc.draw_geometry(Some(&(wesley::TAN_DEEP.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 501.0, 641.0, 11.0, 9.0, 0.0)));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wesley::EYE.clone(), 5.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[472.0, 655.0, 480.0, 661.0, 492.0, 660.0, 501.0, 652.0, 501.0, 652.0, 510.0, 660.0, 522.0, 661.0, 530.0, 654.0])));
        dc.draw_line(&(buddy::ink_fn(art, wesley::EYE.clone(), 4.0)), buddy::f(art, 501.0, 645.0), buddy::f(art, 501.0, 654.0));
    }
}

pub fn sleeve(art: &mut Art, shoulder: Point, hand: Point, way: Vector, arm: Vec<Point>) -> Geometry {
    let num = ((hand - shoulder).length() / 16.0).max(0.0).min(1.0);
    let point = hand + way * (2.0 + 4.0 * num);
    let vector = Vector::new(-way.y, way.x);
    let vector2 = Vector::new((shoulder.x - art.q[4]) / 14.0, 0.7);
    let num2 = (3.4 * num) * (-1.0_f64).max((1.0_f64).min(1.4 * (vector * vector2)));
    let array = [5.2, 5.9, 6.1, 5.8, 5.1, 4.1, 2.9, 1.8, 0.9];
    let mut array2 = vec![Point::default(); array.len()];
    for i in 0..array2.len() { let t = (i as f64) / ((array2.len() - 1) as f64); array2[i] = (shoulder + (point - shoulder) * t) + vector * (num2 * 4.0 * t * (1.0 - t)); }
    let mut line = Vec::with_capacity(array2.len() * 4);
    for i in 0..array2.len() { let o = array2[i] + vector * array[i]; line.push(o.x); line.push(o.y); }
    for i in (0..array2.len()).rev() { let o = array2[i] - vector * array[i]; line.push(o.x); line.push(o.y); }
    wolf::poly(true, &buddy::smooth(true, &line))
}
pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 500.0) {
        { let _ha664 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha665 = buddy::ink_fn(art, wesley::WHITE.clone(), 8.0); buddy::write(art, dc, _ha664, "WESLEY".to_string(), 504.0, 590.0, 46.0, _ha665) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(wesley::WHITE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[291.0, 600.0, 291.0, 600.0, 291.0, 735.0, 304.0, 810.0, 345.0, 870.0, 420.0, 925.0, 580.0, 925.0, 655.0, 870.0, 696.0, 810.0, 709.0, 735.0, 709.0, 600.0, 709.0, 600.0])));
    if (art.sin > -(0.1)) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wesley::RED.clone(), 6.0))), &(wolf::poly(false, &[buddy::t(art, 490.0, 768.0), buddy::t(art, 522.0, 766.0), buddy::t(art, 540.0, 774.0), buddy::t(art, 522.0, 786.0), buddy::t(art, 512.0, 800.0), buddy::t(art, 484.0, 793.0)])));
        let mut array: Vec<f64> = vec![768.0, 777.0, 786.0];
        for num in array.clone().iter().cloned() {
            dc.draw_line(&(buddy::ink_fn(art, wesley::RED.clone(), 5.0)), buddy::t(art, 462.0, (num - 2.0)), buddy::t(art, 502.0, (num + 6.0)));
        }
        dc.draw_geometry(Some(&(wesley::TAN.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 421.0, 840.0, 25.0, 32.0, 0.35)));
        dc.draw_geometry(Some(&(wesley::TAN.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 578.0, 840.0, 25.0, 32.0, -(0.35))));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wesley::LINE2.clone(), 5.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[447.0, 856.0, 447.0, 856.0, 553.0, 856.0, 553.0, 856.0, 540.0, 885.0, 500.0, 900.0, 460.0, 885.0])));
    }
}

