#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static HOOD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FAE628".to_string()));
pub static MANE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EFB47C".to_string()));
pub static GREY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#9E9E9E".to_string()));
pub static GREY_DEEP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#7E7E80".to_string()));
pub static ROSEBUD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F9CBE0".to_string()));
pub static CROWN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFD324".to_string()));
pub static COAT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#333132".to_string()));
pub static VEST: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C6C7CC".to_string()));
pub static THREAD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C8833C".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "LOOK KHUNNOO!".to_string();
    buddy::measure(art, 0.138, 0.87, 520.0, 505.0, 945.0, 885.0);
    buddy::stand_square(art);
    art.head_room = 8.0;
    art.round = 27.5;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 337.0, 70.0, 345.0, 130.0, 372.0, 172.0, 420.0, 194.0, 480.0, 197.0, 530.0, 184.0, 585.0, 150.0, 632.0, 95.0, 662.0, 0.0, 674.0])));
    art.bump = 3.0;
    art.bump_y = 610.0;
    art.bump_r = 9.0;
    buddy::rings(art, &[885.0, 126.0, 840.0, 132.0, 780.0, 138.0, 720.0, 126.0, 685.0, 112.0]);
    buddy::legs(art, 57.0, 52.0, 45.0);
    buddy::arms(art, 402.0, 700.0, 328.0, 762.0, 42.0, 17.0);
    art.bd_skin = khunnoo::HOOD.clone();
    { let _av = khunnoo::COAT.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av };
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if (moving && (act != Act::Play)) {
        p[(18) as usize] -= ((((if run { 16 } else { 11 }))) as f64);
        p[(4) as usize] -= ((((if run { 5 } else { 3 }))) as f64);
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((p.clone()[((7 + (i * 2))) as usize].clone() * 1.7)) as f64);
                p[((10 + (i * 3))) as usize] = (-(3.0) + (3.0 * (((art.bd_stride + (((i) as f64) * std::f64::consts::PI))) as f64).sin()));
                p[((11 + (i * 3))) as usize] = -(25.0);
                p[((12 + (i * 3))) as usize] = 32.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn add_behind(art: &mut Art) {
    let mut turn: f64 = (1.3 * buddy::aside(art));
    let mut reach: f64 = (1.0 + (0.45 * buddy::aside(art)));
    let mut wag: f64 = (art.pose.clone()[(16) as usize].clone() * 0.13);
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut turn = turn.clone(); let mut reach = reach.clone(); let mut wag = wag.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.bd_b.clone()[(0) as usize].clone() - 13.0) - ((u * reach) * ((turn) as f64).cos())), ((-(3.0)) as f64).min(((_snap.bd_b.clone()[(1) as usize].clone() - v)) as f64), (((u * reach) * ((turn) as f64).sin()) + ((wag * u) * 0.08)), 0.3) }}) };
    let mut num: f64 = (wolf::near(art, (-(24.0) * ((turn) as f64).cos()), (24.0 * ((turn) as f64).sin())) - 2.0);
    wolf::add(art, num, Some(khunnoo::HOOD.clone()), None, &[wolf::cone(func.clone()(-(3.0), 4.0), 1.9, func.clone()(12.0, 6.0), 1.9)]);
    wolf::add(art, (num + 0.1), Some(khunnoo::MANE.clone()), None, &[wolf::cone(func.clone()(13.0, 7.0), 4.2, func.clone()(24.0, 13.0), 0.8)]);
    { let _ha303 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = buddy::star(buddy::flat_fn(), x, y, (r * 1.2), 0.34, 4);
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 2) == 0)) { khunnoo::CROWN.clone() } else { khunnoo::ROSEBUD.clone() }))), None, &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 9, 5.0, _ha303) };
}

pub fn add_extras(art: &mut Art) {
    let mut wide: f64 = ((0.42) as f64).max((((art.head_sin) as f64).abs()) as f64);
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut wide = wide.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
    let mut point4: Point = { let mut _sc = _snap.clone_proj(); buddy::fix(&mut _sc, 520.0, y, -(3.0)) };
    return cat::p((point4.x + ((((x - 520.0)) * 0.138) * wide)), (((point4.y - (((((x - 520.0)) * 0.138) * _snap.head_sin) * ((((_snap.pose.clone()[(19) as usize].clone() * std::f64::consts::PI) / 180.0)) as f64).sin()))) as f64).min((0.5) as f64));
    }) };
    let mut list: Vec<f64> = Vec::new();
    let mut array: Vec<f64> = buddy::both(&[0.0, 306.0, 40.0, 282.0, 62.0, 278.0, 82.0, 295.0, 98.0, 324.0, 122.0, 326.0, 150.0, 314.0, 165.0, 322.0, 172.0, 350.0, 200.0, 385.0, 205.0, 420.0, 230.0, 468.0, 262.0, 497.0, 240.0, 525.0, 218.0, 548.0, 222.0, 575.0, 236.0, 598.0, 226.0, 608.0, 195.0, 612.0, 174.0, 622.0, 160.0, 645.0, 120.0, 655.0, 60.0, 660.0, 0.0, 660.0]);
    for num2 in array.clone().iter().cloned() {
        list.push((if ((((list.clone().len() as i32) % 2) == 0)) { ((520.0 + num2)) } else { num2 }));
    }
    wolf::add(art, 11.5, Some(khunnoo::MANE.clone()), None, &[buddy::shape(at.clone(), true, &(list.clone()))]);
    let mut point: Point = buddy::fix(art, 480.0, 286.0, 5.0);
    let mut point2: Point = buddy::fix(art, 522.0, 286.0, 6.0);
    let mut point3: Point = buddy::fix(art, 565.0, 286.0, 5.0);
    { let _ha304 = (if ((art.head_sin > 0.0)) { 12.2 } else { 11.8 }); let _ha305 = vec![wolf::poly(true, &[buddy::fix(art, 481.0, 346.0, 5.0), point, buddy::fix(art, 501.0, 326.0, 6.0), point2, buddy::fix(art, 544.0, 326.0, 6.0), point3, buddy::fix(art, 564.0, 346.0, 5.0)]), Geometry::ellipse(point, 1.7, 1.7), Geometry::ellipse(point2, 1.7, 1.7), Geometry::ellipse(point3, 1.7, 1.7)]; wolf::add(art, _ha304, Some(khunnoo::CROWN.clone()), None, &_ha305) };
    {
        let mut num3: i32 = 0;
        while (num3 < 2) {
            let mut m: f64 = ((((if ((num3 == 0)) { 1 } else { (-(1)) }))) as f64);
            let mut num4: f64 = (520.0 - (m * 175.0));
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha306 = (0.35 * art.ear.clone()[(num3) as usize].clone()); buddy::side(art, num4, (520.0 - (m * 115.0)), 430.0, 6.0, 0.6, _ha306) };
            let mut at2: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((520.0 - (m * ((520.0 - x)))), y)}) };
            let mut flag: bool = ((((art.mid_x - num4)) * art.head_cos) < 0.0);
            { let _ha307 = (if ((art.head_sin < -(0.2))) { 11.4 } else { ((if (((art.head_sin > 0.6) || !(flag))) { 12.6 } else { 11.8 })) }); let _ha308 = Some({ let mut m = m.clone(); let mut side = side.clone(); let mut at2 = at2.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            if !(((_art.head_sin < 0.0))) {
                dc.draw_geometry(Some(&(khunnoo::ROSEBUD.clone())), None, &(buddy::shape(at2.clone(), true, &[283.0, 418.0, 292.0, 382.0, 315.0, 360.0, 342.0, 354.0, 375.0, 364.0, 400.0, 386.0, 413.0, 409.0, 413.0, 409.0, 396.0, 405.0, 396.0, 405.0, 398.0, 422.0, 398.0, 422.0, 389.0, 416.0, 389.0, 416.0, 391.0, 434.0, 391.0, 434.0, 350.0, 477.0, 338.0, 482.0, 310.0, 470.0, 290.0, 446.0])));
                if ((m < 0.0) && (_art.head_sin > 0.3)) {
                    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((x + 5.0), y)}) };
                    let mut pen: Pen = buddy::ink_fn(_art, khunnoo::GREY_DEEP.clone(), 6.0);
                    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(func.clone(), false, &[679.0, 377.0, 685.0, 393.0, 700.0, 402.0])));
                    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(func.clone(), false, &[655.0, 397.0, 670.0, 404.0, 675.0, 422.0])));
                    dc.draw_line(&(pen.clone()), func.clone()(684.0, 389.0), func.clone()(666.0, 401.0));
                    dc.draw_line(&(pen.clone()), func.clone()(692.0, 398.0), func.clone()(674.0, 411.0));
                    dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[func.clone()(702.0, 437.0), func.clone()(714.0, 417.0), func.clone()(686.0, 416.0), func.clone()(702.0, 432.0)])));
                    dc.draw_line(&(buddy::ink_fn(_art, khunnoo::GREY_DEEP.clone(), 4.0)), func.clone()(720.0, 415.0), func.clone()(730.0, 421.0));
                    dc.draw_line(&(buddy::ink_fn(_art, khunnoo::GREY_DEEP.clone(), 4.0)), func.clone()(728.0, 412.0), func.clone()(721.0, 424.0));
                }
            }
            }) as MoreFn }); wolf::add(art, _ha307, Some(khunnoo::GREY.clone()), _ha308, &[buddy::shape(at2.clone(), true, &[269.0, 418.0, 280.0, 375.0, 305.0, 348.0, 341.0, 339.0, 380.0, 348.0, 405.0, 366.0, 419.0, 392.0, 419.0, 392.0, 412.0, 430.0, 412.0, 430.0, 385.0, 470.0, 346.0, 498.0, 346.0, 498.0, 310.0, 484.0, 282.0, 454.0])]) };
            { let _o = num3; num3 += 1; _o };
        }
    }
    {
        let mut num5: i32 = 0;
        while (num5 < 16) {
            let mut num6: f64 = ((((num5) as f64) * std::f64::consts::PI) / 8.0);
            let mut num7: f64 = (15.0 * ((num6) as f64).cos());
            let mut num8: f64 = (18.0 * ((num6) as f64).sin());
            if (wolf::near(art, num7, num8) > -(5.0)) {
                { let _ha310 = vec![Geometry::ellipse({ let _ha309 = (buddy::up(art, 676.0) + ((if (((num5 % 2) == 0)) { 0.6 } else { (-(0.6)) }))); buddy::at(art, _ha309, num7, num8, 0.3) }, 4.8, 4.0)]; wolf::add(art, 10.0, Some(wolf::SNOW.clone()), None, &_ha310) };
                wolf::blend(art);
            }
            { let _o = num5; num5 += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(khunnoo::GREY.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[342.0, 530.0, 346.0, 470.0, 375.0, 410.0, 420.0, 385.0, 460.0, 380.0, 520.0, 390.0, 580.0, 380.0, 625.0, 385.0, 665.0, 410.0, 696.0, 470.0, 703.0, 530.0, 692.0, 590.0, 650.0, 632.0, 595.0, 653.0, 522.0, 660.0, 450.0, 653.0, 393.0, 630.0, 352.0, 588.0])));
    if buddy::shows(art, 516.0) {
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[418.0, 402.0, 432.0, 378.0, 468.0, 366.0, 516.0, 362.0, 566.0, 366.0, 600.0, 378.0, 614.0, 402.0, 604.0, 424.0, 572.0, 438.0, 540.0, 438.0, 517.0, 428.0, 517.0, 428.0, 494.0, 438.0, 460.0, 440.0, 428.0, 426.0])));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 514.0, 375.0, 18.0, 11.0, 0.0)));
    }
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (517.0 + (m * x)), y) }}) };
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, (517.0 + (m * 55.0))) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 52.0, 357.0, 10.0, 10.0, 0.0)));
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0))), &(buddy::shape(at.clone(), false, &[63.0, 391.0, 95.0, 404.0, 117.0, 432.0])));
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0))), &(buddy::shape(at.clone(), false, &[63.0, 401.0, 84.0, 416.0, 100.0, 439.0])));
        }
        let mut num: f64 = (519.0 + (m * 75.0));
        if buddy::shows(art, num) {
            if !(buddy::lid(art, dc, num, 570.0, 27.0, buddy::COAL.clone(), 9.0)) {
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, num, 566.0, 29.0, 31.0, 0.0)));
                dc.draw_geometry(Some(&(khunnoo::ROSEBUD.clone())), None, &({ let _ha311 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha312 = ((num + 8.0) + (art.look_x * 5.0)); let _ha313 = (558.0 + (art.look_y * 5.0)); buddy::star(_ha311, _ha312, _ha313, 11.0, 0.5, 5) }));
            }
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 88.0, 609.0, 2.0, 2.0, 0.0)));
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 103.0, 606.0, 2.0, 2.0, 0.0)));
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 95.0, 619.0, 2.0, 2.0, 0.0)));
        }
    }
    if buddy::shows(art, 516.0) {
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[516.0, 565.0, 540.0, 576.0, 559.0, 604.0, 571.0, 635.0, 573.0, 655.0, 573.0, 655.0, 520.0, 660.0, 462.0, 653.0, 462.0, 653.0, 463.0, 635.0, 474.0, 604.0, 493.0, 576.0])));
        buddy::open_mouth(art, dc, 516.0, 606.0, 18.0);
        let mut pen: Pen = buddy::ink_fn(art, buddy::COAL.clone(), 7.0);
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[495.0, 597.0, 487.0, 604.0, 488.0, 616.0, 498.0, 623.0, 510.0, 621.0, 516.0, 611.0, 516.0, 611.0, 522.0, 621.0, 534.0, 623.0, 544.0, 616.0, 545.0, 604.0, 538.0, 597.0])));
        dc.draw_line(&(pen.clone()), buddy::f(art, 516.0, 588.0), buddy::f(art, 516.0, 611.0));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 516.0, 588.0, 9.0, 5.0, 0.0)));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 520.0) {
        { let _ha314 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha315 = buddy::ink_fn(art, khunnoo::THREAD.clone(), 9.0); buddy::write(art, dc, _ha314, "LOOK".to_string(), 524.0, 440.0, 54.0, _ha315) };
        { let _ha316 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha317 = buddy::ink_fn(art, khunnoo::THREAD.clone(), 9.0); buddy::write(art, dc, _ha316, "KHUN".to_string(), 524.0, 510.0, 54.0, _ha317) };
        { let _ha318 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha319 = buddy::ink_fn(art, khunnoo::THREAD.clone(), 9.0); buddy::write(art, dc, _ha318, "NOO".to_string(), 524.0, 580.0, 54.0, _ha319) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(khunnoo::VEST.clone())), None, &(wolf::poly(true, &[buddy::t(art, 474.0, 680.0), buddy::t(art, 474.0, 733.0), buddy::t(art, 430.0, 760.0), buddy::t(art, 386.0, 784.0), buddy::t(art, 453.0, 843.0), buddy::t(art, 518.0, 789.0), buddy::t(art, 578.0, 843.0), buddy::t(art, 648.0, 785.0), buddy::t(art, 604.0, 760.0), buddy::t(art, 558.0, 733.0), buddy::t(art, 558.0, 680.0)])));
    if (art.sin > 0.0) {
        dc.draw_line(&(buddy::ink_fn(art, khunnoo::GREY.clone(), 4.0)), buddy::t(art, 519.0, 700.0), buddy::t(art, 519.0, 785.0));
        dc.draw_geometry(Some(&(khunnoo::VEST.clone())), Some(&(buddy::ink_fn(art, khunnoo::GREY.clone(), 3.0))), &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 519.0, 735.0, 8.0, 8.0, 0.0)));
        dc.draw_geometry(Some(&(khunnoo::VEST.clone())), Some(&(buddy::ink_fn(art, khunnoo::GREY.clone(), 3.0))), &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 519.0, 780.0, 8.0, 8.0, 0.0)));
        let mut array: Vec<Vec<f64>> = vec![vec![436.0, 722.0], vec![416.0, 743.0], vec![602.0, 722.0], vec![622.0, 743.0]];
        for array2 in array.clone().iter().cloned() {
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 4.0))), &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, (array2.clone()[(0) as usize].clone() - 8.0), array2.clone()[(1) as usize].clone(), 7.0, 4.0, 0.0)));
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 4.0))), &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, (array2.clone()[(0) as usize].clone() + 8.0), array2.clone()[(1) as usize].clone(), 7.0, 4.0, 0.0)));
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 4.0))), &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, array2.clone()[(0) as usize].clone(), array2.clone()[(1) as usize].clone(), 4.0, 9.0, 0.0)));
        }
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    if (art.sin < 0.0) {
        dc.draw_line(&(buddy::ink_fn(art, khunnoo::GREY_DEEP.clone(), 4.0)), buddy::tb(art, 520.0, 790.0), buddy::tb(art, 520.0, 890.0));
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    dc.draw_geometry(Some(&(khunnoo::ROSEBUD.clone())), None, &({ let _ha320 = art.hand_r; let _ha321 = (art.hand_r * 0.99); wolf::cone((hand + (way * 0.4)), _ha320, (hand - (way * 2.6)), _ha321) }));
    dc.draw_geometry(Some(&(khunnoo::GREY.clone())), None, &({ let _ha322 = art.hand_r; let _ha323 = art.hand_r; wolf::cone((hand + (way * 0.4)), _ha322, (hand - (way * 0.4)), _ha323) }));
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    dc.draw_geometry(Some(&(khunnoo::GREY.clone())), None, &(buddy::shoe(art, at.clone(), sole, 2.6)));
}

