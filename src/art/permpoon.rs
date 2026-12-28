#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static TEAL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#12B8BA".to_string()));
pub static ORANGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F89E5E".to_string()));
pub static YELLOW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F4EE8B".to_string()));
pub static MUZZLE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#90D4DF".to_string()));
pub static BLOSSOM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F7AECB".to_string()));
pub static TUNES: LazyLock<Vec<Brush>> = LazyLock::new(|| vec![wolf::b("#12A5A8".to_string()), wolf::b("#F58A3C".to_string()), wolf::b("#EE7FAE".to_string())]);

pub fn init(art: &mut Art) {
    art.shout = "PERMPOON!".to_string();
    buddy::measure(art, 0.15, 0.88, 500.0, 545.0, 954.0, 828.0);
    buddy::stand_square(art);
    art.face_you = 0.7;
    art.head_room = 14.0;
    art.round = 33.5;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 414.0, 44.0, 412.0, 52.0, 405.0, 55.0, 376.0, 76.0, 348.0, 113.0, 341.0, 150.0, 354.0, 168.0, 392.0, 171.0, 430.0, 206.0, 470.0, 225.0, 538.0, 208.0, 604.0, 156.0, 652.0, 85.0, 685.0, 0.0, 694.0])));
    art.bump = 4.5;
    art.bump_y = 570.0;
    art.bump_r = 9.0;
    buddy::rings(art, &[828.0, 62.0, 800.0, 76.0, 760.0, 77.0, 690.0, 66.0]);
    buddy::legs(art, 41.0, 28.0, 36.0);
    buddy::arms(art, 428.0, 712.0, 374.0, 790.0, 29.0, 17.0);
    art.shoulder_z = 9.0;
    { let _av = permpoon::TEAL.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.bd_skin = _av };
    art.body_brush = permpoon::ORANGE.clone();
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    let mut num: f64 = ((if ((((moving || (act == Act::Purr)) || (act == Act::Jump)) || (act == Act::Meow))) { 1.0 } else { ((if (((act == Act::None) && (rest < 2))) { 0.35 } else { 0.0 })) }));
    art.permpoon_music += (((num - art.permpoon_music)) * ((1.0 - (((((0.0 - dt)) * 5.0)) as f64).exp())));
    art.rise = ((art.bd_go * 3.0) * (((((now * 8.0)) as f64).sin()) as f64).abs());
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && (act != Act::Play)) && run) {
        let mut num: f64 = (((now * 8.0)) as f64).sin();
        p[(11) as usize] = (-(30.0) - (18.0 * num));
        p[(14) as usize] = (-(30.0) + (18.0 * num));
        { let _av = 30.0; p[(15) as usize] = _av; p[(12) as usize] = _av };
    }
}

pub fn add_behind(art: &mut Art) {
    { let _ha480 = wolf::near(art, -(13.0), 0.0); let _ha481 = vec![Geometry::ellipse(buddy::at(art, 5.0, -(11.5), 0.0, 0.3), 3.6, 3.6)]; wolf::add(art, _ha480, Some(permpoon::TEAL.clone()), None, &_ha481) };
}

pub fn note(mut x: f64, mut y: f64, mut s: f64) -> Vec<Geometry> {
    return vec![Geometry::ellipse(cat::p(x, y), (2.6 * s), (2.0 * s)), Geometry::rect(Rect::new((x + (1.5 * s)), (y - (8.0 * s)), (1.1 * s), (8.0 * s)), 0.0, 0.0), wolf::poly(true, &[cat::p((x + (1.5 * s)), (y - (8.0 * s))), cat::p((x + (5.6 * s)), (y - (5.6 * s))), cat::p((x + (5.2 * s)), (y - (3.4 * s))), cat::p((x + (1.5 * s)), (y - (5.4 * s)))])];
}

pub fn add_extras(art: &mut Art) {
    let mut list: Vec<Point> = Vec::new();
    let mut array: Vec<Vec<f64>> = vec![vec![304.0, 480.0], vec![304.0, 345.0], vec![318.0, 331.0], vec![683.0, 331.0], vec![697.0, 345.0], vec![697.0, 480.0]];
    for array2 in array.clone().iter().cloned() {
        list.push(buddy::fix(art, array2.clone()[(0) as usize].clone(), array2.clone()[(1) as usize].clone(), -(1.0)));
    }
    wolf::add(art, 11.2, Some(permpoon::YELLOW.clone()), None, &[buddy::rope(list.clone(), 4.2)]);
    let mut array3: Vec<f64> = vec![278.0, 722.0];
    for px in array3.clone().iter().cloned() {
        let mut center: Point = buddy::fix(art, px, 520.0, -(1.0));
        { let _ha482 = buddy::side_depth(art, px); let _ha483 = vec![Geometry::ellipse(center, (7.8 + (2.2 * ((art.head_cos) as f64).abs())), 10.4)]; wolf::add(art, _ha482, Some(permpoon::YELLOW.clone()), None, &_ha483) };
    }
    if !(((art.permpoon_music > 0.4))) {
        return;
    }
    { let _ha484 = Some({  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    {
        let mut k: i32 = 0;
        while (k < 4) {
            let mut num: f64 = ((((_art.bd_clock * 0.55) + (((k) as f64) / 4.0))) % 1.0);
            let mut num2: f64 = ((((if (((k % 2) != 0)) { 1 } else { (-(1)) }))) as f64);
            let mut x: f64 = (_art.q.clone()[(4) as usize].clone() + (num2 * ((38.0 + (5.0 * ((((_art.bd_clock * 3.0) + ((k) as f64))) as f64).sin())))));
            let mut y: f64 = ((_art.q.clone()[(5) as usize].clone() + 8.0) - (42.0 * num));
            dc.push_opacity((((1.0) as f64).min(((((_art.permpoon_music - 0.4)) * 2.0)) as f64) * ((1.0) as f64).min(((4.0 * (((std::f64::consts::PI * num)) as f64).sin())) as f64)));
            let mut array4: Vec<Geometry> = permpoon::note(x, y, 1.15);
            for geometry in array4.clone().iter().cloned() {
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.0))), &(geometry.clone()));
            }
            let mut array5: Vec<Geometry> = permpoon::note(x, y, 1.15);
            for geometry2 in array5.clone().iter().cloned() {
                dc.draw_geometry(Some(&(permpoon::TUNES.clone()[((k % 3)) as usize].clone())), None, &(geometry2.clone()));
            }
            dc.pop();
            { let _o = k; k += 1; _o };
        }
    }
    }) as MoreFn }); wolf::add(art, 20.0, None, _ha484, &[]) };
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![389.0, 615.0];
    for num in array.clone().iter().cloned() {
        if (art.head_sin > 0.1) {
            let mut num2: f64 = num;
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut _snap = art.clone_proj(); Rc::new(move |px: f64, py: f64| {{ let mut _sc = _snap.clone_proj(); buddy::fix(&mut _sc, px, py, 0.0) }}) };
            dc.draw_geometry(Some(&(permpoon::ORANGE.clone())), None, &(buddy::shape(at.clone(), true, &[(num2 - 33.0), 405.0, (num2 - 33.0), 405.0, (num2 - 26.0), 383.0, num2, 371.0, (num2 + 26.0), 383.0, (num2 + 33.0), 405.0, (num2 + 33.0), 405.0])));
        }
    }
    dc.draw_geometry(Some(&(permpoon::MUZZLE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 500.0, 567.0, 65.0, 62.0, 0.0)));
    let mut array2: Vec<f64> = vec![391.0, 607.0];
    for num4 in array2.clone().iter().cloned() {
        if (buddy::shows(art, num4) && !(buddy::lid(art, dc, (num4 + 6.0), 540.0, 24.0, buddy::COAL.clone(), 10.0))) {
            let mut num5: f64 = (art.look_x * 3.0);
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (num4 + num5), 545.0, 22.0, 18.0, -(0.15))));
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 12.0)), buddy::f(art, ((num4 + 16.0) + num5), 490.0), buddy::f(art, ((num4 + 16.0) + num5), 543.0));
        }
    }
    if buddy::shows(art, 500.0) {
        buddy::open_mouth(art, dc, 500.0, 574.0, 17.0);
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 499.0, 523.0, 14.0, 9.0, 0.0)));
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 11.0)), buddy::f(art, 499.0, 525.0), buddy::f(art, 499.0, 572.0));
    }
    if buddy::shows(art, 628.0) {
        dc.draw_geometry(Some(&(permpoon::BLOSSOM.clone())), None, &(buddy::heart({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 628.0, 609.0, 27.0, 0.15)));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 500.0) {
        { let _ha485 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha486 = buddy::ink_fn(art, permpoon::ORANGE.clone(), 8.0); buddy::write(art, dc, _ha485, "PERMPOON".to_string(), 504.0, 520.0, 36.0, _ha486) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    if (art.sin > 0.0) {
        let mut pen: Pen = buddy::ink_fn(art, permpoon::TEAL.clone(), 9.0);
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[487.0, 780.0, 487.0, 780.0, 487.0, 724.0, 487.0, 724.0, 510.0, 724.0, 517.0, 733.0, 508.0, 742.0, 490.0, 742.0])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[498.0, 790.0, 498.0, 790.0, 498.0, 755.0, 498.0, 755.0, 520.0, 754.0, 529.0, 745.0, 520.0, 736.0])));
    }
}

