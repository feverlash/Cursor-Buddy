#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static NAVY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#034F71".to_string()));
pub static DEEP2: LazyLock<Brush> = LazyLock::new(|| wolf::b("#02405B".to_string()));
pub static STITCH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#1583AC".to_string()));
pub static SUN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBD057".to_string()));
pub static PEACH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FCDFD0".to_string()));
pub static ROSE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C94A5F".to_string()));
pub static SCARF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBF08C".to_string()));
pub static BELT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FDB52A".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "JUMMO!".to_string();
    buddy::measure(art, 0.138, 0.87, 499.0, 505.0, 926.0, 855.0);
    buddy::stand_square(art);
    art.head_room = 6.0;
    art.round = 32.6;
    art.deep = 0.8;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 336.0, 70.0, 343.0, 130.0, 363.0, 180.0, 400.0, 215.0, 450.0, 234.0, 505.0, 236.0, 545.0, 226.0, 585.0, 200.0, 618.0, 160.0, 642.0, 100.0, 659.0, 0.0, 665.0])));
    art.bump = 1.5;
    art.bump_y = 580.0;
    art.bump_r = 12.0;
    buddy::rings(art, &[855.0, 90.0, 835.0, 112.0, 790.0, 130.0, 740.0, 130.0, 690.0, 114.0, 650.0, 98.0]);
    buddy::legs(art, 54.0, 43.0, 43.0);
    buddy::arms(art, 395.0, 705.0, 348.0, 796.0, 34.0, 17.0);
    { let _av = jummo::NAVY.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    { let _av = jummo::DEEP2.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.jummo_spin = (((art.jummo_spin + (dt * (((3.4 * art.bd_go) + ((if ((act == Act::Jump)) { 5.0 } else { 0.0 }))))))) % ((std::f64::consts::PI / 12.0)));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(19) as usize] += (5.0 * ((art.bd_stride) as f64).sin());
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((p.clone()[((7 + (i * 2))) as usize].clone() * 1.4)) as f64);
                p[((10 + (i * 3))) as usize] = 2.0;
                p[((11 + (i * 3))) as usize] = (-(29.0) + (((if ((i == 0)) { 7.0 } else { (-(7.0)) })) * ((art.bd_stride) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 36.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn outlined(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut x: f64, mut y: f64, mut r: f64) -> Geometry {
    return buddy::star(at.clone(), x, y, r, 0.58, 5);
}

pub fn prints(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, xy: &[f64]) {
    let mut pen: Pen = buddy::ink_fn(art, jummo::STITCH.clone(), 3.6);
    {
        let mut i: i32 = 0;
        while (i < (xy.len() as i32)) {
            dc.draw_geometry(None, Some(&(pen.clone())), &(jummo::outlined(at.clone(), xy[(i) as usize].clone(), xy[((i + 1)) as usize].clone(), 11.0)));
            i += 2;
        }
    }
}

pub fn add_behind(art: &mut Art) {
    let mut num: f64 = wolf::near(art, -(20.0), 5.0);
    let mut slant: f64 = (0.85 * ((art.cos) as f64).abs());
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut slant = slant.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
    let mut num2: f64 = (((x - 560.0)) * 0.138);
    let mut point: Point = { let mut _sc = _snap.clone_proj(); buddy::at(&mut _sc, { let mut _sc = _snap.clone_proj(); buddy::up(&mut _sc, y) }, (-(19.0) - (((num2 + 8.0)) * slant)), (8.4 + (num2 * ((1.0 - (0.3 * slant))))), 0.3) };
    return cat::p(point.x, ((point.y) as f64).min((0.0) as f64));
    }) };
    wolf::add(art, (if ((num > 0.0)) { 8.0 } else { (-(3.0)) }), Some(jummo::SUN.clone()), None, &[buddy::shape(at.clone(), true, &[604.0, 706.0, 604.0, 706.0, 634.0, 742.0, 634.0, 792.0, 606.0, 834.0, 560.0, 850.0, 512.0, 838.0, 484.0, 808.0, 484.0, 808.0, 526.0, 814.0, 566.0, 800.0, 592.0, 764.0])]);
    { let _ha294 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = ((if (((i % 3) == 0)) { wolf::group(&[buddy::star(buddy::flat_fn(), x, y, (r * 1.25), 0.66, 9)]) } else { buddy::star(buddy::flat_fn(), x, y, r, 0.55, 5) }));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 3) == 0)) { jummo::SUN.clone() } else { ((if (((i % 3) == 1)) { jummo::STITCH.clone() } else { jummo::BELT.clone() })) }))), None, &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 9, 5.0, _ha294) };
}

pub fn add_extras(art: &mut Art) {
    let mut num: f64 = ((0.4) as f64).max((((art.head_sin) as f64).abs()) as f64);
    let mut num2: f64 = (art.head_sin * ((((art.pose.clone()[(19) as usize].clone() * std::f64::consts::PI) / 180.0)) as f64).sin());
    let mut array: Vec<Point> = vec![Point::default(); (144) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num3: f64 = (((((i) as f64) * std::f64::consts::PI) * 2.0) / (((array.clone().len() as i32)) as f64));
            let mut num4: f64 = (((((((i % 6))) as f64) / 6.0) * std::f64::consts::PI) * 2.0);
            let mut num5: f64 = ((1.0 + (0.075 * ((num4) as f64).cos())) + (0.02 * (((2.0 * num4)) as f64).cos()));
            let mut num6: f64 = ((256.0 * num5) * (((num3 + art.jummo_spin)) as f64).sin());
            let mut py: f64 = (512.0 - ((200.0 * num5) * (((num3 + art.jummo_spin)) as f64).cos()));
            let mut point: Point = buddy::fix(art, 499.0, py, -(4.0));
            let _ri295 = (i) as usize;
            array[_ri295] = cat::p((point.x + ((num6 * 0.138) * num)), (((point.y - ((num6 * 0.138) * num2))) as f64).min((0.5) as f64));
            { let _o = i; i += 1; _o };
        }
    }
    { let _ha296 = (if ((art.head_sin > -(0.3))) { (-(0.8)) } else { 11.5 }); wolf::add(art, _ha296, Some(jummo::SUN.clone()), None, &[wolf::poly(true, &(array.clone()))]) };
    if ((art.sin > -(0.4)) && (art.pose.clone()[(0) as usize].clone() > -(9.0))) {
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
        let mut point2: Point = { let mut _sc = _snap.clone_proj(); buddy::at(&mut _sc, { let mut _sc = _snap.clone_proj(); buddy::up(&mut _sc, y) }, (14.0 - ((((x - 600.0)) as f64).abs() * 0.03)), (((499.0 - x)) * 0.138), 0.3) };
        return cat::p(point2.x, ((point2.y) as f64).min((0.0) as f64));
        }) };
        wolf::add(art, 10.4, Some(jummo::SCARF.clone()), None, &[buddy::shape(at.clone(), true, &[596.0, 668.0, 596.0, 668.0, 630.0, 656.0, 672.0, 650.0, 672.0, 650.0, 668.0, 672.0, 660.0, 684.0, 660.0, 684.0, 656.0, 712.0, 650.0, 724.0, 650.0, 724.0, 626.0, 712.0, 604.0, 688.0]), buddy::oval(at.clone(), 602.0, 674.0, 15.0, 13.0, 0.0)]);
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha297 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; jummo::prints(art, dc, _ha297, &[446.0, 380.0, 514.0, 348.0, 550.0, 412.0, 342.0, 418.0, 622.0, 394.0, 306.0, 483.0, 687.0, 465.0, 410.0, 444.0, 727.0, 531.0, 295.0, 584.0, 690.0, 608.0]) };
    dc.draw_geometry(Some(&(jummo::PEACH.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[499.0, 424.0, 560.0, 430.0, 620.0, 452.0, 665.0, 492.0, 692.0, 540.0, 699.0, 590.0, 685.0, 628.0, 655.0, 650.0, 655.0, 690.0, 499.0, 700.0, 340.0, 690.0, 340.0, 650.0, 314.0, 628.0, 301.0, 590.0, 307.0, 540.0, 333.0, 492.0, 378.0, 452.0, 438.0, 430.0])));
    let mut array: Vec<f64> = vec![293.0, 706.0];
    for px in array.clone().iter().cloned() {
        dc.draw_geometry(Some(&(jummo::PEACH.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, px, 558.0, 23.0, 23.0, 0.0)));
    }
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 4.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[294.0, 553.0, 292.0, 561.0, 283.0, 563.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 4.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[703.0, 564.0, 703.0, 555.0, 709.0, 554.0, 711.0, 558.0, 718.0, 553.0])));
    dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[409.0, 462.0, 417.0, 440.0, 450.0, 426.0, 500.0, 421.0, 550.0, 426.0, 584.0, 440.0, 596.0, 462.0, 588.0, 480.0, 572.0, 486.0, 557.0, 481.0, 549.0, 473.0, 549.0, 473.0, 540.0, 482.0, 526.0, 486.0, 511.0, 481.0, 502.0, 473.0, 502.0, 473.0, 493.0, 482.0, 478.0, 486.0, 463.0, 481.0, 456.0, 473.0, 456.0, 473.0, 446.0, 482.0, 432.0, 486.0, 416.0, 479.0])));
    let mut array2: Vec<f64> = vec![-(1.0), 1.0];
    for num in array2.clone().iter().cloned() {
        let mut num2: f64 = (497.5 + (num * 77.5));
        if buddy::shows(art, num2) {
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 10.0)), buddy::f(art, (497.5 + (num * 67.0)), 532.0), buddy::f(art, (497.5 + (num * 50.0)), 540.0));
            if !(buddy::lid(art, dc, num2, 560.0, 22.0, buddy::COAL.clone(), 9.0)) {
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[(num2 - 25.0), 561.0, (num2 - 15.0), 551.0, num2, 548.0, (num2 + 15.0), 551.0, (num2 + 25.0), 561.0, (num2 + 20.0), 568.0, num2, 569.0, (num2 - 20.0), 568.0])));
            }
        }
        let mut num3: f64 = (498.5 + (num * 114.5));
        let mut array3: Vec<Point> = vec![Point::default(); (40) as usize];
        {
            let mut k: i32 = 0;
            while (k < (array3.clone().len() as i32)) {
                let mut num4: f64 = (((k) as f64) * 0.33);
                let mut num5: f64 = (4.0 + ((24.0 * ((k) as f64)) / (((array3.clone().len() as i32)) as f64)));
                let _ri298 = (k) as usize;
                array3[_ri298] = buddy::f(art, (num3 + ((num5 * ((num4) as f64).sin()) * ((0.0 - num)))), (595.0 + ((num5 * ((num4) as f64).cos()) * 0.95)));
                { let _o = k; k += 1; _o };
            }
        }
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, jummo::ROSE.clone(), 5.0))), &(wolf::poly(false, &(array3.clone()))));
    }
    if buddy::shows(art, 498.0) {
        dc.draw_geometry(Some(&(jummo::ROSE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 498.0, 570.0, 9.0, 6.0, 0.0)));
        buddy::open_mouth(art, dc, 512.0, 602.0, 14.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 8.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[485.0, 598.0, 505.0, 601.0, 525.0, 598.0, 543.0, 588.0])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(jummo::SUN.clone())), None, &({ let _ha299 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha299, 300.0, 700.0) }));
    if buddy::shows_back(art, 499.0) {
        let mut pen: Pen = buddy::ink_fn(art, jummo::NAVY.clone(), 11.0);
        { let _ha300 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; buddy::write(art, dc, _ha300, "JUMMO".to_string(), 503.0, 505.0, 62.0, pen.clone()) };
        dc.draw_geometry(Some(&(jummo::NAVY.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 440.0, 452.0, 7.0, 7.0, 0.0)));
        dc.draw_geometry(Some(&(jummo::NAVY.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 465.0, 452.0, 7.0, 7.0, 0.0)));
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha301 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; jummo::prints(art, dc, _ha301, &[375.0, 761.0, 474.0, 774.0, 420.0, 809.0, 567.0, 810.0, 624.0, 761.0, 502.0, 854.0, 410.0, 702.0]) };
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, jummo::BELT.clone(), 11.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[612.0, 676.0, 586.0, 728.0, 540.0, 779.0, 478.0, 812.0, 420.0, 826.0, 370.0, 829.0])));
    if (art.sin > -(0.2)) {
        dc.draw_geometry(Some(&(jummo::SCARF.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[385.0, 640.0, 385.0, 640.0, 400.0, 690.0, 428.0, 730.0, 468.0, 759.0, 508.0, 771.0, 508.0, 771.0, 560.0, 726.0, 600.0, 678.0, 615.0, 640.0, 615.0, 640.0])));
        if (art.sin > 0.0) {
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, jummo::NAVY.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[458.0, 696.0, 477.0, 683.0, 474.0, 706.0, 465.0, 720.0, 461.0, 712.0, 478.0, 690.0, 499.0, 674.0, 507.0, 679.0, 503.0, 700.0, 495.0, 717.0, 491.0, 708.0, 505.0, 686.0, 524.0, 672.0, 531.0, 680.0, 525.0, 711.0, 542.0, 704.0])));
            dc.draw_geometry(Some(&(jummo::NAVY.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 478.0, 672.0, 5.0, 5.0, 0.0)));
        }
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha302 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; jummo::prints(art, dc, _ha302, &[400.0, 780.0, 455.0, 740.0, 520.0, 835.0, 440.0, 830.0, 540.0, 730.0]) };
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, jummo::BELT.clone(), 11.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, false, &[386.0, 676.0, 430.0, 725.0, 500.0, 775.0, 560.0, 810.0, 630.0, 829.0])));
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    dc.draw_geometry(None, Some(&(cat::line(jummo::STITCH.clone(), 0.6))), &(buddy::star(buddy::flat_fn(), (hand.x + (vector.x * 1.0)), hand.y, 1.9, 0.58, 5)));
    let mut point: Point = (hand - (way * 9.0));
    dc.draw_geometry(None, Some(&(cat::line(jummo::STITCH.clone(), 0.6))), &(buddy::star(buddy::flat_fn(), point.x, point.y, 1.8, 0.58, 5)));
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    let mut point: Point = at.clone()(0.0, (art.foot_r * 0.8));
    dc.draw_geometry(None, Some(&(cat::line(jummo::STITCH.clone(), 0.6))), &(buddy::star(buddy::flat_fn(), (point.x - (1.5 * ((side) as f64))), (point.y - (4.0 * ((1.0 - sole)))), 1.8, 0.58, 5)));
}

