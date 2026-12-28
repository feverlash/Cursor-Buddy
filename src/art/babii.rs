#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static ROMPER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#BADBAB".to_string()));
pub static STRAP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#92C77F".to_string()));
pub static ZIP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A2B796".to_string()));
pub static BABY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FCD9DB".to_string()));
pub static BLUSH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F49A9F".to_string()));
pub static BLUE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#76CBDF".to_string()));
pub static LILAC: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D5A3CF".to_string()));
pub static ORANGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FCB974".to_string()));
pub static LEMON: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F9F08A".to_string()));
pub static SMILE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBDE4E".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "BABII!".to_string();
    buddy::measure(art, 0.137, 0.87, 499.0, 490.0, 968.0, 895.0);
    buddy::stand_square(art);
    art.head_room = 6.0;
    art.round = 31.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 287.0, 60.0, 294.0, 120.0, 318.0, 170.0, 361.0, 205.0, 415.0, 222.0, 470.0, 226.0, 515.0, 218.0, 565.0, 196.0, 612.0, 156.0, 652.0, 95.0, 676.0, 0.0, 686.0])));
    art.bump = 2.0;
    art.bump_y = 565.0;
    art.bump_r = 10.0;
    buddy::rings(art, &[895.0, 118.0, 870.0, 136.0, 830.0, 147.0, 780.0, 147.0, 720.0, 135.0, 668.0, 112.0]);
    buddy::legs(art, 63.0, 50.0, 49.0);
    buddy::arms(art, 378.0, 705.0, 326.0, 800.0, 38.0, 18.0);
    art.hand_x = 4.0;
    { let _av = babii::ROMPER.clone(); art.arm_brush = _av.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    art.leg_brush = babii::BABY.clone();
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(0) as usize] = -(19.0);
        p[(1) as usize] = (-(25.0) - (2.0 * ((((art.bd_stride) as f64).sin()) as f64).abs()));
        p[(4) as usize] = 15.0;
        p[(5) as usize] = (-(43.0) + (1.5 * (((art.bd_stride * 2.0)) as f64).sin()));
        p[(18) as usize] = -(7.0);
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num: f64 = (art.bd_stride + (((i) as f64) * std::f64::consts::PI));
                p[((6 + (i * 2))) as usize] = (-(25.0) + (8.0 * ((num) as f64).cos()));
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((-(5.0) * ((num) as f64).sin())) as f64);
                p[((10 + (i * 3))) as usize] = (6.0 - (9.0 * ((num) as f64).cos()));
                p[((11 + (i * 3))) as usize] = (-(4.0) - ((0.0) as f64).max(((6.0 * ((num) as f64).sin())) as f64));
                p[((12 + (i * 3))) as usize] = 20.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn bolt(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut x: f64, mut y: f64, mut k: f64) -> Geometry {
    return wolf::poly(true, &[at.clone()((x - (3.0 * k)), (y - (22.0 * k))), at.clone()((x + (17.0 * k)), (y - (16.0 * k))), at.clone()((x + (6.0 * k)), (y - (5.0 * k))), at.clone()((x + (17.0 * k)), y), at.clone()((x - (14.0 * k)), (y + (23.0 * k))), at.clone()((x - (5.0 * k)), (y + (4.0 * k))), at.clone()((x - (17.0 * k)), (y - (4.0 * k)))]);
}

pub fn add_behind(art: &mut Art) {
    { let _ha35 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = ((if (((i % 3) == 0)) { buddy::heart(buddy::flat_fn(), x, y, r, 0.2) } else { ((if (((i % 3) == 1)) { buddy::star(buddy::flat_fn(), x, y, (r * 1.1), 0.5, 5) } else { babii::bolt(buddy::flat_fn(), x, y, (r * 0.05)) })) }));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 3) != 0)) { ((if (((i % 3) == 1)) { babii::ORANGE.clone() } else { babii::SMILE.clone() })) } else { ((if (((i % 2) == 0)) { babii::LILAC.clone() } else { babii::BLUE.clone() })) }))), None, &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 9, 4.6, _ha35) };
}

pub fn add_extras(art: &mut Art) {
    if ((art.pose.clone()[(0) as usize].clone() < -(9.0)) && (art.bd_go < 0.3)) {
        return;
    }
    let mut swing: f64 = ((art.bd_go * 2.5) * ((art.bd_stride) as f64).sin());
    let mut slung: bool = (art.bd_go > 0.5);
    let mut ahead: f64 = ((if slung { (-(8.0)) } else { 15.5 }));
    let mut hip: f64 = ((if (!(slung)) { 14.5 } else { ((if ((art.cos < 0.0)) { (-(12.0)) } else { 12.0 })) }));
    let mut num: f64 = ((if slung { 9.0 } else { wolf::near(art, 13.0, 12.0) }));
    let mut num2: f64 = ((if ((num > -(2.0))) { 9.0 } else { (-(9.0)) }));
    let mut at: Rc<dyn Fn(f64, f64, f64) -> Point> = { let mut swing = swing.clone(); let mut slung = slung.clone(); let mut ahead = ahead.clone(); let mut hip = hip.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64, deep: f64| {
    let mut point: Point = { let mut _sc = _snap.clone_proj(); buddy::at(&mut _sc, (v + ((if slung { 2.0 } else { 5.0 }))), (ahead + deep), ((hip - u) + swing), 0.3) };
    return cat::p(point.x, ((point.y) as f64).min((0.0) as f64));
    }) };
    let mut list: Vec<Point> = Vec::new();
    let mut list2: Vec<Point> = Vec::new();
    {
        let mut num3: i32 = 0;
        while (num3 < 16) {
            let mut num4: f64 = ((((num3) as f64) * std::f64::consts::PI) / 8.0);
            let mut num5: f64 = ((num4) as f64).cos();
            let mut num6: f64 = ((num4) as f64).sin();
            list.push(at.clone()((5.6 * num5), 0.6, (3.6 * num6)));
            list.push(at.clone()((5.9 * num5), 6.0, (3.8 * num6)));
            list.push(at.clone()((6.0 * num5), 15.5, (3.8 * num6)));
            list2.push(at.clone()((4.0 * num5), 15.0, (3.0 * num6)));
            list2.push(at.clone()((3.6 * num5), 20.0, (2.6 * num6)));
            list2.push(at.clone()((1.4 * num5), 25.0, (1.2 * num6)));
            { let _o = num3; num3 += 1; _o };
        }
    }
    let mut bottle: Geometry = buddy::hull(list.clone());
    wolf::add(art, (num2 - 0.2), Some(babii::STRAP.clone()), None, &[buddy::rope(vec![at.clone()(5.0, 14.0, 0.0), at.clone()(9.5, 12.5, 0.0), at.clone()(9.5, 3.5, 0.0), at.clone()(5.0, 3.0, 0.0)], 1.7)]);
    { let _ha36 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    if (_art.sin > 0.1) {
        let mut center: Point = at.clone()(0.0, 18.0, 2.6);
        dc.draw_ellipse(Some(&(babii::SMILE.clone())), None, center, (2.1 * ((0.4) as f64).max((_art.sin) as f64)), 2.1);
        dc.draw_geometry(None, Some(&(cat::line(buddy::COAL.clone(), 0.7))), &(wolf::bent(false, &[cat::p((center.x - 1.2), (center.y + 0.2)), cat::p(center.x, (center.y + 1.3)), cat::p((center.x + 1.2), (center.y + 0.2))])));
        dc.draw_line(&(cat::line(buddy::COAL.clone(), 0.7)), cat::p((center.x - 1.1), (center.y - 0.9)), cat::p((center.x - 0.4), (center.y - 0.6)));
        dc.draw_line(&(cat::line(buddy::COAL.clone(), 0.7)), cat::p((center.x + 1.1), (center.y - 0.9)), cat::p((center.x + 0.4), (center.y - 0.6)));
    }
    }) as MoreFn }); wolf::add(art, (num2 - 0.1), Some(wolf::SNOW.clone()), _ha36, &[buddy::hull(list2.clone())]) };
    { let _ha37 = Some({ let mut at = at.clone(); let mut bottle = bottle.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_clip(&(bottle.clone()));
    dc.draw_line(&(cat::line(babii::STRAP.clone(), 2.6)), at.clone()(-(8.0), 14.6, 3.0), at.clone()(8.0, 14.6, 3.0));
    if (_art.sin > 0.15) {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut at = at.clone(); Rc::new(move |u: f64, v: f64| {at.clone()(u, v, 3.6)}) };
        let mut pen: Pen = cat::line(babii::STRAP.clone(), 1.4);
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::oval(func.clone(), 0.0, 10.0, 2.8, 2.6, 0.0)));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::oval(func.clone(), 0.0, 4.6, 2.8, 2.7, 0.0)));
        dc.draw_line(&(cat::line(wolf::SNOW.clone(), 1.0)), func.clone()(0.0, 13.5), func.clone()(0.0, 10.5));
        dc.draw_line(&(cat::line(wolf::SNOW.clone(), 1.0)), func.clone()(0.0, 1.0), func.clone()(0.0, 4.0));
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, num2, Some(wolf::SNOW.clone()), _ha37, &[bottle.clone()]) };
}

pub fn prints(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    dc.draw_geometry(Some(&(babii::BLUE.clone())), None, &(buddy::heart(at.clone(), 418.0, 354.0, 19.0, -(0.2))));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::star(at.clone(), 562.0, 335.0, 17.0, 0.5, 5)));
    dc.draw_geometry(Some(&(babii::ORANGE.clone())), None, &(buddy::star(at.clone(), 654.0, 421.0, 26.0, 0.5, 5)));
    dc.draw_geometry(Some(&(babii::LEMON.clone())), None, &(babii::bolt(at.clone(), 317.0, 450.0, 1.0)));
    dc.draw_geometry(Some(&(babii::LEMON.clone())), None, &(babii::bolt(at.clone(), 699.0, 515.0, 1.0)));
    dc.draw_geometry(Some(&(babii::LILAC.clone())), None, &(buddy::heart(at.clone(), 300.0, 573.0, 19.0, 0.0)));
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha38 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; babii::prints(art, dc, _ha38) };
    dc.draw_geometry(Some(&(babii::BABY.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[499.0, 360.0, 570.0, 370.0, 630.0, 400.0, 666.0, 455.0, 680.0, 520.0, 672.0, 585.0, 645.0, 628.0, 590.0, 658.0, 499.0, 668.0, 408.0, 658.0, 353.0, 628.0, 326.0, 585.0, 321.0, 520.0, 332.0, 455.0, 368.0, 400.0, 428.0, 370.0])));
    if buddy::shows(art, 499.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 11.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[485.0, 362.0, 480.0, 385.0, 487.0, 410.0, 504.0, 430.0, 524.0, 435.0, 539.0, 424.0, 540.0, 405.0, 529.0, 396.0, 516.0, 403.0, 511.0, 420.0, 520.0, 440.0, 540.0, 449.0, 557.0, 442.0, 566.0, 431.0])));
        dc.draw_geometry(Some(&(babii::LEMON.clone())), None, &(babii::bolt({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 491.0, 396.0, 1.2)));
        dc.draw_geometry(Some(&(babii::BLUSH.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 496.0, 551.0, 13.0, 0.0)));
        buddy::open_mouth(art, dc, 496.0, 582.0, 15.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 8.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[479.0, 577.0, 483.0, 589.0, 496.0, 594.0, 509.0, 589.0, 513.0, 577.0])));
    }
    let mut array: Vec<Vec<f64>> = vec![vec![424.0, 367.0, 574.0], vec![579.0, 625.0, 582.0]];
    for array2 in array.clone().iter().cloned() {
        dc.draw_geometry(Some(&(babii::BLUSH.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, array2.clone()[(1) as usize].clone(), array2.clone()[(2) as usize].clone(), 33.0, 35.0, 0.0)));
        if buddy::shows(art, array2.clone()[(0) as usize].clone()) {
            if !(buddy::lid(art, dc, array2.clone()[(0) as usize].clone(), 542.0, 22.0, buddy::COAL.clone(), 9.0)) {
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (array2.clone()[(0) as usize].clone() - 5.0), 540.0, 24.0, 25.0, 0.0)));
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, array2.clone()[(0) as usize].clone(), 540.0, 20.0, 24.0, 0.0)));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha39 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha40 = ((array2.clone()[(0) as usize].clone() + 4.0) + (art.look_x * 3.0)); let _ha41 = (536.0 + (art.look_y * 3.0)); buddy::oval(_ha39, _ha40, _ha41, 7.0, 7.0, 0.0) }));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha42 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha43 = ((array2.clone()[(0) as usize].clone() - 7.0) + (art.look_x * 3.0)); let _ha44 = (547.0 + (art.look_y * 3.0)); buddy::oval(_ha42, _ha43, _ha44, 4.0, 4.0, 0.0) }));
            }
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0)), buddy::f(art, (array2.clone()[(0) as usize].clone() - 14.0), 518.0), buddy::f(art, (array2.clone()[(0) as usize].clone() - 18.0), 506.0));
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0)), buddy::f(art, (array2.clone()[(0) as usize].clone() - 3.0), 515.0), buddy::f(art, (array2.clone()[(0) as usize].clone() - 3.0), 503.0));
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0)), buddy::f(art, (array2.clone()[(0) as usize].clone() + 9.0), 518.0), buddy::f(art, (array2.clone()[(0) as usize].clone() + 13.0), 506.0));
        }
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha45 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; babii::prints(art, dc, _ha45) };
    dc.draw_geometry(Some(&(babii::LILAC.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 430.0, 480.0, 20.0, -(0.2))));
    dc.draw_geometry(Some(&(babii::ORANGE.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 545.0, 445.0, 24.0, 0.5, 5)));
    dc.draw_geometry(Some(&(babii::BLUE.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 590.0, 580.0, 19.0, 0.3)));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 480.0, 590.0, 18.0, 0.5, 5)));
    dc.draw_geometry(Some(&(babii::LEMON.clone())), None, &(babii::bolt({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 405.0, 600.0, 1.0)));
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(babii::BLUE.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 395.0, 697.0, 18.0, 0.1)));
    dc.draw_geometry(Some(&(babii::LILAC.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 575.0, 789.0, 18.0, 0.0)));
    dc.draw_geometry(Some(&(babii::LILAC.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 456.0, 834.0, 22.0, -(0.1))));
    dc.draw_geometry(Some(&(babii::ORANGE.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 452.0, 752.0, 22.0, 0.5, 5)));
    dc.draw_geometry(Some(&(babii::ORANGE.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 606.0, 850.0, 24.0, 0.5, 5)));
    dc.draw_geometry(Some(&(babii::LEMON.clone())), None, &(babii::bolt({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 581.0, 702.0, 0.9)));
    if (art.sin > 0.0) {
        dc.draw_line(&(buddy::ink_fn(art, babii::ZIP.clone(), 11.0)), buddy::t(art, 498.0, 670.0), buddy::t(art, 498.0, 803.0));
        let mut array: Vec<f64> = vec![690.0, 742.0, 794.0];
        for py in array.clone().iter().cloned() {
            dc.draw_geometry(Some(&(babii::ZIP.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 517.0, py, 8.0, 8.0, 0.0)));
        }
    }
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, babii::STRAP.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[395.0, 762.0, 470.0, 742.0, 560.0, 711.0, 645.0, 660.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, babii::STRAP.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[370.0, 660.0, 366.0, 700.0, 366.0, 762.0])));
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, babii::STRAP.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, false, &[368.0, 655.0, 450.0, 700.0, 540.0, 738.0, 650.0, 768.0])));
    dc.draw_geometry(Some(&(babii::LILAC.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, 440.0, 730.0, 19.0, 0.2)));
    dc.draw_geometry(Some(&(babii::ORANGE.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, 555.0, 750.0, 22.0, 0.5, 5)));
    dc.draw_geometry(Some(&(babii::BLUE.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, 480.0, 830.0, 18.0, -(0.2))));
    dc.draw_geometry(Some(&(babii::LEMON.clone())), None, &(babii::bolt({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, 590.0, 835.0, 0.9)));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, 400.0, 805.0, 16.0, 0.5, 5)));
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    dc.draw_geometry(Some(&(babii::BABY.clone())), None, &({ let _ha46 = (art.hand_r * 0.98); let _ha47 = (art.hand_r * 0.98); wolf::cone((hand + (way * 0.6)), _ha46, (hand + (way * 0.2)), _ha47) }));
}

