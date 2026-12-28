#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static PETAL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F9B4CB".to_string()));
pub static PETAL_EDGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E58DB0".to_string()));
pub static PALE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F8DAE9".to_string()));
pub static HAIR_LINE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#DA8CAE".to_string()));
pub static ROSE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C94D79".to_string()));
pub static ASH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A9A9AB".to_string()));
pub static SILVER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D9DCDE".to_string()));
pub static JET: LazyLock<Brush> = LazyLock::new(|| wolf::b("#0B0A0B".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "NEONA!".to_string();
    buddy::measure(art, 0.116, 0.97, 498.0, 575.0, 940.0, 880.0);
    buddy::stand_square(art);
    art.head_room = 17.0;
    art.round = 18.4;
    art.deep = 0.94;
    art.head_low = 20.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 428.0, 60.0, 432.0, 110.0, 455.0, 141.0, 495.0, 155.0, 545.0, 154.0, 600.0, 140.0, 648.0, 104.0, 685.0, 52.0, 705.0, 0.0, 711.0])));
    art.bump = 1.0;
    art.bump_y = 640.0;
    art.bump_r = 7.0;
    buddy::rings(art, &[880.0, 76.0, 850.0, 90.0, 800.0, 101.0, 740.0, 99.0, 700.0, 90.0, 670.0, 78.0]);
    buddy::legs(art, 38.0, 34.0, 35.0);
    buddy::arms(art, 408.0, 716.0, 336.0, 726.0, 36.0, 15.0);
    art.bd_skin = neona::PETAL.clone();
    { let _av = neona::JET.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    let mut num: f64 = 0.5711986642890533;
    let mut num2: f64 = ((4.6 * art.bd_go) + ((if (((act == Act::Jump) || (act == Act::Dizzy))) { 4.0 } else { 0.0 })));
    if (num2 > 0.05) {
        art.neona_spin = (((art.neona_spin + (dt * num2))) % num);
    } else if (art.neona_spin > 0.0) {
        art.neona_spin += (dt * 0.8);
        if (art.neona_spin >= num) {
            art.neona_spin = 0.0;
        }
    }
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(18) as usize] += (6.0 * (((art.bd_stride * 2.0)) as f64).sin());
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut d: f64 = (art.bd_stride + (((i) as f64) * std::f64::consts::PI));
                p[((10 + (i * 3))) as usize] = ((15.0 * ((d) as f64).cos()) + 4.0);
                p[((11 + (i * 3))) as usize] = -(27.0);
                p[((12 + (i * 3))) as usize] = 17.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn chain(dc: &mut DrawingContext, mut line: Vec<Point>, mut size: f64) {
    let mut num: f64 = 0.0;
    let mut num2: i32 = 0;
    {
        let mut i: i32 = 1;
        while (i < (line.clone().len() as i32)) {
            let mut vector: Vector = (line.clone()[(i) as usize].clone() - line.clone()[((i - 1)) as usize].clone());
            let mut length: f64 = vector.length();
            if !(((length < 0.01))) {
                vector /= length;
                let mut angle: f64 = ((((vector.y) as f64).atan2((vector.x) as f64) * 180.0) / std::f64::consts::PI);
                {
                    while (num <= length) {
                        let mut center: Point = (line.clone()[((i - 1)) as usize].clone() + (vector * num));
                        dc.push_transform(&(Transform::Rotate(angle, center.x, center.y)));
                        let mut num3: f64 = ((if ((({ let _o = num2; num2 += 1; _o } % 2) == 0)) { 0.62 } else { 0.2 }));
                        dc.draw_ellipse(None, Some(&(cat::line(neona::ASH.clone(), (size * 0.52)))), center, size, (size * num3));
                        dc.draw_ellipse(None, Some(&(cat::line(neona::SILVER.clone(), (size * 0.34)))), center, size, (size * num3));
                        dc.pop();
                        num += (size * 1.55);
                    }
                }
                num -= length;
            }
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_behind(art: &mut Art) {
    { let _ha407 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = ((if (((i % 3) == 0)) { buddy::heart(buddy::flat_fn(), x, y, r, 0.2) } else { ((if (((i % 3) == 1)) { buddy::oval(buddy::flat_fn(), x, y, (r * 0.5), r, ((_art.bd_clock * 2.0) + ((i) as f64))) } else { buddy::star(buddy::flat_fn(), x, y, r, 0.4, 4) })) }));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 3) == 0)) { neona::ROSE.clone() } else { ((if (((i % 3) == 1)) { neona::PETAL.clone() } else { neona::JET.clone() })) }))), None, &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 9, 4.8, _ha407) };
}

pub fn add_petals(art: &mut Art) {
    let mut back: bool = (art.head_sin < -(0.12));
    let mut plain: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, 498.0, 498.0, 590.0, -(8.0), 0.36, 0.0);
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut back = back.clone(); let mut plain = plain.clone(); Rc::new(move |x: f64, y: f64| {plain.clone()((if back { ((996.0 - x)) } else { x }), y)}) };
    let mut num: f64 = (1.0 + (0.05 * art.ear.clone()[(0) as usize].clone()));
    let mut num2: f64 = (0.0 - (art.head_sin * ((((art.pose.clone()[(19) as usize].clone() * std::f64::consts::PI) / 180.0)) as f64).sin()));
    let mut array: Vec<Geometry> = vec![Geometry::Empty; (12) as usize];
    let mut seams: Vec<Vec<Point>> = vec![Vec::new(); (11) as usize];
    array[(0) as usize] = buddy::oval(at.clone(), 498.0, 590.0, 195.0, 195.0, 0.0);
    let mut array2: Vec<f64> = vec![335.0, 344.0, 356.0, 349.0, 340.0, 306.0, 306.0, 340.0, 349.0, 356.0, 344.0];
    {
        let mut num3: i32 = 0;
        while (num3 < 11) {
            let mut num4: f64 = (((((((num3) as f64) * std::f64::consts::PI) * 2.0) / 11.0) + art.neona_spin) + num2);
            let mut num5: f64 = (art.neona_spin / 0.5711986642890533);
            let mut num6: f64 = (((array2.clone()[(num3) as usize].clone() + (((array2.clone()[((((num3 + 1)) % 11)) as usize].clone() - array2.clone()[(num3) as usize].clone())) * num5))) * num);
            let mut dx: f64 = ((num4) as f64).sin();
            let mut dy: f64 = (0.0 - ((num4) as f64).cos());
            let mut at2: Rc<dyn Fn(f64, f64) -> Point> = { let mut at = at.clone(); let mut dx = dx.clone(); let mut dy = dy.clone(); Rc::new(move |u: f64, v: f64| {at.clone()(((498.0 + (dx * u)) + (dy * v)), ((590.0 + (dy * u)) - (dx * v)))}) };
            array[((num3 + 1)) as usize] = buddy::shape(at2.clone(), true, &[60.0, 25.0, (num6 * 0.5), 50.0, (num6 * 0.76), 61.0, (num6 * 0.94), 42.0, num6, 0.0, (num6 * 0.94), -(42.0), (num6 * 0.76), -(61.0), (num6 * 0.5), -(50.0), 60.0, -(25.0)]);
            let mut num7: f64 = (num4 + (std::f64::consts::PI / 11.0));
            seams[(num3) as usize] = vec![at.clone()((498.0 + (120.0 * ((num7) as f64).sin())), (590.0 - (120.0 * ((num7) as f64).cos()))), at.clone()((498.0 + (210.0 * ((num7) as f64).sin())), (590.0 - (210.0 * ((num7) as f64).cos())))];
            { let _o = num3; num3 += 1; _o };
        }
    }
    let mut outlined_path_geometry: Geometry = wolf::group(&(array.clone())).outlined();
    { let _ha408 = Some({ let mut at = at.clone(); let mut seams = seams.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    let mut pen: Pen = cat::line(neona::PETAL_EDGE.clone(), 0.8);
    let mut array3: Vec<Vec<Point>> = seams.clone();
    for array4 in array3.clone().iter().cloned() {
        dc.draw_line(&(pen.clone()), array4.clone()[(0) as usize].clone(), array4.clone()[(1) as usize].clone());
    }
    if (_art.head_sin < -(0.35)) {
        let mut pen2: Pen = buddy::ink_fn(_art, neona::JET.clone(), 11.0);
        buddy::write(_art, dc, at.clone(), "NEONA".to_string(), 504.0, 590.0, 56.0, pen2.clone());
        dc.draw_line(&(pen2.clone()), at.clone()(484.0, 622.0), at.clone()(520.0, 556.0));
    }
    }) as MoreFn }); wolf::add(art, (if back { 13.0 } else { (-(6.0)) }), Some(neona::PETAL.clone()), _ha408, &[outlined_path_geometry.clone()]) };
}

pub fn add_extras(art: &mut Art) {
    neona::add_petals(art);
    let mut array: Vec<f64> = vec![340.0, 657.0];
    for num in array.clone().iter().cloned() {
        let mut cx: f64 = num;
        let mut ear2: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, cx, cx, 600.0, 1.0, 0.7, 0.0);
        if !(((art.head_sin > -(0.12)))) {
            continue;
        }
        { let _ha409 = buddy::side_depth(art, cx); let _ha410 = Some({ let mut cx = cx.clone(); let mut ear2 = ear2.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        if (cx < 498.0) {
            dc.draw_line(&(cat::line(neona::ASH.clone(), 1.4)), ear2.clone()(355.0, 630.0), ear2.clone()(351.0, 644.0));
            dc.draw_line(&(cat::line(neona::SILVER.clone(), 0.8)), ear2.clone()(355.0, 630.0), ear2.clone()(351.0, 644.0));
        }
        }) as MoreFn }); wolf::add(art, _ha409, Some(neona::PALE.clone()), _ha410, &[buddy::oval(ear2.clone(), cx, 600.0, 26.0, 28.0, 0.0)]) };
    }
    if (!(((art.pose.clone()[(0) as usize].clone() < -(9.0)))) && !(((art.sin < -(0.2))))) {
        let mut swing: f64 = ((0.8 * (((art.bd_clock * 1.9)) as f64).sin()) + ((2.5 * art.bd_go) * ((art.bd_stride) as f64).sin()));
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut swing = swing.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
        let mut point: Point = { let mut _sc = _snap.clone_proj(); buddy::at(&mut _sc, { let mut _sc = _snap.clone_proj(); buddy::up(&mut _sc, y) }, 12.4, ((((498.0 - x)) * 0.116) + (swing * 0.3)), 0.2) };
        return cat::p(point.x, ((point.y) as f64).min((0.0) as f64));
        }) };
        let mut geometry: Geometry = buddy::shape(at.clone(), true, &[548.0, 847.0, 548.0, 847.0, 520.0, 826.0, 509.0, 803.0, 516.0, 783.0, 534.0, 780.0, 550.0, 791.0, 550.0, 791.0, 566.0, 780.0, 584.0, 784.0, 592.0, 802.0, 582.0, 826.0]);
        { let _ha411 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        let mut pen: Pen = buddy::ink_fn(_art, neona::JET.clone(), 5.0);
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(531.0, 834.0), at.clone()(538.0, 812.0), at.clone()(543.0, 822.0), at.clone()(547.0, 804.0)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(547.0, 818.0), at.clone()(558.0, 799.0), at.clone()(559.0, 815.0)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[at.clone()(564.0, 812.0), at.clone()(566.0, 799.0), at.clone()(573.0, 808.0), at.clone()(576.0, 793.0)])));
        }) as MoreFn }); wolf::add(art, 10.2, Some(neona::PETAL.clone()), _ha411, &[geometry.clone()]) };
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(neona::PALE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[498.0, 477.0, 498.0, 477.0, 545.0, 503.0, 582.0, 543.0, 598.0, 580.0, 606.0, 602.0, 606.0, 602.0, 618.0, 565.0, 624.0, 533.0, 624.0, 533.0, 632.0, 570.0, 632.0, 610.0, 622.0, 648.0, 592.0, 684.0, 550.0, 702.0, 498.0, 720.0, 446.0, 702.0, 404.0, 684.0, 374.0, 648.0, 364.0, 610.0, 364.0, 570.0, 372.0, 533.0, 372.0, 533.0, 378.0, 565.0, 390.0, 602.0, 390.0, 602.0, 398.0, 580.0, 414.0, 543.0, 451.0, 503.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, neona::HAIR_LINE.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[350.0, 563.0, 357.0, 520.0, 390.0, 468.0, 440.0, 436.0, 470.0, 430.0, 498.0, 438.0, 498.0, 438.0, 526.0, 430.0, 556.0, 436.0, 606.0, 468.0, 640.0, 520.0, 651.0, 556.0])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (498.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        let mut num: f64 = (498.0 + (m * 72.0));
        if buddy::shows(art, num) {
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 8.0))), &(wolf::poly(false, &[func2.clone()(17.0, 573.0), func2.clone()(60.0, 568.0), func2.clone()(98.0, 565.0)])));
            if (((art.neona_wink && (m > 0.0)) && !(art.closed)) && !(art.swirl)) {
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 9.0))), &(buddy::shape(func2.clone(), false, &[28.0, 626.0, 48.0, 611.0, 74.0, 604.0, 100.0, 606.0, 122.0, 614.0])));
                dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 6.0)), func2.clone()(104.0, 607.0), func2.clone()(116.0, 598.0));
                dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 6.0)), func2.clone()(114.0, 611.0), func2.clone()(128.0, 604.0));
            } else if !(buddy::lid(art, dc, num, 612.0, 34.0, buddy::COAL.clone(), 8.0)) {
                let mut geometry: Geometry = buddy::shape(func2.clone(), true, &[118.0, 594.0, 118.0, 594.0, 80.0, 591.0, 45.0, 595.0, 26.0, 606.0, 26.0, 606.0, 40.0, 630.0, 75.0, 645.0, 105.0, 632.0, 118.0, 612.0]);
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(geometry.clone()));
                dc.push_clip(&(geometry.clone()));
                let mut num2: f64 = ((m * art.look_x) * 6.0);
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(func2.clone(), (72.0 + num2), 598.0, 26.0, 25.0, 0.0)));
                dc.draw_geometry(Some(&((if ((m < 0.0)) { neona::HAIR_LINE.clone() } else { neona::ASH.clone() }))), None, &(buddy::oval(func2.clone(), (72.0 + num2), 600.0, 17.0, 14.0, 0.0)));
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(func2.clone(), (72.0 + num2), 595.0, 14.0, 9.0, 0.0)));
                dc.pop();
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 7.0))), &(buddy::shape(func2.clone(), false, &[18.0, 604.0, 45.0, 593.0, 80.0, 587.0, 124.0, 587.0])));
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 6.0))), &(buddy::shape(func2.clone(), false, &[40.0, 631.0, 58.0, 641.0, 78.0, 643.0, 98.0, 634.0, 113.0, 616.0, 121.0, 593.0])));
                dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0)), func2.clone()(116.0, 611.0), func2.clone()(126.0, 613.0));
                dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0)), func2.clone()(109.0, 623.0), func2.clone()(116.0, 631.0));
            }
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, neona::ROSE.clone(), 7.0))), &(wolf::poly(false, &[buddy::f(art, (num - 10.0), 670.0), buddy::f(art, (num - 3.0), 655.0), buddy::f(art, (num + 3.0), 668.0), buddy::f(art, (num + 9.0), 654.0)])));
        }
    }
    if buddy::shows(art, 498.0) {
        buddy::open_mouth(art, dc, 498.0, 650.0, 11.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 7.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[480.0, 641.0, 485.0, 648.0, 493.0, 648.0, 498.0, 643.0, 498.0, 643.0, 503.0, 648.0, 511.0, 648.0, 515.0, 641.0])));
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    if !(((art.sin <= -(0.3)))) {
        dc.draw_geometry(Some(&(neona::PETAL.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[385.0, 660.0, 385.0, 660.0, 395.0, 700.0, 425.0, 745.0, 452.0, 770.0, 465.0, 772.0, 480.0, 755.0, 497.0, 718.0, 497.0, 718.0, 514.0, 755.0, 530.0, 772.0, 545.0, 770.0, 572.0, 745.0, 602.0, 700.0, 612.0, 660.0, 612.0, 660.0])));
        let mut list: Vec<Point> = Vec::new();
        let mut array: Vec<Point> = buddy::smooth(false, &[402.0, 700.0, 412.0, 735.0, 440.0, 770.0, 475.0, 797.0, 510.0, 812.0]);
        {
            let mut i: i32 = 0;
            while (i < (array.clone().len() as i32)) {
                let mut point: Point = array.clone()[(i) as usize].clone();
                list.push(buddy::t(art, point.x, point.y));
                { let _o = i; i += 1; _o };
            }
        }
        neona::chain(dc, list.clone(), 1.7);
        neona::chain(dc, vec![buddy::t(art, 590.0, 802.0), buddy::t(art, 604.0, 775.0)], 1.7);
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    if (art.sin < 0.0) {
        neona::chain(dc, vec![buddy::tb(art, 390.0, 775.0), buddy::tb(art, 450.0, 800.0), buddy::tb(art, 540.0, 770.0), buddy::tb(art, 600.0, 720.0)], 1.7);
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    let mut point: Point = (hand - (way * 1.6));
    neona::chain(dc, vec![(point - (vector * ((art.hand_r - 0.6)))), (point + (vector * ((art.hand_r - 0.4))))], 1.15);
}

