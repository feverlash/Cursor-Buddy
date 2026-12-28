#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static MANE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F99640".to_string()));
pub static LION: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFDC50".to_string()));
pub static MUZZLE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EEC823".to_string()));
pub static GREEN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#97CA56".to_string()));
pub static CREAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F0D9B8".to_string()));
pub static BARK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#5C4433".to_string()));
pub static SHELL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#7A5238".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EF3A47".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "KING MAN!".to_string();
    buddy::measure(art, 0.134, 0.87, 494.0, 510.0, 968.0, 885.0);
    buddy::stand_square(art);
    art.head_room = 8.0;
    art.round = 32.5;
    art.head_low = 27.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 303.0, 0.0, 303.0, 20.0, 288.0, 60.0, 284.0, 110.0, 291.0, 165.0, 314.0, 172.0, 327.0, 143.0, 336.0, 143.0, 336.0, 192.0, 372.0, 228.0, 425.0, 254.0, 488.0, 248.0, 503.0, 229.0, 498.0, 229.0, 498.0, 246.0, 545.0, 258.0, 596.0, 248.0, 609.0, 227.0, 598.0, 227.0, 598.0, 222.0, 645.0, 202.0, 682.0, 170.0, 697.0, 140.0, 688.0, 140.0, 688.0, 118.0, 712.0, 88.0, 722.0, 58.0, 714.0, 58.0, 714.0, 32.0, 733.0, 0.0, 735.0])));
    buddy::rings(art, &[885.0, 82.0, 862.0, 110.0, 820.0, 125.0, 760.0, 128.0, 715.0, 116.0]);
    buddy::legs(art, 50.0, 38.0, 40.0);
    buddy::arms(art, 388.0, 735.0, 452.0, 768.0, 30.0, 18.0);
    art.hand_x = 17.0;
    art.bd_skin = king_man::MANE.clone();
    art.body_brush = king_man::CREAM.clone();
    { let _av = king_man::GREEN.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av };
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(0) as usize] = -(21.0);
        p[(1) as usize] = -(24.0);
        p[(4) as usize] = 16.0;
        p[(5) as usize] = (-(37.0) + (1.5 * (((art.bd_stride * 2.0)) as f64).sin()));
        p[(18) as usize] = -(5.0);
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num: f64 = (art.bd_stride + (((i) as f64) * std::f64::consts::PI));
                p[((6 + (i * 2))) as usize] = (-(27.0) + (7.0 * ((num) as f64).cos()));
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((-(4.0) * ((num) as f64).sin())) as f64);
                p[((10 + (i * 3))) as usize] = (4.0 - (9.0 * ((num) as f64).cos()));
                p[((11 + (i * 3))) as usize] = (-(4.0) - ((0.0) as f64).max(((5.0 * ((num) as f64).sin())) as f64));
                p[((12 + (i * 3))) as usize] = 18.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn add_behind(art: &mut Art) {
    let mut turn: f64 = (-(1.3) * buddy::aside(art));
    let mut reach: f64 = (1.0 + (0.45 * buddy::aside(art)));
    let mut wag: f64 = (art.pose.clone()[(16) as usize].clone() * 0.13);
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut turn = turn.clone(); let mut reach = reach.clone(); let mut wag = wag.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.bd_b.clone()[(0) as usize].clone() - 14.0) - ((u * reach) * ((turn) as f64).cos())), ((-(3.0)) as f64).min(((_snap.bd_b.clone()[(1) as usize].clone() - v)) as f64), (((u * reach) * ((turn) as f64).sin()) + ((wag * u) * 0.08)), 0.3) }}) };
    let mut num: f64 = (wolf::near(art, (-(24.0) * ((turn) as f64).cos()), (24.0 * ((turn) as f64).sin())) - 2.0);
    wolf::add(art, num, Some(king_man::MANE.clone()), None, &[wolf::cone(func.clone()(-(3.0), 3.0), 2.4, func.clone()(10.0, 7.0), 1.9), wolf::cone(func.clone()(10.0, 7.0), 1.9, func.clone()(17.0, 15.0), 1.5)]);
    let mut point: Point = func.clone()(20.0, 20.0);
    wolf::add(art, (num + 0.1), Some(king_man::LION.clone()), None, &[buddy::star(buddy::flat_fn(), point.x, ((-(8.0)) as f64).min((point.y) as f64), 8.6, 0.55, 5)]);
    { let _ha324 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = buddy::star(buddy::flat_fn(), x, y, r, 0.5, 5);
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 2) == 0)) { king_man::LION.clone() } else { king_man::MANE.clone() }))), None, &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 8, 5.0, _ha324) };
}

pub fn dome_fn(art: &mut Art, mut u: f64, mut v: f64) -> Point {
    let mut num: f64 = ((((0.0) as f64).max((((1.0 - (u * u)) - (v * v))) as f64)) as f64).sqrt();
    let mut num2: f64 = (1.0 + (0.3 * art.bd_go));
    return { let _ha325 = ((buddy::up(art, 782.0) + ((14.0 * num2) * v)) + (3.0 * art.bd_go)); buddy::at(art, _ha325, (-(8.0) - ((12.0 * num2) * num)), ((19.5 * num2) * u), 0.3) };
}

pub fn add_extras(art: &mut Art) {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i < 24) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 12.0);
            let mut array: Vec<f64> = vec![1.0, 0.8, 0.45];
            for num2 in array.clone().iter().cloned() {
                let mut point: Point = king_man::dome_fn(art, (num2 * ((num) as f64).cos()), (num2 * ((num) as f64).sin()));
                list.push(cat::p(point.x, ((point.y) as f64).min((0.0) as f64)));
            }
            { let _o = i; i += 1; _o };
        }
    }
    let mut shell: Geometry = buddy::hull(list.clone());
    { let _ha326 = (0.55 * wolf::near(art, -(16.0), 0.0)); let _ha327 = Some({ let mut shell = shell.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(shell.clone()));
    dc.draw_geometry(None, Some(&(cat::line(king_man::BARK.clone(), 5.0))), &(shell.clone()));
    let mut pen: Pen = cat::line(king_man::CREAM.clone(), 1.1);
    let mut array2: Vec<f64> = vec![0.26, 0.42, 0.26, 0.42, 0.26, 0.42, 0.26];
    {
        let mut k: i32 = -(1);
        while (k <= 1) {
            {
                let mut l: i32 = 0;
                while (l < 7) {
                    let mut num5: f64 = (0.84 - (0.28 * ((l) as f64)));
                    let mut num6: f64 = (((k) as f64) * array2.clone()[(l) as usize].clone());
                    if (l < 6) {
                        king_man::seam_fn(_art, dc, pen.clone(), num6, num5, (((k) as f64) * array2.clone()[((l + 1)) as usize].clone()), (num5 - 0.28));
                    }
                    if ((l % 2) == 1) {
                        king_man::seam_fn(_art, dc, pen.clone(), num6, num5, (((k) as f64) * 0.86), (num5 * 0.8));
                    } else if (k > 0) {
                        king_man::seam_fn(_art, dc, pen.clone(), num6, num5, (0.0 - num6), num5);
                    }
                    { let _o = l; l += 1; _o };
                }
            }
            k += 2;
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, _ha326, Some(king_man::SHELL.clone()), _ha327, &[shell.clone()]) };
    {
        let mut num3: i32 = 0;
        while (num3 < 2) {
            let mut m: f64 = ((((if ((num3 == 0)) { 1 } else { (-(1)) }))) as f64);
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha328 = (0.35 * art.ear.clone()[(num3) as usize].clone()); buddy::side(art, (494.0 - (m * 165.0)), (494.0 - (m * 140.0)), 370.0, 0.0, 0.6, _ha328) };
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((494.0 - (m * ((494.0 - x)))), y)}) };
            { let _ha329 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            if (_art.head_sin > 0.1) {
                dc.draw_geometry(Some(&(king_man::BARK.clone())), None, &(buddy::shape(at.clone(), true, &[309.0, 313.0, 309.0, 313.0, 313.0, 330.0, 326.0, 344.0, 326.0, 344.0, 310.0, 356.0, 310.0, 356.0, 307.0, 335.0])));
            }
            }) as MoreFn }); wolf::add(art, 11.8, Some(king_man::LION.clone()), _ha329, &[buddy::shape(at.clone(), true, &[307.0, 292.0, 307.0, 292.0, 297.0, 312.0, 296.0, 345.0, 305.0, 385.0, 305.0, 385.0, 370.0, 400.0, 370.0, 400.0, 372.0, 330.0, 372.0, 330.0])]) };
            let mut num4: f64 = (494.0 - (m * 230.0));
            let mut hair0: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, num4, (494.0 - (m * 200.0)), 540.0, 11.0, 0.5, 0.0);
            let mut hair1: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut hair0 = hair0.clone(); Rc::new(move |x: f64, y: f64| {hair0.clone()((494.0 - (m * ((494.0 - x)))), y)}) };
            if (art.head_sin > -(0.2)) {
                { let _ha330 = buddy::side_depth(art, num4); let _ha331 = Some({ let mut hair1 = hair1.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
                let mut pen: Pen = buddy::ink_fn(_art, buddy::COAL.clone(), 5.0);
                dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(hair1.clone(), false, &[228.0, 505.0, 268.0, 514.0, 304.0, 531.0])));
                dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(hair1.clone(), false, &[227.0, 539.0, 262.0, 540.0, 295.0, 548.0])));
                dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(hair1.clone(), false, &[239.0, 571.0, 268.0, 568.0, 297.0, 570.0])));
                }) as MoreFn }); wolf::add(art, _ha330, None, _ha331, &[]) };
            }
            { let _o = num3; num3 += 1; _o };
        }
    }
}

pub fn seam_fn(art: &mut Art, dc: &mut DrawingContext, mut pen: Pen, mut u0: f64, mut v0: f64, mut u1: f64, mut v1: f64) {
    {
        let mut i: i32 = 0;
        while (i < 5) {
            let mut num: f64 = (((i) as f64) / 5.0);
            let mut num2: f64 = (((((i + 1))) as f64) / 5.0);
            let mut num3: f64 = (u0 + ((((u1 - u0)) * ((num + num2))) / 2.0));
            let mut num4: f64 = (v0 + ((((v1 - v0)) * ((num + num2))) / 2.0));
            if (wolf::near(art, (0.0 - ((((0.0) as f64).max((((1.0 - (num3 * num3)) - (num4 * num4))) as f64)) as f64).sqrt()), num3) > 0.05) {
                dc.draw_line(&(pen.clone()), king_man::dome_fn(art, (u0 + (((u1 - u0)) * num)), (v0 + (((v1 - v0)) * num))), king_man::dome_fn(art, (u0 + (((u1 - u0)) * num2)), (v0 + (((v1 - v0)) * num2))));
            }
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(king_man::LION.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[494.0, 319.0, 565.0, 326.0, 625.0, 350.0, 672.0, 395.0, 702.0, 455.0, 713.0, 530.0, 706.0, 590.0, 682.0, 635.0, 635.0, 675.0, 565.0, 697.0, 494.0, 702.0, 423.0, 697.0, 353.0, 675.0, 306.0, 635.0, 282.0, 590.0, 275.0, 530.0, 286.0, 455.0, 316.0, 395.0, 363.0, 350.0, 423.0, 326.0])));
    dc.draw_geometry(Some(&(king_man::GREEN.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[494.0, 430.0, 560.0, 438.0, 618.0, 465.0, 653.0, 508.0, 664.0, 557.0, 655.0, 605.0, 625.0, 643.0, 575.0, 662.0, 494.0, 669.0, 413.0, 662.0, 363.0, 643.0, 333.0, 605.0, 324.0, 557.0, 335.0, 508.0, 370.0, 465.0, 428.0, 438.0])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (494.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, (494.0 + (m * 70.0))) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::shape(func2.clone(), true, &[50.0, 371.0, 50.0, 371.0, 60.0, 361.0, 82.0, 354.0, 90.0, 368.0, 84.0, 384.0, 68.0, 388.0, 54.0, 382.0])));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval(func2.clone(), 63.0, 368.0, 5.0, 5.0, 0.0)));
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0)), func2.clone()(43.0, 343.0), func2.clone()(37.0, 356.0));
            if !(buddy::lid(art, dc, (494.0 + (m * 72.0)), 552.0, 34.0, buddy::COAL.clone(), 9.0)) {
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(func2.clone(), 72.0, 551.0, 41.0, 41.0, 0.0)));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha332 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha333 = (((494.0 + (m * 72.0)) - 21.0) + (art.look_x * 6.0)); let _ha334 = (535.0 + (art.look_y * 6.0)); buddy::oval(_ha332, _ha333, _ha334, 13.0, 13.0, 0.0) }));
            }
        }
        dc.draw_geometry(Some(&(king_man::RED.clone())), None, &(buddy::oval(func2.clone(), 117.0, 586.0, 14.0, 9.0, 0.0)));
    }
    if buddy::shows(art, 494.0) {
        dc.draw_geometry(Some(&(king_man::MUZZLE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[494.0, 367.0, 522.0, 372.0, 543.0, 390.0, 551.0, 415.0, 541.0, 438.0, 520.0, 448.0, 494.0, 451.0, 468.0, 448.0, 447.0, 438.0, 437.0, 415.0, 445.0, 390.0, 466.0, 372.0])));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[485.0, 375.0, 494.0, 372.0, 503.0, 375.0, 500.0, 382.0, 494.0, 384.0, 488.0, 382.0])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0))), &(wolf::poly(false, &[buddy::f(art, 494.0, 380.0), buddy::f(art, 494.0, 407.0), buddy::f(art, 485.0, 415.0)])));
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0)), buddy::f(art, 494.0, 407.0), buddy::f(art, 503.0, 414.0));
        buddy::open_mouth(art, dc, 494.0, 592.0, 15.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 8.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[471.0, 591.0, 483.0, 598.0, 494.0, 591.0, 494.0, 591.0, 506.0, 598.0, 517.0, 590.0])));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 491.0, 574.0, 2.0, 2.0, 0.0)));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 498.0, 574.0, 2.0, 2.0, 0.0)));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 494.0) {
        { let _ha335 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha336 = buddy::ink_fn(art, king_man::RED.clone(), 12.0); buddy::write(art, dc, _ha335, "KING".to_string(), 497.0, 465.0, 72.0, _ha336) };
        { let _ha337 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha338 = buddy::ink_fn(art, king_man::RED.clone(), 12.0); buddy::write(art, dc, _ha337, "MAN".to_string(), 500.0, 565.0, 72.0, _ha338) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut pen: Pen = buddy::ink_fn(art, king_man::BARK.clone(), 16.0);
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::t(&mut _sc, (494.0 + (m * x)), y) }}) };
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[98.0, 705.0, 80.0, 740.0, 78.0, 790.0, 95.0, 822.0, 126.0, 837.0])));
    }
    if (art.sin > 0.0) {
        let mut pen2: Pen = buddy::ink_fn(art, king_man::RED.clone(), 6.0);
        dc.draw_line(&(pen2.clone()), buddy::t(art, 473.0, 782.0), buddy::t(art, 473.0, 813.0));
        dc.draw_geometry(None, Some(&(pen2.clone())), &(wolf::poly(false, &[buddy::t(art, 474.0, 791.0), buddy::t(art, 494.0, 773.0), buddy::t(art, 516.0, 787.0)])));
        dc.draw_geometry(None, Some(&(pen2.clone())), &(wolf::poly(false, &[buddy::t(art, 494.0, 785.0), buddy::t(art, 515.0, 797.0), buddy::t(art, 515.0, 810.0), buddy::t(art, 495.0, 822.0)])));
        dc.draw_line(&(pen2.clone()), buddy::t(art, 477.0, 790.0), buddy::t(art, 501.0, 802.0));
        dc.draw_line(&(pen2.clone()), buddy::t(art, 481.0, 805.0), buddy::t(art, 493.0, 812.0));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(king_man::GREEN.clone())), None, &({ let _ha339 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha339, 640.0, 920.0) }));
}

