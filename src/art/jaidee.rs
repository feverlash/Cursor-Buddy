#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static PETAL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFC22E".to_string()));
pub static DISC: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F9963F".to_string()));
pub static LEAF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#35B44A".to_string()));
pub static VEIN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#1F6B3C".to_string()));
pub static BLUSH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F2C2DC".to_string()));
pub static RAY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F6E95E".to_string()));
pub static STRAW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#93D4DE".to_string()));
pub static DROP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8FD3EE".to_string()));

pub fn init(art: &mut Art) {
    art.jaidee_tips = vec![Point::default(); (2) as usize];
    art.jaidee_roots = vec![Point::default(); (2) as usize];
    art.jaidee_lengths = vec![0.0; (2) as usize];
    art.shout = "JAIDEE!".to_string();
    buddy::measure(art, 0.13, 0.98, 496.0, 595.0, 962.0, 795.0);
    buddy::stand_square(art);
    art.one_piece = true;
    art.all_head = true;
    art.head_room = 15.0;
    art.round = 31.3;
    art.deep = 0.7;
    art.head_low = 29.0;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 409.0, 0.0, 409.0, 37.0, 390.0, 73.0, 384.0, 131.0, 400.0, 167.0, 443.0, 180.0, 497.0, 180.0, 497.0, 217.0, 523.0, 240.0, 563.0, 241.0, 615.0, 217.0, 663.0, 180.0, 695.0, 180.0, 695.0, 167.0, 743.0, 131.0, 790.0, 73.0, 808.0, 31.0, 798.0, 0.0, 782.0, 0.0, 782.0])));
    buddy::rings(art, &[795.0, 40.0, 780.0, 75.0, 750.0, 100.0, 700.0, 110.0]);
    buddy::legs(art, 66.0, 44.0, 45.0);
    buddy::arms(art, 338.0, 612.0, 205.0, 655.0, 26.0, 22.0);
    art.hand_x = 5.0;
    { let _av = jaidee::PETAL.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    { let _av = jaidee::LEAF.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av };
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(19) as usize] += (5.0 * ((art.bd_stride) as f64).sin());
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num: f64 = (art.bd_stride + (((i) as f64) * std::f64::consts::PI));
                p[((6 + (i * 2))) as usize] = ((11.0 * ((num) as f64).cos()) + 3.0);
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((-(13.0) * ((num) as f64).sin())) as f64);
                p[((10 + (i * 3))) as usize] = 2.0;
                p[((11 + (i * 3))) as usize] = (-(46.0) - (13.0 * (((art.bd_stride * 2.0)) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 40.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn sun(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut x: f64, mut y: f64, mut r: f64) -> Geometry {
    return buddy::star(at.clone(), x, y, r, 0.62, 9);
}

pub fn add_behind(art: &mut Art) {
    { let _ha280 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = ((if (((i % 3) == 0)) { jaidee::sun(buddy::flat_fn(), x, y, (r * 1.2)) } else { ((if (((i % 3) == 1)) { buddy::shape(buddy::flat_fn(), true, &[x, (y - (r * 1.1)), x, (y - (r * 1.1)), (x + (r * 0.7)), (y + (r * 0.2)), x, (y + (r * 0.8)), (x - (r * 0.7)), (y + (r * 0.2))]) } else { buddy::oval(buddy::flat_fn(), x, y, (r * 0.6), r, 0.6) })) }));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 3) == 0)) { jaidee::RAY.clone() } else { ((if (((i % 3) == 1)) { jaidee::DROP.clone() } else { jaidee::PETAL.clone() })) }))), None, &(geometry.clone()));
    if ((i % 3) == 0) {
        dc.draw_ellipse(Some(&(jaidee::DISC.clone())), None, cat::p(x, y), (r * 0.5), (r * 0.5));
    }
    }) as TrailFn }; buddy::trail(art, 9, 5.4, _ha280) };
}

pub fn add_extras(art: &mut Art) {
    let mut swing: f64 = (((0.07 * (((art.bd_clock * 2.1)) as f64).sin()) + ((0.25 * art.bd_go) * (((art.bd_stride * 2.0)) as f64).sin())) + (0.35 * art.ear.clone()[(0) as usize].clone()));
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, 338.0, 372.0, 420.0, 0.0, 0.8, swing);
    wolf::add(art, -(0.9), Some(jaidee::STRAW.clone()), None, &[wolf::poly(true, &[at.clone()(368.0, 425.0), at.clone()(382.0, 418.0), at.clone()(346.0, 352.0), at.clone()(332.0, 359.0)])]);
    { let _ha281 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.draw_geometry(Some(&(jaidee::DISC.clone())), None, &(buddy::oval(at.clone(), 329.0, 337.0, 21.0, 20.0, 0.0)));
    if (_art.head_sin > 0.0) {
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 324.0, 335.0, 3.0, 3.0, 0.0)));
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 331.0, 331.0, 3.0, 3.0, 0.0)));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, buddy::COAL.clone(), 5.0))), &(buddy::shape(at.clone(), false, &[321.0, 344.0, 330.0, 347.0, 338.0, 341.0, 340.0, 331.0])));
    }
    }) as MoreFn }); wolf::add(art, -(0.8), Some(jaidee::RAY.clone()), _ha281, &[jaidee::sun(at.clone(), 329.0, 337.0, 55.0)]) };
}

pub fn sleeve(art: &mut Art, mut shoulder: Point, mut hand: Point, mut way: Vector, mut arm: Vec<Point>) -> Geometry {
    let mut over: Vector = Vector::default();
    over = Vector::new((0.0 - way.y), way.x);
    let mut l: f64 = ((15.0) as f64).max((((hand - shoulder)).length()) as f64);
    let mut num: i32 = ({ let _o = art.jaidee_leaves; art.jaidee_leaves += 1; _o } % 2);
    art.jaidee_tips[(num) as usize] = hand;
    let _ri282 = (num) as usize;
    art.jaidee_roots[_ri282] = shoulder;
    art.jaidee_lengths[(num) as usize] = l;
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut shoulder = shoulder.clone(); let mut way = way.clone(); let mut over = over.clone(); let mut l = l.clone(); Rc::new(move |u: f64, v: f64| {
    let mut point: Point = ((shoulder + (way * ((u * l)))) + (over * v));
    return cat::p(point.x, ((point.y) as f64).min((0.0) as f64));
    }) };
    return buddy::shape(at.clone(), true, &[-(0.05), 0.0, 0.12, 5.0, 0.4, 6.4, 0.75, 4.4, 1.08, 0.0, 1.08, 0.0, 0.75, -(3.4), 0.4, -(5.6), 0.12, -(4.6)]);
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    let mut num: i32 = ((if (!(((hand == art.jaidee_tips.clone()[(0) as usize].clone())))) { 1 } else { 0 }));
    dc.draw_geometry(None, Some(&(cat::line(jaidee::VEIN.clone(), 0.9))), &(wolf::bent(false, &[(art.jaidee_roots.clone()[(num) as usize].clone() + (way * ((art.jaidee_lengths.clone()[(num) as usize].clone() * 0.85)))), ((art.jaidee_roots.clone()[(num) as usize].clone() + (way * ((art.jaidee_lengths.clone()[(num) as usize].clone() * 0.5)))) + (vector * 1.0)), ((art.jaidee_roots.clone()[(num) as usize].clone() + (way * ((art.jaidee_lengths.clone()[(num) as usize].clone() * 0.08)))) + (vector * 0.6))])));
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(jaidee::DISC.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[496.0, 468.0, 560.0, 477.0, 610.0, 505.0, 637.0, 545.0, 643.0, 590.0, 636.0, 645.0, 606.0, 688.0, 560.0, 712.0, 496.0, 720.0, 432.0, 712.0, 386.0, 688.0, 356.0, 645.0, 349.0, 590.0, 355.0, 545.0, 382.0, 505.0, 432.0, 477.0])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for num in array.clone().iter().cloned() {
        dc.draw_geometry(Some(&(jaidee::BLUSH.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (497.0 + (num * 83.0)), 603.0, 20.0, 20.0, 0.0)));
        let mut num2: f64 = (497.0 + (num * 27.0));
        if (buddy::shows(art, num2) && !(buddy::lid(art, dc, num2, 569.0, 13.0, buddy::COAL.clone(), 7.0))) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha283 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha284 = (num2 + (art.look_x * 3.0)); let _ha285 = (569.0 + (art.look_y * 3.0)); buddy::oval(_ha283, _ha284, _ha285, 11.0, 11.0, 0.0) }));
        }
        if buddy::shows(art, (497.0 + (num * 50.0))) {
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 10.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[(497.0 + (num * 57.0)), 586.0, (497.0 + (num * 43.0)), 593.0, (497.0 + (num * 39.0)), 603.0, (497.0 + (num * 43.0)), 614.0, (497.0 + (num * 58.0)), 620.0])));
        }
    }
    if buddy::shows(art, 497.0) {
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 497.0, 584.0, 7.0, 5.0, 0.0)));
        buddy::open_mouth(art, dc, 497.0, 606.0, 24.0);
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 9.0)), buddy::f(art, 460.0, 603.0), buddy::f(art, 535.0, 602.0));
    }
    let mut pen: Pen = buddy::ink_fn(art, jaidee::LEAF.clone(), 8.0);
    dc.draw_geometry(Some(&(jaidee::LEAF.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 578.0, 728.0, 6.0, 6.0, 0.0)));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[575.0, 753.0, 588.0, 742.0, 592.0, 758.0, 604.0, 772.0, 592.0, 775.0, 590.0, 762.0, 606.0, 748.0, 600.0, 737.0, 616.0, 731.0, 625.0, 745.0, 620.0, 762.0, 612.0, 762.0])));
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 496.0) {
        { let _ha286 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha287 = buddy::ink_fn(art, jaidee::LEAF.clone(), 11.0); buddy::write(art, dc, _ha286, "JAIDEE".to_string(), 500.0, 595.0, 52.0, _ha287) };
    }
}

pub fn leg_shape(art: &mut Art, mut leg: Geometry, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) -> Geometry {
    return buddy::toe_out(art, leg.clone(), at.clone(), side, sole, 6.4, 3.6);
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    let mut point: Point = at.clone()(0.0, (art.foot_r * 0.75));
    let mut array: Vec<Vec<f64>> = vec![vec![3.0, -(3.0), 1.9], vec![-(4.0), -(6.0), 1.8], vec![1.5, -(12.0), 1.9], vec![-(4.0), -(17.0), 1.7]];
    for array2 in array.clone().iter().cloned() {
        dc.draw_ellipse(Some(&(jaidee::VEIN.clone())), None, cat::p((point.x - (((side) as f64) * array2.clone()[(0) as usize].clone())), (point.y + (array2.clone()[(1) as usize].clone() * ((1.0 - (0.4 * sole)))))), array2.clone()[(2) as usize].clone(), array2.clone()[(2) as usize].clone());
    }
}

