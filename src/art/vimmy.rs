#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static BROWN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8A705F".to_string()));
pub static EAR_BROWN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#714D3D".to_string()));
pub static EAR_FOLD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#5C3C2E".to_string()));
pub static CREAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FEF2EA".to_string()));
pub static FUR: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F7ECE0".to_string()));
pub static CURL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F1DDD5".to_string()));
pub static YELLOW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBF07D".to_string()));
pub static WING: LazyLock<Brush> = LazyLock::new(|| wolf::b("#9CCFE0".to_string()));
pub static CHEEK: LazyLock<Brush> = LazyLock::new(|| buddy::rosy(((214) as u8), ((142) as u8), ((176) as u8)));
pub static LEFT_EAR: LazyLock<Vec<f64>> = LazyLock::new(|| vec![421.0, 305.0, 414.0, 282.0, 388.0, 274.0, 350.0, 270.0, 318.0, 284.0, 288.0, 303.0, 254.0, 319.0, 243.0, 348.0, 213.0, 370.0, 200.0, 405.0, 206.0, 436.0, 188.0, 455.0, 189.0, 488.0, 169.0, 518.0, 189.0, 555.0, 184.0, 598.0, 213.0, 620.0, 235.0, 621.0, 265.0, 636.0, 296.0, 622.0, 304.0, 589.0, 332.0, 582.0, 340.0, 545.0, 354.0, 508.0, 345.0, 480.0, 347.0, 455.0, 338.0, 428.0, 343.0, 398.0, 360.0, 362.0]);
pub static RIGHT_EAR: LazyLock<Vec<f64>> = LazyLock::new(|| vec![600.0, 340.0, 610.0, 311.0, 630.0, 306.0, 655.0, 316.0, 683.0, 319.0, 713.0, 348.0, 742.0, 405.0, 767.0, 442.0, 756.0, 488.0, 775.0, 535.0, 754.0, 580.0, 761.0, 607.0, 749.0, 635.0, 755.0, 670.0, 722.0, 690.0, 710.0, 728.0, 683.0, 737.0, 655.0, 726.0, 622.0, 722.0, 606.0, 690.0, 610.0, 658.0, 590.0, 628.0, 602.0, 600.0, 594.0, 568.0, 608.0, 540.0, 605.0, 512.0, 631.0, 482.0, 626.0, 450.0, 632.0, 420.0, 620.0, 385.0]);

pub fn init(art: &mut Art) {
    art.shout = "VIMMY!".to_string();
    buddy::measure(art, 0.136, 0.87, 506.0, 465.0, 952.0, 785.0);
    buddy::stand_square(art);
    art.head_room = 12.0;
    art.round = 23.0;
    art.deep = 0.92;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 290.0, 60.0, 295.0, 110.0, 318.0, 145.0, 360.0, 163.0, 415.0, 168.0, 480.0, 166.0, 540.0, 150.0, 580.0, 95.0, 612.0, 40.0, 622.0, 0.0, 623.0])));
    art.bump = 3.5;
    art.bump_y = 520.0;
    art.bump_r = 8.0;
    buddy::rings(art, &[785.0, 134.0, 740.0, 134.0, 680.0, 122.0, 630.0, 108.0]);
    buddy::legs(art, 62.0, 58.0, 54.0);
    buddy::arms(art, 405.0, 650.0, 318.0, 718.0, 28.0, 18.0);
    art.bd_skin = vimmy::BROWN.clone();
    art.body_brush = vimmy::YELLOW.clone();
    { let _av = vimmy::FUR.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = (art.bd_go * ((13.0 + (4.0 * (((now * 7.0)) as f64).sin()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((6 + (i * 2))) as usize] = (-(12.0) - (3.0 * ((i) as f64)));
                p[((7 + (i * 2))) as usize] = (-(6.0) + (2.0 * ((((now * 12.0) + (((i) as f64) * 2.0))) as f64).sin()));
                p[((10 + (i * 3))) as usize] = 16.0;
                p[((11 + (i * 3))) as usize] = -(34.0);
                p[((12 + (i * 3))) as usize] = 17.0;
                { let _o = i; i += 1; _o };
            }
        }
        p[(19) as usize] += (5.0 * (((now * 7.0)) as f64).sin());
    }
}

pub fn add_behind(art: &mut Art) {
    let mut num: f64 = ((if ((art.bd_go > 0.2)) { (((art.bd_clock * 55.0)) as f64).sin() } else { ((0.25 * (((art.bd_clock * 3.0)) as f64).sin())) }));
    {
        let mut i: i32 = -(1);
        while (i <= 1) {
            let mut a: Point = buddy::at(art, 17.0, -(14.0), (((i) as f64) * 2.0), 0.3);
            let mut point: Point = buddy::at(art, (24.0 + (5.0 * num)), -(20.0), (((i) as f64) * 11.0), 0.3);
            let mut point2: Point = buddy::at(art, (12.0 + (2.0 * num)), -(19.0), (((i) as f64) * 9.0), 0.3);
            { let _ha645 = (wolf::near(art, -(16.0), (((i) as f64) * 4.0)) + 0.5); wolf::add(art, _ha645, Some(vimmy::WING.clone()), None, &[wolf::cone(a, 1.2, point, 5.4), wolf::cone(a, 1.2, point2, 3.8)]) };
            i += 2;
        }
    }
    if !(((art.bd_go > 0.1))) {
        return;
    }
    { let _ha646 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_opacity(_art.bd_go);
    {
        let mut j: i32 = 0;
        while (j < 20) {
            let mut num2: f64 = (((((j) as f64) + ((_art.bd_clock * 14.0) % 1.0))) / 20.0);
            let mut num3: f64 = ((num2 * std::f64::consts::PI) * 3.6);
            let mut center: Point = cat::p(((((0.0 - _art.cos)) * (((20.0 + (42.0 * num2)) + (9.0 * ((num3) as f64).sin())))) + ((26.0 * ((_art.sin) as f64).abs()) * ((num3) as f64).sin())), ((-(24.0) + (9.0 * ((num3) as f64).cos())) + (14.0 * num2)));
            let mut num4: f64 = (1.5 * ((1.0 - (0.6 * num2))));
            dc.draw_ellipse(Some(&(buddy::COAL.clone())), Some(&(cat::line(vimmy::YELLOW.clone(), 1.3))), center, num4, num4);
            { let _o = j; j += 1; _o };
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, -(40.0), None, _ha646, &[]) };
}

pub fn add_extras(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut left: bool = (i == 0);
            let mut num: f64 = ((((if left { 268 } else { 684 }))) as f64);
            let mut hx: f64 = ((((if left { 395 } else { 618 }))) as f64);
            let mut swing: f64 = ((0.75 * ((-(0.2)) as f64).max((art.ear.clone()[(i) as usize].clone()) as f64)) + ((art.bd_go * 0.35) * (((art.bd_clock * 11.0)) as f64).sin()));
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, num, hx, 325.0, 0.0, 0.62, swing);
            let mut flag: bool = ((((art.mid_x - num)) * art.head_cos) < (-(0.3) * (((art.mid_x - num)) as f64).abs()));
            { let _ha647 = Some({ let mut left = left.clone(); let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            if left {
                dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, vimmy::EAR_FOLD.clone(), 5.0))), &(buddy::shape(at.clone(), false, &[356.0, 318.0, 362.0, 330.0, 346.0, 337.0, 360.0, 345.0, 360.0, 360.0])));
            }
            }) as MoreFn }); wolf::add(art, (if flag { 11.4 } else { 12.6 }), Some(vimmy::EAR_BROWN.clone()), _ha647, &[buddy::shape(at.clone(), true, &((if left { vimmy::LEFT_EAR.clone() } else { vimmy::RIGHT_EAR.clone() })))]) };
            { let _o = i; i += 1; _o };
        }
    }
    let mut num2: f64 = ((2.0 * ((0.0) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64)) + ((((art.bd_clock * 2.4)) as f64).sin() * 0.6));
    let mut array: Vec<f64> = vec![450.0, 571.0];
    for num4 in array.clone().iter().cloned() {
        let mut center: Point = buddy::fix(art, (num4 + 40.0), 242.0, (3.0 - num2));
        let mut p: Vec<Point> = buddy::smooth(false, &[buddy::fix(art, num4, 322.0, 3.0).x, buddy::fix(art, num4, 322.0, 3.0).y, buddy::fix(art, (num4 + 3.0), 282.0, 3.0).x, buddy::fix(art, (num4 + 3.0), 282.0, 3.0).y, buddy::fix(art, (num4 + 17.0), 250.0, (3.0 - num2)).x, buddy::fix(art, (num4 + 17.0), 250.0, (3.0 - num2)).y, center.x, center.y]);
        { let _ha648 = (if ((art.head_sin > 0.0)) { 12.3 } else { 11.7 }); wolf::add(art, _ha648, Some(buddy::COAL.clone()), None, &[buddy::rope(p.clone(), 1.6), Geometry::ellipse(center, 2.6, 2.1)]) };
    }
    {
        let mut num5: i32 = 0;
        while (num5 < 11) {
            let mut num6: f64 = (((((num5) as f64) * std::f64::consts::PI) * 2.0) / 11.0);
            let mut num7: f64 = (18.5 * ((num6) as f64).cos());
            let mut num8: f64 = (20.5 * ((num6) as f64).sin());
            let mut center2: Point = buddy::at(art, 0.5, num7, num8, 0.35);
            let mut num9: f64 = (((wolf::near(art, num7, num8)) as f64).abs() / 20.5);
            { let _ha649 = (if ((wolf::near(art, num7, num8) > -(2.0))) { ((1.0 + (0.02 * wolf::near(art, num7, num8)))) } else { (-(6.0)) }); wolf::add(art, _ha649, Some(vimmy::YELLOW.clone()), None, &[Geometry::ellipse(center2, (3.4 + (2.6 * num9)), 3.4)]) };
            { let _o = num5; num5 += 1; _o };
        }
    }
    {
        let mut num10: i32 = 0;
        while (num10 < 12) {
            let mut num11: f64 = ((((num10) as f64) * std::f64::consts::PI) / 6.0);
            let mut num12: f64 = (13.0 * ((num11) as f64).cos());
            let mut num13: f64 = (15.0 * ((num11) as f64).sin());
            if (wolf::near(art, num12, num13) > -(4.0)) {
                { let _ha650 = vec![Geometry::ellipse(buddy::at(art, 21.0, num12, num13, 0.3), 5.4, 4.2)]; wolf::add(art, 10.0, Some(wolf::SNOW.clone()), None, &_ha650) };
            }
            { let _o = num10; num10 += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(vimmy::CREAM.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[430.0, 304.0, 580.0, 304.0, 595.0, 325.0, 577.0, 370.0, 553.0, 422.0, 543.0, 475.0, 553.0, 515.0, 590.0, 535.0, 590.0, 535.0, 690.0, 537.0, 690.0, 537.0, 690.0, 650.0, 690.0, 650.0, 320.0, 650.0, 320.0, 650.0, 320.0, 537.0, 320.0, 537.0, 424.0, 535.0, 424.0, 535.0, 459.0, 515.0, 470.0, 475.0, 460.0, 422.0, 436.0, 370.0, 416.0, 325.0])));
    if buddy::shows(art, 506.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, vimmy::CURL.clone(), 5.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[460.0, 340.0, 463.0, 368.0, 490.0, 381.0, 520.0, 368.0, 520.0, 348.0, 507.0, 347.0, 505.0, 365.0, 525.0, 380.0, 548.0, 372.0, 553.0, 352.0])));
    }
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        if buddy::shows(art, (506.0 + (m * 68.0))) {
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (506.0 + (m * x)), y) }}) };
            dc.draw_geometry(Some(&(vimmy::CHEEK.clone())), None, &(buddy::oval(at.clone(), 108.0, 527.0, 36.0, 34.0, 0.0)));
            let mut num: f64 = (506.0 + (m * 68.0));
            let mut pen: Pen = buddy::ink_fn(art, buddy::COAL.clone(), 7.0);
            if !(buddy::lid(art, dc, num, 475.0, 30.0, buddy::COAL.clone(), 9.0)) {
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, num, 473.0, 28.0, 46.0, 0.0)));
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha651 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha652 = ((num - 4.0) + (art.look_x * 5.0)); let _ha653 = (457.0 + (art.look_y * 5.0)); buddy::flower(_ha651, _ha652, _ha653, 17.0) }));
                dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[78.0, 432.0, 86.0, 423.0, 84.0, 408.0])));
            }
            dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[86.0, 438.0, 99.0, 431.0, 100.0, 415.0])));
            dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape(at.clone(), false, &[90.0, 446.0, 100.0, 438.0, 106.0, 441.0])));
        }
    }
    if buddy::shows(art, 506.0) {
        dc.draw_geometry(Some(&(vimmy::EAR_BROWN.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 506.0, 508.0, 15.0, 7.0, 0.0)));
        let mut array2: Vec<Vec<f64>> = vec![vec![501.0, 491.0], vec![507.0, 484.0], vec![512.0, 491.0]];
        for array3 in array2.clone().iter().cloned() {
            dc.draw_geometry(Some(&(vimmy::EAR_BROWN.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, array3.clone()[(0) as usize].clone(), array3.clone()[(1) as usize].clone(), 1.8, 1.8, 0.0)));
        }
        buddy::open_mouth(art, dc, 506.0, 526.0, 14.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, vimmy::EAR_BROWN.clone(), 5.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[480.0, 522.0, 487.0, 529.0, 506.0, 519.0, 506.0, 519.0, 526.0, 528.0, 535.0, 520.0])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 506.0) {
        { let _ha654 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha655 = buddy::ink_fn(art, vimmy::EAR_FOLD.clone(), 8.0); buddy::write(art, dc, _ha654, "VIMMY".to_string(), 508.0, 470.0, 38.0, _ha655) };
    }
}

pub fn stripes(dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    let mut array: Vec<f64> = vec![654.0, 722.0];
    for num in array.clone().iter().cloned() {
        let mut list: Vec<Point> = Vec::new();
        {
            let mut j: i32 = 0;
            while (j <= 14) {
                list.push(at.clone()((((356 + ((j * 300) / 14))) as f64), num));
                { let _o = j; j += 1; _o };
            }
        }
        {
            let mut num2: i32 = 14;
            while (num2 >= 0) {
                list.push(at.clone()((((356 + ((num2 * 300) / 14))) as f64), (num + 36.0)));
                { let _o = num2; num2 -= 1; _o };
            }
        }
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(wolf::poly(true, &(list.clone()))));
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    vimmy::stripes(dc, { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn });
    if (art.sin > 0.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, vimmy::YELLOW.clone(), 5.0))), &(wolf::poly(false, &[buddy::t(art, 402.0, 663.0), buddy::t(art, 406.0, 679.0), buddy::t(art, 412.0, 667.0), buddy::t(art, 416.0, 680.0), buddy::t(art, 420.0, 672.0), buddy::t(art, 424.0, 681.0)])));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    vimmy::stripes(dc, { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn });
}

