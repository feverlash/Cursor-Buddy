#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static RAY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F4D7E6".to_string()));
pub static RAY_DEEP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E4ABCB".to_string()));
pub static RAY_INK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#D083AC".to_string()));
pub static BROWN: LazyLock<Brush> = LazyLock::new(|| wolf::b("#957256".to_string()));
pub static EYE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#503630".to_string()));
pub static BEIGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F0E0D4".to_string()));
pub static BLUSH: LazyLock<Brush> = LazyLock::new(|| buddy::rosy(((243) as u8), ((214) as u8), ((230) as u8)));
pub static BLUSH_DEEP: LazyLock<Brush> = LazyLock::new(|| buddy::rosy(((232) as u8), ((170) as u8), ((200) as u8)));

pub fn init(art: &mut Art) {
    art.shout = "TING TING!".to_string();
    buddy::measure(art, 0.128, 0.88, 499.0, 440.0, 958.0, 860.0);
    buddy::stand_square(art);
    art.head_room = 6.0;
    art.round = 26.4;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 210.0, 60.0, 219.0, 115.0, 246.0, 160.0, 292.0, 188.0, 350.0, 203.0, 420.0, 204.0, 490.0, 194.0, 540.0, 168.0, 590.0, 120.0, 624.0, 60.0, 640.0, 0.0, 643.0])));
    art.bump = 2.5;
    art.bump_y = 520.0;
    art.bump_r = 9.0;
    buddy::rings(art, &[860.0, 122.0, 800.0, 134.0, 740.0, 146.0, 690.0, 148.0, 630.0, 122.0]);
    buddy::legs(art, 63.0, 56.0, 58.0);
    buddy::arms(art, 368.0, 668.0, 262.0, 632.0, 50.0, 19.0);
    art.hand_x = 3.0;
    art.bd_skin = ting_ting::RAY.clone();
    { let _av = wolf::SNOW.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av };
}

pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    art.rise = (art.bd_go * ((13.0 + (5.0 * (((now * 4.5)) as f64).sin()))));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(0) as usize] = -(8.0);
        p[(4) as usize] = 9.0;
        p[(5) as usize] = -(58.0);
        p[(18) as usize] = -(4.0);
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((6 + (i * 2))) as usize] = (-(22.0) - (3.0 * ((i) as f64)));
                p[((7 + (i * 2))) as usize] = (-(10.0) + (3.0 * (((((now * 4.5) - 0.8) + ((i) as f64))) as f64).sin()));
                p[((10 + (i * 3))) as usize] = 8.0;
                p[((11 + (i * 3))) as usize] = (-(48.0) - (6.0 * (((now * 9.0)) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 36.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn add_behind(art: &mut Art) {
    let mut num: f64 = (-(1.1) * buddy::aside(art));
    let mut num2: f64 = (art.pose.clone()[(16) as usize].clone() * 0.13);
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i <= 12) {
            let mut num3: f64 = (-(2.0) + ((28.0 * ((i) as f64)) / 12.0));
            let mut num4: f64 = (((6.0 - (5.0 * ((((((i) as f64) / 12.0) * std::f64::consts::PI)) as f64).sin())) + (((9.0 - (7.0 * buddy::aside(art)))) * (((((i) as f64) / 12.0)) as f64).powf((2.0) as f64))) + (1.5 * ((((art.bd_clock * 3.0) - (((i) as f64) * 0.4))) as f64).sin()));
            list.push({ let _ha614 = ((art.bd_b.clone()[(0) as usize].clone() - 13.0) - (num3 * ((num) as f64).cos())); let _ha615 = ((-(3.0)) as f64).min(((art.bd_b.clone()[(1) as usize].clone() - num4)) as f64); cat::see(art, _ha614, _ha615, ((num3 * ((num) as f64).sin()) + ((num2 * num3) * 0.08)), 0.3) });
            { let _o = i; i += 1; _o };
        }
    }
    let mut depth: f64 = (wolf::near(art, (-(24.0) * ((num) as f64).cos()), (24.0 * ((num) as f64).sin())) - 2.0);
    wolf::add(art, depth, Some(ting_ting::RAY.clone()), None, &[buddy::rope(list.clone(), 3.6)]);
    { let _ha616 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, num5: i32| {
    if ((num5 % 3) == 0) {
        let mut geometry: Geometry = buddy::heart(buddy::flat_fn(), x, y, r, 0.2);
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
        dc.draw_geometry(Some(&(ting_ting::RAY_INK.clone())), None, &(geometry.clone()));
    } else {
        dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, cat::p(x, y), (r + 1.0), (r + 1.0));
        dc.draw_ellipse(Some(&((if (((num5 % 2) == 0)) { ting_ting::RAY_DEEP.clone() } else { ting_ting::RAY.clone() }))), None, cat::p(x, y), r, r);
        dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, cat::p((x - (r * 0.3)), (y - (r * 0.3))), (r * 0.35), (r * 0.35));
    }
    }) as TrailFn }; buddy::trail(art, 8, 4.6, _ha616) };
}

pub fn add_extras(art: &mut Art) {
    let mut num: f64 = (((art.bd_go * 0.45) * (((art.bd_clock * 9.0)) as f64).sin()) + (0.03 * (((art.bd_clock * 2.0)) as f64).sin()));
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut m: f64 = ((((if ((i == 0)) { 1 } else { (-(1)) }))) as f64);
            let mut num2: f64 = (499.0 - (m * 255.0));
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha617 = (num + (0.4 * ((-(0.3)) as f64).max((art.ear.clone()[(i) as usize].clone()) as f64))); buddy::side(art, num2, (499.0 - (m * 170.0)), 440.0, -(7.0), 0.55, _ha617) };
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((499.0 - (m * ((499.0 - x)))), y)}) };
            let mut wing: Vec<f64> = vec![325.0, 300.0, 325.0, 300.0, 297.0, 375.0, 272.0, 410.0, 235.0, 427.0, 203.0, 443.0, 186.0, 472.0, 188.0, 503.0, 212.0, 538.0, 248.0, 580.0, 248.0, 580.0, 300.0, 585.0, 345.0, 595.0, 345.0, 595.0];
            let mut flag: bool = ((((art.mid_x - num2)) * art.head_cos) > (0.3 * (((art.mid_x - num2)) as f64).abs()));
            { let _ha618 = (if ((flag && (art.head_sin < 0.75))) { 12.6 } else { 11.5 }); let _ha619 = Some({ let mut at = at.clone(); let mut wing = wing.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            let mut geometry: Geometry = buddy::shape(at.clone(), true, &[325.0, 290.0, 325.0, 290.0, 290.0, 365.0, 265.0, 404.0, 230.0, 420.0, 198.0, 436.0, 180.0, 470.0, 180.0, 495.0, 180.0, 495.0, 190.0, 462.0, 215.0, 446.0, 255.0, 438.0, 285.0, 420.0, 303.0, 400.0, 340.0, 330.0, 340.0, 330.0]);
            dc.push_clip(&(buddy::shape(at.clone(), true, &(wing.clone()))));
            dc.draw_geometry(Some(&(ting_ting::RAY_DEEP.clone())), None, &(geometry.clone()));
            dc.pop();
            }) as MoreFn }); wolf::add(art, _ha618, Some(ting_ting::RAY.clone()), _ha619, &[buddy::shape(at.clone(), true, &(wing.clone()))]) };
            wolf::blend(art);
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(ting_ting::RAY_DEEP.clone())), None, &({ let _ha620 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha620, 190.0, 420.0) }));
    dc.draw_geometry(Some(&(ting_ting::RAY.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[499.0, 238.0, 560.0, 250.0, 620.0, 288.0, 668.0, 345.0, 705.0, 420.0, 705.0, 420.0, 705.0, 660.0, 705.0, 660.0, 293.0, 660.0, 293.0, 660.0, 293.0, 420.0, 293.0, 420.0, 330.0, 345.0, 378.0, 288.0, 438.0, 250.0])));
    if buddy::shows(art, 499.0) {
        let mut pen: Pen = buddy::ink_fn(art, ting_ting::RAY_INK.clone(), 8.0);
        dc.draw_geometry(Some(&(ting_ting::BLUSH_DEEP.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 431.0, 281.0, 24.0, 22.0, 0.0)));
        dc.draw_geometry(Some(&(ting_ting::BLUSH_DEEP.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 567.0, 281.0, 24.0, 22.0, 0.0)));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[446.0, 273.0, 460.0, 266.0, 478.0, 264.0])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[522.0, 264.0, 540.0, 266.0, 554.0, 273.0])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[464.0, 284.0, 478.0, 290.0, 499.0, 285.0, 521.0, 290.0, 536.0, 284.0])));
    }
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (499.0 + (m * x)), y) }}) };
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        dc.draw_geometry(Some(&(ting_ting::BROWN.clone())), None, &(buddy::oval(at.clone(), 139.0, 378.0, 65.0, 70.0, 0.0)));
        dc.draw_geometry(Some(&(ting_ting::RAY_DEEP.clone())), None, &(buddy::oval(at.clone(), 150.0, 384.0, 38.0, 40.0, 0.0)));
    }
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[499.0, 309.0, 560.0, 315.0, 615.0, 338.0, 660.0, 378.0, 688.0, 430.0, 698.0, 485.0, 692.0, 530.0, 672.0, 575.0, 645.0, 604.0, 645.0, 604.0, 645.0, 670.0, 645.0, 670.0, 353.0, 670.0, 353.0, 670.0, 353.0, 604.0, 353.0, 604.0, 326.0, 575.0, 306.0, 530.0, 300.0, 485.0, 310.0, 430.0, 338.0, 378.0, 383.0, 338.0, 438.0, 315.0])));
    if buddy::shows(art, 499.0) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ting_ting::BROWN.clone(), 21.0))), &(wolf::poly(false, &[buddy::f(art, 499.0, 319.0), buddy::f(art, 499.0, 381.0)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ting_ting::BROWN.clone(), 20.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[470.0, 336.0, 484.0, 328.0, 499.0, 326.0, 514.0, 328.0, 528.0, 336.0])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ting_ting::BROWN.clone(), 20.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[470.0, 368.0, 484.0, 360.0, 499.0, 357.0, 514.0, 360.0, 528.0, 368.0])));
    }
    let mut array2: Vec<f64> = vec![-(1.0), 1.0];
    for m2 in array2.clone().iter().cloned() {
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = { let mut m2 = m2.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (499.0 + (m2 * x)), y) }}) };
        let mut func3: Rc<dyn Fn(f64, f64) -> Point> = func2.clone();
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ting_ting::BROWN.clone(), 20.0))), &(wolf::poly(false, &[func3.clone()(200.0, 505.0), func3.clone()(180.0, 504.0), func3.clone()(163.0, 502.0)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ting_ting::BROWN.clone(), 20.0))), &(wolf::poly(false, &[func3.clone()(196.0, 539.0), func3.clone()(180.0, 538.0), func3.clone()(163.0, 536.0)])));
        dc.draw_geometry(Some(&(ting_ting::BLUSH.clone())), None, &(buddy::oval(func3.clone(), 110.0, 528.0, 44.0, 40.0, 0.0)));
        if (buddy::shows(art, (499.0 + (m2 * 70.0))) && !(buddy::lid(art, dc, (499.0 + (m2 * 70.0)), 508.0, 20.0, ting_ting::EYE.clone(), 8.0))) {
            dc.draw_geometry(Some(&(ting_ting::EYE.clone())), None, &({ let _ha621 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha622 = ((499.0 + (m2 * 70.0)) + (art.look_x * 4.0)); let _ha623 = (506.0 + (art.look_y * 4.0)); buddy::oval(_ha621, _ha622, _ha623, 14.0, 21.0, 0.0) }));
        }
    }
    if buddy::shows(art, 499.0) {
        buddy::open_mouth(art, dc, 499.0, 536.0, 13.0);
        dc.draw_geometry(Some(&(ting_ting::RAY_DEEP.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 499.0, 511.0, 12.0, 8.0, 0.0)));
        dc.draw_line(&(buddy::ink_fn(art, ting_ting::RAY_DEEP.clone(), 9.0)), buddy::f(art, 499.0, 514.0), buddy::f(art, 499.0, 537.0));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(ting_ting::RAY_DEEP.clone())), None, &({ let _ha624 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha624, 190.0, 420.0) }));
    dc.draw_geometry(Some(&(ting_ting::RAY.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, true, &[499.0, 238.0, 560.0, 250.0, 620.0, 288.0, 668.0, 345.0, 705.0, 420.0, 705.0, 420.0, 705.0, 660.0, 705.0, 660.0, 293.0, 660.0, 293.0, 660.0, 293.0, 420.0, 293.0, 420.0, 330.0, 345.0, 378.0, 288.0, 438.0, 250.0])));
    if buddy::shows_back(art, 499.0) {
        { let _ha625 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha626 = buddy::ink_fn(art, ting_ting::RAY_INK.clone(), 11.0); buddy::write(art, dc, _ha625, "TING".to_string(), 502.0, 405.0, 62.0, _ha626) };
        { let _ha627 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha628 = buddy::ink_fn(art, ting_ting::RAY_INK.clone(), 11.0); buddy::write(art, dc, _ha627, "TING".to_string(), 502.0, 495.0, 62.0, _ha628) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(ting_ting::BEIGE.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[423.0, 630.0, 423.0, 630.0, 407.0, 685.0, 409.0, 730.0, 432.0, 768.0, 470.0, 784.0, 499.0, 786.0, 528.0, 784.0, 566.0, 768.0, 589.0, 730.0, 591.0, 685.0, 575.0, 630.0, 575.0, 630.0])));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[445.0, 709.0, 445.0, 709.0, 554.0, 709.0, 554.0, 709.0, 550.0, 732.0, 530.0, 754.0, 499.0, 760.0, 468.0, 754.0, 448.0, 732.0])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::t(&mut _sc, (499.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ting_ting::BROWN.clone(), 17.0))), &(wolf::poly(false, &[func2.clone()(149.0, 722.0), func2.clone()(138.0, 723.0), func2.clone()(121.0, 724.0)])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ting_ting::BROWN.clone(), 17.0))), &(wolf::poly(false, &[func2.clone()(147.0, 753.0), func2.clone()(136.0, 754.0), func2.clone()(121.0, 756.0)])));
    }
    if (art.sin > 0.0) {
        dc.draw_line(&(buddy::ink_fn(art, ting_ting::RAY.clone(), 6.0)), buddy::t(art, 499.0, 842.0), buddy::t(art, 499.0, 870.0));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(ting_ting::RAY.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, true, &[380.0, 600.0, 380.0, 600.0, 618.0, 600.0, 618.0, 600.0, 630.0, 700.0, 610.0, 780.0, 560.0, 820.0, 499.0, 838.0, 438.0, 820.0, 388.0, 780.0, 368.0, 700.0])));
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    dc.draw_geometry(Some(&(ting_ting::BROWN.clone())), None, &({ let _ha629 = art.hand_r; let _ha630 = (art.hand_r * 0.96); wolf::cone((hand + (way * 0.4)), _ha629, (hand - (way * 1.6)), _ha630) }));
    if (art.sin > 0.05) {
        let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
        dc.draw_ellipse(Some(&(ting_ting::RAY_DEEP.clone())), None, (hand - (way * 0.8)), 2.9, 3.0);
        {
            let mut i: i32 = -(1);
            while (i <= 1) {
                dc.draw_ellipse(Some(&(ting_ting::RAY_DEEP.clone())), None, ((hand + (way * ((3.9 - (0.9 * ((((i) as i32).abs()) as f64)))))) + (vector * ((((i) as f64) * 3.1)))), 1.1, 1.1);
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    if (art.sin > 0.1) {
        let mut point: Point = at.clone()(2.2, 6.5);
        let mut point2: Point = at.clone()(-(2.2), 6.5);
        dc.draw_line(&(cat::line(ting_ting::BROWN.clone(), 2.6)), cat::p(point.x, (point.y + 1.0)), cat::p(point.x, (point.y - 3.4)));
        dc.draw_line(&(cat::line(ting_ting::RAY_DEEP.clone(), 2.6)), cat::p(point2.x, (point2.y + 1.0)), cat::p(point2.x, (point2.y - 3.4)));
    }
}

