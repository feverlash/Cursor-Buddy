#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static FAIR: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D3E9F2".to_string()));
pub static STORM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#1D6698".to_string()));
pub static THREAD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#123F63".to_string()));
pub static TRIM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#B4E2F1".to_string()));
pub static FLUFF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F0F8FE".to_string()));
pub static RUBY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E965A5".to_string()));
pub static CLOVER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#22B26C".to_string()));
pub static LEMON: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBEE75".to_string()));
pub static AMBER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FDB515".to_string()));
pub static ORANGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F5891F".to_string()));
pub static INK2: LazyLock<Brush> = LazyLock::new(|| wolf::b("#203A4A".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "SMYLE!".to_string();
    buddy::measure(art, 0.116, 0.97, 525.0, 505.0, 973.0, 838.0);
    buddy::stand_square(art);
    art.head_room = 5.0;
    art.two_sided = true;
    art.round = 34.0;
    art.deep = 0.76;
    let mut array: Vec<f64> = vec![547.0, 285.0, 573.0, 291.0, 595.0, 307.0, 612.0, 331.0, 612.0, 331.0, 589.0, 385.0, 589.0, 385.0, 655.0, 364.0, 655.0, 364.0, 671.0, 425.0, 671.0, 425.0, 712.0, 382.0, 712.0, 382.0, 760.0, 432.0, 760.0, 432.0, 762.0, 368.0, 762.0, 368.0, 792.0, 385.0, 814.0, 418.0, 827.0, 470.0, 820.0, 503.0, 790.0, 538.0, 747.0, 549.0, 747.0, 549.0, 746.0, 580.0, 731.0, 605.0, 690.0, 628.0, 643.0, 637.0, 620.0, 687.0, 620.0, 687.0, 587.0, 707.0, 553.0, 712.0, 507.0, 693.0, 478.0, 663.0, 478.0, 663.0, 440.0, 677.0, 400.0, 675.0, 367.0, 650.0, 353.0, 620.0, 353.0, 620.0, 320.0, 629.0, 273.0, 623.0, 233.0, 590.0, 214.0, 540.0, 220.0, 500.0, 253.0, 463.0, 320.0, 444.0, 345.0, 430.0, 366.0, 400.0, 400.0, 380.0, 449.0, 377.0, 449.0, 377.0, 449.0, 345.0, 460.0, 320.0, 487.0, 298.0, 520.0, 286.0];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            array[(i) as usize] -= 525.0;
            i += 2;
        }
    }
    art.bd_outline = buddy::smooth(true, &(array.clone()));
    buddy::rings(art, &[838.0, 88.0, 815.0, 122.0, 785.0, 142.0, 740.0, 143.0, 690.0, 132.0, 650.0, 112.0]);
    buddy::legs(art, 62.0, 45.0, 58.0);
    buddy::arms(art, 392.0, 694.0, 332.0, 752.0, 45.0, 16.0);
    { let _av = smyle::FAIR.clone(); art.leg_brush = _av.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    art.arm_brush = smyle::STORM.clone();
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = (art.bd_go * ((12.0 + (3.0 * (((now * 4.0)) as f64).sin()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(0) as usize] = -(5.0);
        p[(4) as usize] = 7.0;
        p[(19) as usize] += (4.0 * (((now * 4.0)) as f64).sin());
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num: f64 = ((now * 6.0) + (((i) as f64) * std::f64::consts::PI));
                p[((6 + (i * 2))) as usize] = (-(15.0) + (2.5 * ((num) as f64).sin()));
                p[((7 + (i * 2))) as usize] = (-(4.0) + (2.0 * ((num) as f64).cos()));
                p[((10 + (i * 3))) as usize] = 4.0;
                p[((11 + (i * 3))) as usize] = (-(34.0) + (4.0 * (((now * 6.0)) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 36.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn puffs(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut x: f64, mut y: f64, mut k: f64) -> Geometry {
    return wolf::group(&[buddy::oval(at.clone(), (x - (58.0 * k)), (y + (12.0 * k)), (42.0 * k), (35.0 * k), 0.0), buddy::oval(at.clone(), (x - (28.0 * k)), (y - (22.0 * k)), (32.0 * k), (35.0 * k), 0.0), buddy::oval(at.clone(), (x + (15.0 * k)), (y + (8.0 * k)), (36.0 * k), (42.0 * k), 0.0), buddy::oval(at.clone(), (x + (55.0 * k)), (y + (14.0 * k)), (28.0 * k), (26.0 * k), 0.0), buddy::oval(at.clone(), (x - (10.0 * k)), (y + (18.0 * k)), (50.0 * k), (28.0 * k), 0.0)]).outlined();
}

pub fn bolt(mut at: Rc<dyn Fn(f64, f64) -> Point>) -> Geometry {
    return wolf::poly(true, &[at.clone()(866.0, 376.0), at.clone()(782.0, 423.0), at.clone()(824.0, 441.0), at.clone()(762.0, 505.0), at.clone()(859.0, 446.0), at.clone()(822.0, 421.0)]);
}

pub fn add_behind(art: &mut Art) {
    if (art.bd_go < 0.05) {
        return;
    }
    { let _ha595 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_opacity(_art.bd_go);
    let mut array: Vec<Brush> = vec![smyle::RUBY.clone(), smyle::CLOVER.clone(), smyle::LEMON.clone()];
    let mut num: f64 = (50.0 * _art.bd_go);
    {
        let mut i: i32 = -(1);
        while (i < 3) {
            let mut array2: Vec<Point> = vec![Point::default(); (26) as usize];
            {
                let mut j: i32 = 0;
                while (j < (array2.clone().len() as i32)) {
                    let mut num2: f64 = (((j) as f64) / 25.0);
                    let mut num3: f64 = ((2.4 * num2) * ((((num2 * 8.0) - (_art.bd_clock * 9.0))) as f64).sin());
                    let _ri592 = (j) as usize;
                    array2[_ri592] = { let _ha593 = ((((0.0 - _art.cos)) * ((4.0 + (num * num2)))) + (((_art.sin * 5.0) * ((((num2 * 5.0) - (_art.bd_clock * 5.0))) as f64).sin()) * num2)); let _ha594 = (((((-(19.0) + ((if ((i < 0)) { 0.0 } else { ((((((i - 1))) as f64) * 4.2)) }))) + num3) + ((((0.0) as f64).max((_art.sin) as f64) * 20.0) * num2)) - ((((0.0) as f64).max(((0.0 - _art.sin)) as f64) * 8.0) * num2)) + (3.0 * num2)); cat::p(_ha593, _ha594) };
                    { let _o = j; j += 1; _o };
                }
            }
            dc.draw_geometry(None, Some(&((if ((i < 0)) { Pen::new(Some(wolf::SNOW.clone()), 15.6) } else { Pen::new(Some(array.clone()[(i) as usize].clone()), 4.4) }))), &(wolf::poly(false, &(array2.clone()))));
            { let _o = i; i += 1; _o };
        }
    }
    {
        let mut k: i32 = 0;
        while (k < 6) {
            let mut num4: f64 = ((((_art.bd_clock * 1.2) + (((k) as f64) / 6.0))) % 1.0);
            let mut num5: f64 = ((((0.0 - _art.cos)) * ((14.0 + (9.0 * ((k) as f64))))) + (9.0 * (((((k) as f64) * 2.1)) as f64).sin()));
            let mut num6: f64 = ((-(34.0) - (5.0 * ((((k % 3))) as f64))) + ((if (((k % 2) == 0)) { ((24.0 * num4)) } else { ((-(6.0) * num4)) })));
            let mut num7: f64 = (4.2 * (((std::f64::consts::PI * num4)) as f64).sin());
            let mut geometry: Geometry = ((if (((k % 2) == 0)) { buddy::shape(buddy::flat_fn(), true, &[num5, (num6 - (num7 * 1.2)), num5, (num6 - (num7 * 1.2)), (num5 + (num7 * 0.7)), (num6 + (num7 * 0.2)), num5, (num6 + (num7 * 0.8)), (num5 - (num7 * 0.7)), (num6 + (num7 * 0.2))]) } else { buddy::star(buddy::flat_fn(), num5, num6, num7, 0.5, 5) }));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.2))), &(geometry.clone()));
            dc.draw_geometry(Some(&((if (((k % 2) == 0)) { smyle::STORM.clone() } else { smyle::AMBER.clone() }))), None, &(geometry.clone()));
            { let _o = k; k += 1; _o };
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, -(60.0), None, _ha595, &[]) };
}

pub fn add_extras(art: &mut Art) {
    let mut swing: f64 = ((0.12 * art.ear.clone()[(0) as usize].clone()) + (0.05 * (((art.bd_clock * 2.0)) as f64).sin()));
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, 300.0, 420.0, 430.0, 0.0, 0.62, swing);
    let mut num: f64 = buddy::side_depth(art, 300.0);
    let mut array: Vec<f64> = vec![159.0, 130.0, 106.0, 78.0];
    let mut array2: Vec<Brush> = vec![smyle::RUBY.clone(), smyle::CLOVER.clone(), smyle::LEMON.clone()];
    {
        let mut i: i32 = 0;
        while (i < 3) {
            let mut array3: Vec<Point> = vec![Point::default(); (48) as usize];
            {
                let mut j: i32 = 0;
                while (j < 24) {
                    let mut num2: f64 = (-(1.15) + ((2.0 * ((j) as f64)) / 23.0));
                    let _ri596 = (j) as usize;
                    array3[_ri596] = func.clone()((348.0 + (array.clone()[(i) as usize].clone() * ((num2) as f64).sin())), (463.0 - (array.clone()[(i) as usize].clone() * ((num2) as f64).cos())));
                    let _ri597 = ((47 - j)) as usize;
                    array3[_ri597] = func.clone()((348.0 + (array.clone()[((i + 1)) as usize].clone() * ((num2) as f64).sin())), (463.0 - (array.clone()[((i + 1)) as usize].clone() * ((num2) as f64).cos())));
                    { let _o = j; j += 1; _o };
                }
            }
            wolf::add(art, (11.2 + (0.05 * ((i) as f64))), Some(array2.clone()[(i) as usize].clone()), None, &[wolf::poly(true, &(array3.clone()))]);
            { let _o = i; i += 1; _o };
        }
    }
    wolf::add(art, (num - 0.05), Some(smyle::FLUFF.clone()), None, &[smyle::puffs(func.clone(), 243.0, 417.0, 1.0)]);
    let mut swing2: f64 = (((0.25 * art.bd_go) * (((art.bd_clock * 13.0)) as f64).sin()) + (0.2 * art.ear.clone()[(1) as usize].clone()));
    { let _ha598 = (buddy::side_depth(art, 815.0) + 0.05); let _ha599 = vec![smyle::bolt(buddy::side(art, 815.0, 790.0, 440.0, 2.0, 0.62, swing2))]; wolf::add(art, _ha598, Some(smyle::LEMON.clone()), None, &_ha599) };
}

pub fn half(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut m: f64) {
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut at = at.clone(); let mut m = m.clone(); Rc::new(move |x: f64, y: f64| {at.clone()((525.0 + (m * ((x - 525.0)))), y)}) };
    let mut p: Vec<f64> = vec![551.0, 270.0, 547.0, 285.0, 534.0, 350.0, 524.0, 400.0, 521.0, 460.0, 523.0, 505.0, 532.0, 560.0, 560.0, 626.0, 600.0, 671.0, 624.0, 700.0];
    let mut list: Vec<Point> = Vec::new();
    let mut array: Vec<Point> = buddy::smooth(false, &(p.clone()));
    {
        let mut num: i32 = 0;
        while (num < (array.clone().len() as i32)) {
            let mut point: Point = array.clone()[(num) as usize].clone();
            list.push(func.clone()(point.x, point.y));
            { let _o = num; num += 1; _o };
        }
    }
    {
        let mut num2: f64 = 720.0;
        while (num2 >= 260.0) {
            list.push(func.clone()(960.0, num2));
            num2 -= 20.0;
        }
    }
    dc.draw_geometry(Some(&(smyle::STORM.clone())), None, &(wolf::poly(true, &(list.clone()))));
    let mut pen: Pen = buddy::ink_fn(art, smyle::THREAD.clone(), 5.0);
    let mut array2: Vec<Vec<f64>> = vec![vec![545.0, 297.0], vec![534.0, 350.0], vec![525.0, 399.0], vec![520.0, 449.0], vec![538.0, 578.0], vec![560.0, 626.0], vec![600.0, 673.0]];
    for array3 in array2.clone().iter().cloned() {
        let mut num4: bool = false;
        if !(((m > 0.0))) {
            if !(((((((art.yaw + art.head_turn) - (std::f64::consts::PI / 2.0))) as f64).cos() < -(0.12)))) {
                continue;
            }
            num4 = buddy::shows_back(art, (1050.0 - array3.clone()[(0) as usize].clone()));
        } else {
            num4 = buddy::shows(art, array3.clone()[(0) as usize].clone());
        }
        if num4 {
            dc.draw_line(&(pen.clone()), func.clone()((array3.clone()[(0) as usize].clone() - 8.0), (array3.clone()[(1) as usize].clone() - 2.0)), func.clone()((array3.clone()[(0) as usize].clone() + 8.0), (array3.clone()[(1) as usize].clone() + 2.0)));
            dc.draw_line(&(pen.clone()), func.clone()((array3.clone()[(0) as usize].clone() - 5.0), (array3.clone()[(1) as usize].clone() + 6.0)), func.clone()((array3.clone()[(0) as usize].clone() + 5.0), (array3.clone()[(1) as usize].clone() - 6.0)));
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha600 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; smyle::half(art, dc, _ha600, 1.0) };
    dc.draw_geometry(Some(&(smyle::LEMON.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 383.0, 520.0, 36.0, 0.55, 5)));
    dc.draw_geometry(Some(&(smyle::FLUFF.clone())), None, &(smyle::puffs({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 348.0, 568.0, 0.56)));
    if (buddy::shows(art, 471.0) && !(buddy::lid(art, dc, 471.0, 504.0, 22.0, smyle::INK2.clone(), 9.0))) {
        dc.draw_geometry(Some(&(smyle::AMBER.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 471.0, 504.0, 27.0, 0.72, 8)));
        dc.draw_geometry(Some(&(smyle::ORANGE.clone())), Some(&(buddy::ink_fn(art, smyle::FLUFF.clone(), 5.0))), &({ let _ha601 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha602 = (471.0 + (art.look_x * 3.0)); let _ha603 = (504.0 + (art.look_y * 3.0)); buddy::oval(_ha601, _ha602, _ha603, 13.0, 13.0, 0.0) }));
    }
    if (buddy::shows(art, 578.0) && !(buddy::lid(art, dc, 578.0, 500.0, 20.0, smyle::INK2.clone(), 11.0))) {
        dc.draw_line(&(buddy::ink_fn(art, smyle::INK2.clone(), 14.0)), buddy::f(art, 562.0, 500.0), buddy::f(art, 594.0, 498.0));
    }
    if buddy::shows(art, 527.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, smyle::INK2.clone(), 8.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[519.0, 494.0, 524.0, 501.0, 532.0, 504.0, 540.0, 501.0])));
        dc.draw_geometry(Some(&(smyle::FLUFF.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[535.0, 505.0, 535.0, 505.0, 540.0, 515.0, 535.0, 521.0, 529.0, 515.0])));
        buddy::open_mouth(art, dc, 528.0, 541.0, 16.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, smyle::INK2.clone(), 14.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[511.0, 534.0, 518.0, 542.0, 528.0, 545.0, 539.0, 542.0, 546.0, 534.0])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha604 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; smyle::half(art, dc, _ha604, -(1.0)) };
    if (art.head_sin < -(0.35)) {
        { let _ha605 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha606 = buddy::ink_fn(art, smyle::THREAD.clone(), 8.0); buddy::write(art, dc, _ha605, "SMYLE".to_string(), 408.0, 505.0, 36.0, _ha606) };
    }
}

pub fn jersey_fn(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    dc.draw_geometry(Some(&(smyle::STORM.clone())), None, &(buddy::cover(art, at.clone(), 630.0, 782.0)));
    let mut pen: Pen = buddy::ink_fn(art, smyle::TRIM.clone(), 8.0);
    {
        let mut i: i32 = -(3);
        while (i <= 3) {
            let mut arg: f64 = (527.0 + (((((i) as f64) + 0.5)) * 45.0));
            dc.draw_line(&(pen.clone()), at.clone()(arg, 640.0), at.clone()(arg, 775.0));
            { let _o = i; i += 1; _o };
        }
    }
    let mut array: Vec<Point> = vec![Point::default(); (25) as usize];
    {
        let mut j: i32 = 0;
        while (j < (array.clone().len() as i32)) {
            let mut num: f64 = (375.0 + (((j) as f64) * 12.5));
            let _ri607 = (j) as usize;
            array[_ri607] = at.clone()(num, (776.0 + ((0.0004 * ((num - 527.0))) * ((num - 527.0)))));
            { let _o = j; j += 1; _o };
        }
    }
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, smyle::TRIM.clone(), 14.0))), &(wolf::poly(false, &(array.clone()))));
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha608 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; smyle::jersey_fn(art, dc, _ha608) };
    if (art.sin > 0.0) {
        dc.draw_geometry(Some(&(smyle::FLUFF.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 527.0, 719.0, 8.0, 8.0, 0.0)));
        dc.draw_geometry(Some(&(smyle::FLUFF.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 527.0, 750.0, 8.0, 8.0, 0.0)));
        { let _ha609 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; let _ha610 = buddy::ink_fn(art, smyle::LEMON.clone(), 9.0); buddy::write(art, dc, _ha609, "SKY".to_string(), 604.0, 728.0, 23.0, _ha610) };
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha611 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; smyle::jersey_fn(art, dc, _ha611) };
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            dc.draw_line(&(cat::line(smyle::TRIM.clone(), 0.9)), ((hand - (way * 4.0)) + ((vector * ((i) as f64)) * 2.9)), ((hand - (way * 8.0)) + ((vector * ((i) as f64)) * 2.6)));
            { let _o = i; i += 1; _o };
        }
    }
    dc.draw_geometry(Some(&(smyle::FAIR.clone())), None, &({ let _ha612 = (art.hand_r * 0.99); let _ha613 = (art.hand_r * 0.99); wolf::cone(hand, _ha612, (hand - (way * 0.1)), _ha613) }));
    dc.draw_line(&(cat::line(smyle::TRIM.clone(), 1.8)), ((hand - (way * 4.2)) + (vector * ((art.hand_r - 1.6)))), ((hand - (way * 4.2)) - (vector * ((art.hand_r - 1.6)))));
}

