#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static WHITE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBF7F4".to_string()));
pub static BLACK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#2E2C2D".to_string()));
pub static SHELL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F1EFE5".to_string()));
pub static SHELL_EDGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CFCCBC".to_string()));
pub static YELLOW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFDB4D".to_string()));
pub static LIP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F5C400".to_string()));
pub static TEAL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#3FC1CF".to_string()));
pub static DEEP_TEAL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#139CAB".to_string()));
pub static CHEEK: LazyLock<Brush> = LazyLock::new(|| buddy::rosy(((248) as u8), ((205) as u8), ((222) as u8)));
pub static CRACK: LazyLock<Vec<f64>> = LazyLock::new(|| vec![300.0, 742.0, 330.0, 742.0, 350.0, 727.0, 383.0, 748.0, 397.0, 720.0, 463.0, 757.0, 500.0, 738.0, 512.0, 746.0, 541.0, 737.0, 563.0, 781.0, 640.0, 706.0, 673.0, 740.0, 710.0, 740.0]);

pub fn init(art: &mut Art) {
    art.shout = "LUNAR!".to_string();
    buddy::measure(art, 0.137, 0.87, 505.0, 455.0, 955.0, 885.0);
    buddy::stand_square(art);
    art.head_room = 6.0;
    art.round = 26.8;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 267.0, 80.0, 277.0, 130.0, 305.0, 160.0, 350.0, 174.0, 400.0, 188.0, 455.0, 196.0, 500.0, 190.0, 545.0, 160.0, 580.0, 110.0, 602.0, 50.0, 612.0, 0.0, 614.0])));
    art.bump = 5.0;
    art.bump_y = 530.0;
    art.bump_r = 8.0;
    buddy::rings(art, &[885.0, 72.0, 850.0, 125.0, 800.0, 160.0, 745.0, 177.0, 690.0, 160.0, 640.0, 130.0, 600.0, 100.0]);
    buddy::legs(art, 72.0, 42.0, 60.0);
    buddy::arms(art, 395.0, 640.0, 288.0, 742.0, 44.0, 22.0);
    art.bd_skin = lunar::WHITE.clone();
    { let _av = lunar::BLACK.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av };
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && (act != Act::Play)) && run) {
        let mut num: f64 = (((now * 22.0)) as f64).sin();
        { let _av = -(4.0); p[(13) as usize] = _av; p[(10) as usize] = _av };
        { let _av = (-(38.0) - (14.0 * num)); p[(14) as usize] = _av; p[(11) as usize] = _av };
        { let _av = 38.0; p[(15) as usize] = _av; p[(12) as usize] = _av };
    }
}

pub fn bloom(dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut x: f64, mut y: f64, mut r: f64, mut pen: f64) {
    let mut geometry: Geometry = buddy::flower(at.clone(), x, y, r);
    dc.draw_geometry(None, Some(&(cat::line(lunar::DEEP_TEAL.clone(), pen))), &(geometry.clone()));
    dc.draw_geometry(Some(&(lunar::TEAL.clone())), None, &(geometry.clone()));
    {
        let mut i: i32 = 0;
        while (i < 5) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) * 0.4);
            dc.draw_line(&(cat::line(lunar::DEEP_TEAL.clone(), (pen * 0.6))), at.clone()(x, y), at.clone()((x + ((0.62 * r) * ((num) as f64).sin())), (y - ((0.62 * r) * ((num) as f64).cos()))));
            { let _o = i; i += 1; _o };
        }
    }
    dc.draw_geometry(Some(&(lunar::YELLOW.clone())), None, &(buddy::oval(at.clone(), x, y, (r * 0.18), (r * 0.18), 0.0)));
}

pub fn add_behind(art: &mut Art) {
    { let _ha355 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(buddy::flower(buddy::flat_fn(), x, y, r)));
    lunar::bloom(dc, buddy::flat_fn(), x, y, r, 0.7);
    }) as TrailFn }; buddy::trail(art, 8, 5.5, _ha355) };
}

pub fn add_extras(art: &mut Art) {
    let mut array: Vec<f64> = vec![366.0, 645.0];
    for num in array.clone().iter().cloned() {
        let mut num2: f64 = num;
        { let _ha357 = buddy::side_depth(art, num2); let _ha358 = vec![buddy::oval({ let _ha356 = (0.35 * art.ear.clone()[((if (!(((num2 < art.mid_x)))) { 1 } else { 0 })) as usize].clone()); buddy::side(art, num2, num2, 360.0, 0.0, 0.7, _ha356) }, num2, 311.0, 69.0, 68.0, 0.0)]; wolf::add(art, _ha357, Some(lunar::BLACK.clone()), None, &_ha358) };
    }
    let mut on: Rc<dyn Fn(f64, f64) -> Point> = { let _ha359 = (0.35 * art.ear.clone()[(1) as usize].clone()); buddy::side(art, 635.0, 635.0, 360.0, 5.0, 0.6, _ha359) };
    { let _ha360 = (if ((art.head_sin < -(0.1))) { 11.2 } else { 12.7 }); let _ha361 = Some({ let mut on = on.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    lunar::bloom(dc, on.clone(), 635.0, 317.0, 58.0, 0.8);
    }) as MoreFn }); wolf::add(art, _ha360, Some(lunar::TEAL.clone()), _ha361, &[buddy::flower(on.clone(), 635.0, 317.0, 58.0)]) };
    { let _ha362 = vec![Geometry::ellipse(buddy::fix(art, 496.0, 260.0, 0.0), 1.7, 1.7), Geometry::ellipse(buddy::fix(art, 514.0, 260.0, 0.0), 1.7, 1.7)]; wolf::add(art, 11.9, Some(lunar::WHITE.clone()), None, &_ha362) };
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (505.0 + (m * ((505.0 - x)))), y) }}) };
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        dc.draw_geometry(Some(&(lunar::BLACK.clone())), None, &(buddy::shape(at.clone(), true, &[345.0, 497.0, 358.0, 468.0, 385.0, 425.0, 410.0, 401.0, 430.0, 398.0, 455.0, 409.0, 470.0, 435.0, 474.0, 465.0, 465.0, 500.0, 440.0, 518.0, 400.0, 522.0, 362.0, 516.0])));
        if buddy::shows(art, (505.0 + (m * 113.0))) {
            dc.draw_geometry(Some(&(lunar::CHEEK.clone())), None, &(buddy::oval(at.clone(), 392.0, 542.0, 38.0, 34.0, 0.0)));
        }
        let mut px: f64 = (505.0 + (m * 70.0));
        if (buddy::shows(art, px) && !(buddy::lid(art, dc, px, 466.0, 29.0, wolf::SNOW.clone(), 8.0))) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 6.0))), &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, px, 466.0, 29.0, 30.0, 0.0)));
            dc.draw_geometry(Some(&((if ((m < 0.0)) { lunar::TEAL.clone() } else { lunar::YELLOW.clone() }))), None, &({ let _ha363 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha364 = ((505.0 + (m * 58.0)) + (art.look_x * 6.0)); let _ha365 = (473.0 + (art.look_y * 5.0)); buddy::heart(_ha363, _ha364, _ha365, 10.0, (((0.0 - m)) * 0.3)) }));
        }
    }
    if buddy::shows(art, 544.0) {
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 544.0, 363.0, 3.0, 3.0, 0.0)));
    }
    if buddy::shows(art, 396.0) {
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 396.0, 572.0, 3.0, 3.0, 0.0)));
    }
    if (art.head_sin > -(0.2)) {
        dc.draw_geometry(Some(&(lunar::YELLOW.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[449.0, 533.0, 462.0, 520.0, 480.0, 497.0, 505.0, 487.0, 530.0, 497.0, 548.0, 520.0, 561.0, 533.0, 555.0, 546.0, 540.0, 560.0, 505.0, 570.0, 470.0, 560.0, 455.0, 546.0])));
        buddy::open_mouth(art, dc, 505.0, 541.0, 32.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, lunar::LIP.clone(), 11.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[455.0, 531.0, 475.0, 541.0, 505.0, 546.0, 535.0, 541.0, 555.0, 531.0])));
        dc.draw_geometry(Some(&(lunar::LIP.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 498.0, 520.0, 3.0, 3.0, 0.0)));
        dc.draw_geometry(Some(&(lunar::LIP.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 512.0, 520.0, 3.0, 3.0, 0.0)));
    }
}

pub fn map(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut p: Vec<f64>, mut down: bool) -> Vec<Point> {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i < (p.clone().len() as i32)) {
            list.push(at.clone()(p.clone()[(i) as usize].clone(), p.clone()[((i + 1)) as usize].clone()));
            i += 2;
        }
    }
    if down {
        {
            let mut num: f64 = 760.0;
            while (num < 940.0) {
                list.push(at.clone()(710.0, num));
                num += 15.0;
            }
        }
        {
            let mut num2: f64 = 710.0;
            while (num2 >= 300.0) {
                list.push(at.clone()(num2, 940.0));
                num2 -= 41.0;
            }
        }
        {
            let mut num3: f64 = 925.0;
            while (num3 > 745.0) {
                list.push(at.clone()(300.0, num3));
                num3 -= 15.0;
            }
        }
    }
    return list.clone();
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(lunar::WHITE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 505.0, 748.0, 150.0, 104.0, 0.0)));
    dc.draw_geometry(Some(&(lunar::SHELL.clone())), Some(&(cat::line(lunar::SHELL.clone(), 0.8))), &(wolf::poly(true, &(lunar::map({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, lunar::CRACK.clone(), true)))));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, lunar::SHELL_EDGE.clone(), 6.0))), &(wolf::poly(false, &(lunar::map({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, lunar::CRACK.clone(), false)))));
    if (art.sin > 0.2) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, lunar::TEAL.clone(), 8.0))), &(wolf::poly(false, &[buddy::t(art, 558.0, 690.0), buddy::t(art, 572.0, 686.0), buddy::t(art, 560.0, 700.0), buddy::t(art, 574.0, 709.0)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, lunar::LIP.clone(), 8.0))), &(wolf::poly(false, &[buddy::t(art, 592.0, 689.0), buddy::t(art, 578.0, 689.0), buddy::t(art, 577.0, 707.0)])));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    let mut array: Vec<f64> = buddy::flip(art, lunar::CRACK.clone());
    array.reverse();
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = array.clone()[(i) as usize].clone();
            array[(i) as usize] = array.clone()[((i + 1)) as usize].clone();
            array[((i + 1)) as usize] = num;
            i += 2;
        }
    }
    dc.draw_geometry(Some(&(lunar::SHELL.clone())), Some(&(cat::line(lunar::SHELL.clone(), 0.8))), &(wolf::poly(true, &(lunar::map({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, array.clone(), true)))));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, lunar::SHELL_EDGE.clone(), 6.0))), &(wolf::poly(false, &(lunar::map({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, array.clone(), false)))));
    if (art.sin < -(0.2)) {
        { let _ha366 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; let _ha367 = buddy::ink_fn(art, lunar::DEEP_TEAL.clone(), 7.0); buddy::write(art, dc, _ha366, "LUNAR".to_string(), 510.0, 820.0, 36.0, _ha367) };
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    dc.draw_geometry(Some(&(lunar::YELLOW.clone())), None, &(buddy::shoe(art, at.clone(), sole, 4.2)));
    if ((art.sin > 0.1) && (sole < 0.5)) {
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                let mut point: Point = at.clone()((((i) as f64) * 2.6), 7.0);
                dc.draw_line(&(cat::line(lunar::LIP.clone(), 0.9)), cat::p(point.x, (point.y + 0.5)), cat::p(point.x, (point.y - 2.6)));
                i += 2;
            }
        }
    }
}

