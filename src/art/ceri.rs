#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static SUNNY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFDC42".to_string()));
pub static STITCH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFF09A".to_string()));
pub static PLUM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A05CA6".to_string()));
pub static PLUM_EDGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#7C4486".to_string()));
pub static GRAPE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#48204C".to_string()));
pub static JELLY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8A5FAA".to_string()));
pub static JELLY_EDGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#56358A".to_string()));
pub static AMBER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F2BE2C".to_string()));
pub static ROSE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E05A6B".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "CERI!".to_string();
    buddy::measure(art, 0.116, 0.97, 468.0, 480.0, 955.0, 900.0);
    buddy::stand_square(art);
    art.head_room = 6.0;
    art.two_sided = true;
    art.round = 33.0;
    art.deep = 0.76;
    let mut array: Vec<f64> = vec![520.0, 227.0, 562.0, 238.0, 587.0, 270.0, 599.0, 308.0, 601.0, 344.0, 601.0, 344.0, 647.0, 347.0, 700.0, 358.0, 753.0, 393.0, 784.0, 440.0, 780.0, 490.0, 747.0, 527.0, 691.0, 553.0, 691.0, 553.0, 713.0, 577.0, 721.0, 617.0, 707.0, 653.0, 653.0, 687.0, 600.0, 695.0, 540.0, 685.0, 500.0, 671.0, 460.0, 663.0, 420.0, 659.0, 373.0, 677.0, 320.0, 687.0, 253.0, 670.0, 223.0, 623.0, 223.0, 580.0, 249.0, 528.0, 249.0, 528.0, 198.0, 498.0, 173.0, 430.0, 193.0, 377.0, 253.0, 342.0, 337.0, 338.0, 337.0, 338.0, 387.0, 290.0, 453.0, 243.0];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            array[(i) as usize] -= 468.0;
            i += 2;
        }
    }
    art.bd_outline = buddy::smooth(true, &(array.clone()));
    buddy::rings(art, &[900.0, 113.0, 860.0, 129.0, 812.0, 134.0, 770.0, 114.0, 735.0, 100.0, 690.0, 96.0, 655.0, 86.0]);
    buddy::legs(art, 66.0, 37.0, 38.0);
    buddy::arms(art, 382.0, 708.0, 296.0, 786.0, 35.0, 17.0);
    { let _av = ceri::SUNNY.clone(); art.leg_brush = _av.clone(); art.bd_skin = _av };
    { let _av = wolf::SNOW.clone(); art.arm_brush = _av.clone(); art.body_brush = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = ((art.bd_go * 9.0) * (((((phase * 0.5)) as f64).sin()) as f64).abs());
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        let mut num: f64 = (((((art.bd_stride * 0.5)) as f64).sin()) as f64).abs();
        p[(19) as usize] += (7.0 * (((art.bd_stride * 0.5)) as f64).sin());
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num2: f64 = ((if ((i == 0)) { 1.0 } else { (-(1.0)) }));
                p[((6 + (i * 2))) as usize] = ((num2 * 13.0) * num);
                p[((7 + (i * 2))) as usize] = (-(3.0) * num);
                p[((10 + (i * 3))) as usize] = (6.0 + ((7.0 * num2) * num));
                p[((11 + (i * 3))) as usize] = (-(24.0) - (12.0 * num));
                p[((12 + (i * 3))) as usize] = (30.0 + (6.0 * num));
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn daisy(dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut x: f64, mut y: f64, mut r: f64) {
    {
        let mut i: i32 = 0;
        while (i < 8) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 4.0);
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval(at.clone(), (x + ((0.68 * r) * ((num) as f64).sin())), (y - ((0.68 * r) * ((num) as f64).cos())), (0.23 * r), (0.36 * r), num)));
            { let _o = i; i += 1; _o };
        }
    }
    dc.draw_geometry(Some(&(ceri::SUNNY.clone())), None, &(buddy::oval(at.clone(), x, y, (0.36 * r), (0.36 * r), 0.0)));
}

pub fn twinkle(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut x: f64, mut y: f64, mut r: f64) {
    let mut pen: Pen = buddy::ink_fn(art, ceri::STITCH.clone(), 4.0);
    {
        let mut i: i32 = 0;
        while (i < 4) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 4.0);
            let mut num2: f64 = ((if (((i % 2) == 0)) { r } else { ((r * 0.75)) }));
            dc.draw_line(&(pen.clone()), at.clone()((x - (num2 * ((num) as f64).sin())), (y - (num2 * ((num) as f64).cos()))), at.clone()((x + (num2 * ((num) as f64).sin())), (y + (num2 * ((num) as f64).cos()))));
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn add_behind(art: &mut Art) {
    { let _ha185 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    if ((i % 3) == 0) {
        dc.draw_ellipse(Some(&(wolf::SNOW.clone())), Some(&(cat::line(ceri::AMBER.clone(), 0.8))), cat::p(x, y), (r * 1.05), (r * 1.05));
        ceri::daisy(dc, buddy::flat_fn(), x, y, r);
    } else {
        let mut geometry: Geometry = ((if (((i % 3) == 1)) { buddy::star(buddy::flat_fn(), x, y, (r * 1.2), 0.36, 4) } else { buddy::star(buddy::flat_fn(), x, y, r, 0.58, 5) }));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
        dc.draw_geometry(Some(&((if (((i % 3) == 1)) { ceri::AMBER.clone() } else { ceri::PLUM.clone() }))), None, &(geometry.clone()));
    }
    }) as TrailFn }; buddy::trail(art, 9, 5.0, _ha185) };
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha186 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; ceri::twinkle(art, dc, _ha186, 276.0, 424.0, 32.0) };
    { let _ha187 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; ceri::twinkle(art, dc, _ha187, 657.0, 625.0, 24.0) };
    let mut pen: Pen = buddy::ink_fn(art, ceri::STITCH.clone(), 4.0);
    pen.dash = Some((vec![2.0, 2.4], 0.0));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[590.0, 388.0, 597.0, 370.0, 625.0, 366.0, 660.0, 375.0, 692.0, 392.0, 702.0, 412.0, 690.0, 427.0, 672.0, 423.0, 650.0, 410.0, 610.0, 409.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 737.0, 443.0, 29.0, 29.0, 0.0)));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for num in array.clone().iter().cloned() {
        let mut num2: f64 = (468.5 + (num * 68.0));
        ceri::daisy(dc, { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (469.0 + (num * 147.0)), 548.0, 34.0);
        if (buddy::shows(art, num2) && !(buddy::lid(art, dc, num2, 482.0, 40.0, ceri::GRAPE.clone(), 12.0))) {
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, num2, 476.0, 54.0, 63.0, 0.0)));
            dc.draw_geometry(Some(&(ceri::GRAPE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, num2, 476.0, 43.0, 53.0, 0.0)));
            dc.draw_geometry(Some(&(ceri::STITCH.clone())), None, &({ let _ha188 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha189 = ((num2 - 8.0) + (art.look_x * 7.0)); let _ha190 = (457.0 + (art.look_y * 6.0)); buddy::star(_ha188, _ha189, _ha190, 23.0, 0.34, 4) }));
            if (num > 0.0) {
                { let _ha191 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha192 = ((num2 + 20.0) + (art.look_x * 5.0)); ceri::twinkle(art, dc, _ha191, _ha192, 498.0, 10.0) };
            }
        }
    }
    if buddy::shows(art, 469.0) {
        dc.draw_geometry(Some(&(ceri::PLUM.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 469.0, 506.0, 8.0, 8.0, 0.0)));
        let mut k: f64 = ((1.0 + (0.45 * art.mouth)) - ((if ((art.closed && !(art.happy))) { 0.55 } else { 0.0 })));
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut k = k.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, x, (526.0 + (((y - 526.0)) * k))) }}) };
        dc.draw_geometry(Some(&(ceri::ROSE.clone())), None, &(buddy::shape(at.clone(), true, &[446.0, 532.0, 451.0, 526.0, 469.0, 527.0, 487.0, 526.0, 493.0, 532.0, 489.0, 552.0, 480.0, 567.0, 469.0, 571.0, 457.0, 567.0, 449.0, 552.0])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha193 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; ceri::twinkle(art, dc, _ha193, 320.0, 420.0, 28.0) };
    { let _ha194 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; ceri::twinkle(art, dc, _ha194, 640.0, 560.0, 24.0) };
    if buddy::shows_back(art, 468.0) {
        { let _ha195 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha196 = buddy::ink_fn(art, ceri::PLUM.clone(), 14.0); buddy::write(art, dc, _ha195, "CERI".to_string(), 474.0, 470.0, 74.0, _ha196) };
    }
}

pub fn dungarees(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    dc.draw_geometry(Some(&(ceri::PLUM.clone())), None, &(buddy::cover(art, at.clone(), 748.0, 908.0)));
    let mut pen: Pen = buddy::ink_fn(art, ceri::JELLY_EDGE.clone(), 4.0);
    let mut array: Vec<Vec<f64>> = vec![vec![437.0, 815.0, -(0.2), 1.0], vec![575.0, 812.0, 0.5, 1.0]];
    for array2 in array.clone().iter().cloned() {
        {
            let mut j: i32 = 0;
            while (j < 4) {
                dc.draw_geometry((if ((j == 0)) { Some(ceri::JELLY.clone()) } else { None }).as_ref(), Some(&(pen.clone())), &(buddy::oval(at.clone(), array2.clone()[(0) as usize].clone(), array2.clone()[(1) as usize].clone(), (41.0 - (((j) as f64) * 12.0)), 30.0, array2.clone()[(2) as usize].clone())));
                { let _o = j; j += 1; _o };
            }
        }
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval(at.clone(), (array2.clone()[(0) as usize].clone() + 6.0), (array2.clone()[(1) as usize].clone() - 12.0), 4.0, 8.0, -(0.5))));
    }
    dc.draw_geometry(Some(&(ceri::JELLY.clone())), Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 3.0))), &(buddy::oval(at.clone(), 499.0, 771.0, 16.0, 16.0, 0.0)));
    dc.draw_geometry(Some(&(ceri::JELLY.clone())), Some(&(pen.clone())), &(buddy::oval(at.clone(), 345.0, 824.0, 18.0, 20.0, 0.0)));
    dc.draw_geometry(Some(&(ceri::JELLY.clone())), None, &(buddy::star(at.clone(), 422.0, 890.0, 20.0, 0.6, 5)));
    dc.draw_geometry(Some(&(ceri::JELLY.clone())), None, &(buddy::star(at.clone(), 550.0, 892.0, 17.0, 0.6, 5)));
    ceri::twinkle(art, dc, at.clone(), 504.0, 867.0, 18.0);
    dc.draw_line(&(buddy::ink_fn(art, ceri::PLUM_EDGE.clone(), 5.0)), at.clone()(465.0, 868.0), at.clone()(465.0, 905.0));
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha197 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; ceri::dungarees(art, dc, _ha197) };
    if (art.sin > 0.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ceri::PLUM.clone(), 4.0))), &(wolf::poly(true, &[buddy::t(art, 449.0, 709.0), buddy::t(art, 494.0, 707.0), buddy::t(art, 456.0, 728.0), buddy::t(art, 474.0, 698.0), buddy::t(art, 482.0, 728.0)])));
    }
    let mut array: Vec<f64> = vec![400.0, 536.0];
    for num in array.clone().iter().cloned() {
        dc.draw_geometry(Some(&(ceri::PLUM.clone())), Some(&(buddy::ink_fn(art, ceri::PLUM_EDGE.clone(), 4.0))), &(wolf::poly(true, &[buddy::t(art, (num - 16.0), 640.0), buddy::t(art, (num + 16.0), 640.0), buddy::t(art, (num + 16.0), 775.0), buddy::t(art, (num - 16.0), 775.0)])));
        let mut geometry: Geometry = buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, num, 742.0, 23.0, 16.0, 0.0);
        dc.draw_geometry(Some(&(ceri::SUNNY.clone())), Some(&(buddy::ink_fn(art, ceri::AMBER.clone(), 4.0))), &(geometry.clone()));
        dc.draw_line(&(buddy::ink_fn(art, ceri::AMBER.clone(), 4.0)), buddy::t(art, (num - 7.0), 730.0), buddy::t(art, (num - 9.0), 754.0));
        dc.draw_line(&(buddy::ink_fn(art, ceri::AMBER.clone(), 4.0)), buddy::t(art, (num + 7.0), 730.0), buddy::t(art, (num + 9.0), 754.0));
    }
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ceri::GRAPE.clone(), 8.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[397.0, 760.0, 385.0, 795.0, 362.0, 830.0, 338.0, 853.0, 324.0, 850.0, 332.0, 834.0])));
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha198 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; ceri::dungarees(art, dc, _ha198) };
    dc.draw_line(&(buddy::ink_fn(art, ceri::PLUM.clone(), 32.0)), buddy::tb(art, 400.0, 640.0), buddy::tb(art, 430.0, 760.0));
    dc.draw_line(&(buddy::ink_fn(art, ceri::PLUM.clone(), 32.0)), buddy::tb(art, 536.0, 640.0), buddy::tb(art, 506.0, 760.0));
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    dc.draw_geometry(Some(&(ceri::SUNNY.clone())), None, &({ let _ha199 = (art.hand_r * 0.98); let _ha200 = (art.hand_r * 0.98); wolf::cone((hand + (way * 0.5)), _ha199, (hand + (way * 0.1)), _ha200) }));
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(art.colours.clone().detail, 0.7))), &(wolf::poly(true, &[((hand - (way * 1.0)) + (vector * ((art.hand_r + 0.6)))), ((hand - (way * 1.0)) - (vector * ((art.hand_r + 0.6)))), ((hand - (way * 5.0)) - (vector * ((art.hand_r - 0.2)))), ((hand - (way * 5.0)) + (vector * ((art.hand_r - 0.2))))])));
}

