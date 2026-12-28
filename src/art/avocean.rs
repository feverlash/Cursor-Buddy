#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static GREEN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C3E4BE".to_string()));
pub static PEEL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#3F8D57".to_string()));
pub static PURPLE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E2CDEF".to_string()));
pub static LOGO: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A384BC".to_string()));
pub static BLUE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#92DAF7".to_string()));
pub static STONE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#93543F".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EE1C25".to_string()));
pub static TONGUE2: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F06BA8".to_string()));
pub static LIME: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D8E26A".to_string()));
pub static WATER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8FD3EE".to_string()));
pub static FOAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D5F1FB".to_string()));
pub static LEFT_EAR: LazyLock<Vec<f64>> = LazyLock::new(|| vec![406.0, 401.0, 406.0, 401.0, 360.0, 415.0, 310.0, 446.0, 276.0, 494.0, 263.0, 545.0, 284.0, 580.0, 325.0, 584.0, 368.0, 556.0, 396.0, 500.0, 404.0, 450.0]);
pub static RIGHT_EAR: LazyLock<Vec<f64>> = LazyLock::new(|| vec![566.0, 382.0, 578.0, 355.0, 596.0, 331.0, 596.0, 331.0, 594.0, 346.0, 606.0, 352.0, 617.0, 344.0, 617.0, 332.0, 617.0, 332.0, 634.0, 336.0, 644.0, 326.0, 642.0, 313.0, 642.0, 313.0, 656.0, 314.0, 660.0, 300.0, 647.0, 288.0, 647.0, 288.0, 680.0, 279.0, 712.0, 290.0, 726.0, 325.0, 712.0, 366.0, 675.0, 402.0, 630.0, 421.0, 592.0, 414.0]);

pub fn init(art: &mut Art) {
    art.shout = "AVOCEAN!".to_string();
    buddy::measure(art, 0.142, 0.88, 512.0, 490.0, 960.0, 845.0);
    buddy::stand_square(art);
    art.one_piece = true;
    art.arms_behind = true;
    art.face_you = 0.5;
    art.head_room = 10.0;
    art.round = 26.0;
    art.head_low = 20.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 326.0, 70.0, 336.0, 128.0, 366.0, 164.0, 410.0, 180.0, 460.0, 181.0, 505.0, 168.0, 552.0, 152.0, 582.0, 105.0, 600.0, 0.0, 605.0])));
    art.bump = 3.0;
    art.bump_y = 505.0;
    art.bump_r = 9.0;
    buddy::rings(art, &[845.0, 80.0, 815.0, 118.0, 775.0, 138.0, 700.0, 158.0, 620.0, 160.0, 590.0, 156.0]);
    buddy::legs(art, 74.0, 48.0, 53.0);
    buddy::arms(art, 370.0, 628.0, 258.0, 632.0, 40.0, 20.0);
    art.hand_x = 0.0;
    { let _av = avocean::GREEN.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    art.leg_brush = avocean::BLUE.clone();
    art.arm_brush = avocean::PURPLE.clone();
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = (art.bd_go * ((3.0 + (2.0 * (((now * 5.0)) as f64).sin()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(0) as usize] = -(8.0);
        p[(1) as usize] = -(24.0);
        p[(2) as usize] = 0.0;
        p[(3) as usize] = -(36.0);
        p[(4) as usize] = 12.0;
        p[(5) as usize] = -(50.0);
        p[(18) as usize] = -(4.0);
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num: f64 = ((now * 9.0) + (((i) as f64) * std::f64::consts::PI));
                p[((6 + (i * 2))) as usize] = (-(24.0) + (3.0 * ((((now * 18.0) + (((i) as f64) * std::f64::consts::PI))) as f64).cos()));
                p[((7 + (i * 2))) as usize] = (-(8.0) + (5.0 * ((((now * 18.0) + (((i) as f64) * std::f64::consts::PI))) as f64).sin()));
                p[((10 + (i * 3))) as usize] = (10.0 + (24.0 * ((num) as f64).cos()));
                p[((11 + (i * 3))) as usize] = (-(38.0) - (20.0 * ((num) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 27.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn add_behind(art: &mut Art) {
    if (art.bd_go < 0.05) {
        return;
    }
    { let _ha26 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.push_opacity(_art.bd_go);
    {
        let mut i: i32 = 0;
        while (i < 3) {
            let mut num: f64 = ((((_art.bd_clock * 0.9) + (((i) as f64) / 3.0))) % 1.0);
            cat::line((if ((i == 0)) { avocean::WATER.clone() } else { avocean::FOAM.clone() }), 2.0);
            dc.push_opacity((1.0 - num));
            dc.draw_ellipse(None, Some(&(cat::line(avocean::WATER.clone(), 1.8))), cat::p(0.0, (2.0 + _art.rise)), (22.0 + (24.0 * num)), (5.0 + (6.0 * num)));
            dc.pop();
            { let _o = i; i += 1; _o };
        }
    }
    {
        let mut j: i32 = 0;
        while (j < 12) {
            let mut num2: f64 = ((((_art.bd_clock * 2.0) + (((j) as f64) * 0.37))) % 1.0);
            let mut y: f64 = (4.0 - (((16.0 + (6.0 * ((((j % 3))) as f64)))) * (((std::f64::consts::PI * ((0.1 + (0.85 * num2))))) as f64).sin()));
            let mut center: Point = cat::see(_art, (-(26.0) - (16.0 * num2)), y, (11.0 * (((((j) as f64) * 1.9)) as f64).sin()), 1.0);
            let mut num3: f64 = (3.2 * ((1.0 - (0.7 * num2))));
            dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, center, (num3 + 1.0), (num3 + 1.0));
            dc.draw_ellipse(Some(&((if (((j % 2) == 0)) { avocean::WATER.clone() } else { avocean::FOAM.clone() }))), None, center, num3, num3);
            { let _o = j; j += 1; _o };
        }
    }
    dc.pop();
    }) as MoreFn }); wolf::add(art, -(60.0), None, _ha26, &[]) };
}

pub fn add_ring(art: &mut Art) {
    let mut up: f64 = ((20.0 + ((0.0) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64)) + (0.8 * (((art.bd_clock * 3.0)) as f64).sin()));
    let mut spin: f64 = ((art.bd_clock * 2.5) * art.bd_go);
    let mut round: Vec<Point> = vec![Point::default(); (97) as usize];
    let mut num: f64 = -(100.0);
    {
        let mut i: i32 = 0;
        while (i < (round.clone().len() as i32)) {
            let mut num2: f64 = (((((i) as f64) * std::f64::consts::PI) / 48.0) - art.yaw);
            let _ri27 = (i) as usize;
            round[_ri27] = buddy::at(art, up, (24.5 * ((num2) as f64).cos()), (24.5 * ((num2) as f64).sin()), 0.85);
            num = ((num) as f64).max((round.clone()[(i) as usize].clone().y) as f64);
            { let _o = i; i += 1; _o };
        }
    }
    let mut num3: f64 = ((0.0) as f64).min(((-(5.5) - num)) as f64);
    {
        let mut j: i32 = 0;
        while (j < (round.clone().len() as i32)) {
            round[(j) as usize].y += num3;
            { let _o = j; j += 1; _o };
        }
    }
    let mut array: Vec<Point> = vec![Point::default(); (49) as usize];
    for _ci in 0..((array.clone().len() as i32)) as usize { array[_ci] = round[_ci]; };
    let mut bands: MoreFn = { let mut spin = spin.clone(); let mut round = round.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    let mut pen: Pen = Pen::new(Some(avocean::RED.clone()), 11.5);
    {
        let mut k: i32 = 0;
        while (k < 8) {
            let mut list2: Vec<Point> = Vec::new();
            {
                let mut l: i32 = 0;
                while (l <= 8) {
                    let mut num4: f64 = ((((((((k) as f64) * 12.0) + (((l) as f64) * 0.75)) + 3.0) + (((((_art.yaw - (std::f64::consts::PI / 2.0)) + spin)) * 48.0) / std::f64::consts::PI))) % 96.0);
                    num4 = (((num4 + 96.0)) % 96.0);
                    let mut num5: i32 = ((num4) as i32);
                    list2.push(wolf::mid(round.clone()[(num5) as usize].clone(), round.clone()[((num5 + 1)) as usize].clone(), (num4 - ((num5) as f64))));
                    { let _o = l; l += 1; _o };
                }
            }
            dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &(list2.clone()))));
            { let _o = k; k += 1; _o };
        }
    }
    }) as MoreFn };
    let mut tube: Geometry = buddy::rope(round.clone(), 11.5);
    wolf::add(art, -(7.0), Some(wolf::SNOW.clone()), Some(bands.clone()), &[tube.clone()]);
    if !(((art.pose.clone()[(0) as usize].clone() < -(9.0)))) {
        let mut list: Vec<Point> = array.clone().to_vec();
        let mut vector: Vector = (array.clone()[(24) as usize].clone() - wolf::mid(array.clone()[(0) as usize].clone(), array.clone()[(48) as usize].clone(), 0.5));
        vector = vector.normalize();
        list.insert((0) as usize, (array.clone()[(0) as usize].clone() + (((array.clone()[(0) as usize].clone() - array.clone()[(48) as usize].clone())) * 0.3)));
        list.push((array.clone()[(48) as usize].clone() + (((array.clone()[(48) as usize].clone() - array.clone()[(0) as usize].clone())) * 0.3)));
        let mut half: Geometry = wolf::poly(true, &[list.clone()[(0) as usize].clone(), list.clone()[(((list.clone().len() as i32) - 1)) as usize].clone(), (list.clone()[(((list.clone().len() as i32) - 1)) as usize].clone() + (vector * 60.0)), (list.clone()[(0) as usize].clone() + (vector * 60.0))]);
        { let _ha28 = Some({ let mut bands = bands.clone(); let mut tube = tube.clone(); let mut half = half.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
        dc.push_clip(&(half.clone()));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(_art.colours.clone().detail, 0.9))), &(tube.clone()));
        dc.push_clip(&(tube.clone()));
        bands.clone()(_art, dc);
        dc.pop();
        dc.pop();
        }) as MoreFn }); wolf::add(art, 10.5, None, _ha28, &[]) };
    }
}

pub fn add_extras(art: &mut Art) {
    avocean::add_ring(art);
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut flag: bool = (i == 0);
            let mut num: f64 = ((((if flag { 330 } else { 655 }))) as f64);
            let mut num2: f64 = ((-(0.3)) as f64).max((art.ear.clone()[(i) as usize].clone()) as f64);
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = ((if flag { buddy::side(art, num, 400.0, 410.0, 3.0, 0.62, (0.8 * num2)) } else { buddy::side(art, num, 585.0, 400.0, 3.0, 0.62, (-(0.5) * num2)) }));
            let mut flag2: bool = ((((art.mid_x - num)) * art.head_cos) < (-(0.3) * (((art.mid_x - num)) as f64).abs()));
            { let _ha29 = (if ((flag2 || (art.head_sin < -(0.3)))) { 0.2 } else { 12.6 }); wolf::add(art, _ha29, Some(avocean::BLUE.clone()), None, &[buddy::shape(at.clone(), true, &((if flag { avocean::LEFT_EAR.clone() } else { avocean::RIGHT_EAR.clone() })))]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(avocean::PURPLE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[402.0, 402.0, 430.0, 378.0, 480.0, 364.0, 530.0, 367.0, 565.0, 385.0, 592.0, 413.0, 592.0, 413.0, 632.0, 418.0, 657.0, 445.0, 663.0, 485.0, 645.0, 530.0, 600.0, 566.0, 545.0, 585.0, 490.0, 590.0, 420.0, 580.0, 376.0, 562.0, 358.0, 545.0, 385.0, 500.0, 400.0, 450.0])));
    let mut array: Vec<Vec<f64>> = vec![vec![451.0, 483.0], vec![537.0, 472.0]];
    for array2 in array.clone().iter().cloned() {
        if (buddy::shows(art, array2.clone()[(0) as usize].clone()) && !(buddy::lid(art, dc, array2.clone()[(0) as usize].clone(), array2.clone()[(1) as usize].clone(), 16.0, buddy::COAL.clone(), 8.0))) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha30 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha31 = (array2.clone()[(0) as usize].clone() + (art.look_x * 4.0)); let _ha32 = (array2.clone()[(1) as usize].clone() + (art.look_y * 4.0)); buddy::oval(_ha30, _ha31, _ha32, 10.0, 10.0, 0.0) }));
        }
    }
    if buddy::shows(art, 494.0) {
        let mut num: f64 = (1.0 + (0.5 * art.mouth));
        dc.draw_geometry(Some(&(avocean::TONGUE2.clone())), Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[477.0, 517.0, 477.0, 517.0, 494.0, 508.0, 519.0, 513.0, 519.0, 513.0, 515.0, (516.0 + (14.0 * num)), 499.0, (518.0 + (18.0 * num)), 482.0, (516.0 + (14.0 * num))])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[462.0, 515.0, 476.0, 520.0, 488.0, 513.0, 493.0, 500.0, 493.0, 500.0, 501.0, 513.0, 516.0, 517.0, 532.0, 507.0])));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 493.0, 491.0, 14.0, 8.0, -(0.05))));
    }
}

pub fn behind(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut top: f64, mut bottom: f64) -> Geometry {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut num: f64 = top;
        while (num <= bottom) {
            list.push(at.clone()(200.0, num));
            num += 20.0;
        }
    }
    {
        let mut num2: f64 = bottom;
        while (num2 >= top) {
            list.push(at.clone()(824.0, num2));
            num2 -= 20.0;
        }
    }
    return wolf::poly(true, &(list.clone()));
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(avocean::PEEL.clone())), None, &(avocean::behind({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, 300.0, 700.0)));
    if buddy::shows_back(art, 512.0) {
        { let _ha33 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha34 = buddy::ink_fn(art, avocean::LIME.clone(), 8.0); buddy::write(art, dc, _ha33, "AVOCEAN".to_string(), 515.0, 500.0, 36.0, _ha34) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(avocean::STONE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[417.0, 760.0, 417.0, 760.0, 417.0, 685.0, 435.0, 637.0, 485.0, 614.0, 535.0, 637.0, 553.0, 685.0, 553.0, 760.0, 553.0, 760.0])));
    if (art.sin > 0.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, avocean::LOGO.clone(), 9.0))), &(wolf::poly(false, &[buddy::t(art, 573.0, 624.0), buddy::t(art, 584.0, 648.0), buddy::t(art, 594.0, 606.0)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, avocean::LOGO.clone(), 9.0))), &(wolf::poly(false, &[buddy::t(art, 611.0, 606.0), buddy::t(art, 603.0, 625.0), buddy::t(art, 616.0, 628.0), buddy::t(art, 604.0, 650.0)])));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(avocean::PEEL.clone())), None, &(avocean::behind({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, 480.0, 880.0)));
}

