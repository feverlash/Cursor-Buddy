#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EF3A47".to_string()));
pub static PEACH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F7A482".to_string()));
pub static YELLOW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F8EF55".to_string()));
pub static TOMATO: LazyLock<Brush> = LazyLock::new(|| wolf::b("#B72A38".to_string()));
pub static LEAF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#69B244".to_string()));
pub static LICK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E8A9CB".to_string()));
pub static TIP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFE3D3".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "TOMAFOX!".to_string();
    buddy::measure(art, 0.124, 0.99, 499.0, 575.0, 968.0, 890.0);
    buddy::stand_square(art);
    art.head_room = 14.0;
    art.blend_head = true;
    art.round = 38.5;
    art.deep = 0.76;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 396.0, 90.0, 398.0, 150.0, 405.0, 200.0, 428.0, 250.0, 470.0, 288.0, 528.0, 306.0, 590.0, 298.0, 645.0, 268.0, 692.0, 215.0, 724.0, 140.0, 744.0, 60.0, 751.0, 0.0, 752.0])));
    art.bump = 2.5;
    art.bump_y = 610.0;
    art.bump_r = 12.0;
    buddy::rings(art, &[890.0, 190.0, 870.0, 183.0, 810.0, 160.0, 750.0, 138.0]);
    buddy::legs(art, 58.0, 38.0, 40.0);
    buddy::arms(art, 368.0, 772.0, 262.0, 810.0, 29.0, 18.0);
    art.hand_x = 2.0;
    { let _av = tomafox::RED.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    { let _av = tomafox::PEACH.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av };
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(4) as usize] = 10.0;
        p[(5) as usize] = (-(58.0) + (3.0 * ((((art.bd_stride) as f64).sin()) as f64).abs()));
        p[(18) as usize] = 4.0;
        {
            let mut i: i32 = 0;
            while (i < 2) {
                let mut num: f64 = (art.bd_stride + (((i) as f64) * std::f64::consts::PI));
                p[((6 + (i * 2))) as usize] = (13.0 * ((num) as f64).cos());
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((-(9.0) * ((num) as f64).sin())) as f64);
                p[((10 + (i * 3))) as usize] = 27.0;
                p[((11 + (i * 3))) as usize] = (-(36.0) - (7.0 * ((num) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 17.0;
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn add_behind(art: &mut Art) {
    let mut turn: f64 = (-(0.8) * buddy::aside(art));
    let mut wag: f64 = (art.pose.clone()[(16) as usize].clone() * 0.13);
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut turn = turn.clone(); let mut wag = wag.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.bd_b.clone()[(0) as usize].clone() - 13.0) - (u * ((turn) as f64).cos())), ((-(4.0)) as f64).min(((_snap.bd_b.clone()[(1) as usize].clone() - v)) as f64), ((u * ((turn) as f64).sin()) + ((wag * u) * 0.1)), 0.3) }}) };
    let mut depth: f64 = (wolf::near(art, (-(24.0) * ((turn) as f64).cos()), (24.0 * ((turn) as f64).sin())) - 2.0);
    { let _ha631 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.draw_geometry(Some(&(tomafox::TIP.clone())), None, &(wolf::cone(at.clone()(19.5, 13.5), 3.2, at.clone()(24.0, 19.0), 1.0)));
    }) as MoreFn }); wolf::add(art, depth, Some(tomafox::PEACH.clone()), _ha631, &[wolf::cone(at.clone()(-(2.0), 2.0), 2.4, at.clone()(14.0, 7.0), 4.6), wolf::cone(at.clone()(14.0, 7.0), 4.6, at.clone()(24.0, 19.0), 1.0)]) };
    { let _ha632 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = buddy::oval(buddy::flat_fn(), x, y, r, (r * 0.86), 0.0);
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 2) == 0)) { tomafox::RED.clone() } else { tomafox::TOMATO.clone() }))), None, &(geometry.clone()));
    dc.draw_geometry(Some(&(tomafox::LEAF.clone())), None, &(buddy::star(buddy::flat_fn(), x, (y - (r * 0.7)), (r * 0.6), 0.4, 5)));
    }) as TrailFn }; buddy::trail(art, 7, 5.0, _ha632) };
}

pub fn calyx(art: &mut Art) -> Geometry {
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, 499.0, 499.0, 340.0, 0.0, 0.75, 0.0);
    return wolf::group(&[buddy::shape(at.clone(), true, &[421.0, 319.0, 421.0, 319.0, 460.0, 304.0, 499.0, 299.0, 540.0, 303.0, 573.0, 313.0, 573.0, 313.0, 545.0, 318.0, 545.0, 318.0, 559.0, 341.0, 559.0, 341.0, 535.0, 334.0, 512.0, 321.0, 512.0, 321.0, 512.0, 344.0, 505.0, 349.0, 485.0, 325.0, 485.0, 325.0, 468.0, 334.0, 450.0, 348.0, 450.0, 348.0, 454.0, 332.0, 463.0, 319.0, 463.0, 319.0]), buddy::shape(at.clone(), true, &[484.0, 274.0, 484.0, 274.0, 501.0, 270.0, 501.0, 270.0, 499.0, 303.0, 499.0, 303.0, 487.0, 303.0, 487.0, 303.0])]);
}

pub fn add_extras(art: &mut Art) {
    let mut num: f64 = (5.0 * ((0.0) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64));
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, 499.0, 499.0, 400.0, 0.0, 0.94, 0.0);
    wolf::add(art, 12.3, Some(tomafox::TOMATO.clone()), None, &[buddy::shape(at.clone(), true, &[499.0, 303.0, 545.0, 308.0, 575.0, 328.0, 589.0, 365.0, 575.0, 400.0, 540.0, 420.0, 499.0, 424.0, 455.0, 422.0, 424.0, 402.0, 409.0, 368.0, 420.0, 332.0, 455.0, 308.0])]);
    let mut geometry: Geometry = tomafox::calyx(art);
    geometry = geometry.with_transform(Transform::Translate(0.0, (0.0 - num)));
    wolf::add(art, 12.4, Some(tomafox::LEAF.clone()), None, &[geometry.clone()]);
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut m: f64 = ((((if ((i == 0)) { 1 } else { (-(1)) }))) as f64);
            let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha633 = (0.4 * art.ear.clone()[(i) as usize].clone()); buddy::side(art, (499.0 - (m * 140.0)), (499.0 - (m * 140.0)), 450.0, 21.0, 0.5, _ha633) };
            let mut at2: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut side = side.clone(); Rc::new(move |x: f64, y: f64| {side.clone()((499.0 - (m * ((499.0 - x)))), y)}) };
            { let _ha634 = (if ((art.head_sin < 0.0)) { 11.8 } else { ((if (((((art.mid_x - ((499.0 - (m * 140.0))))) * art.head_cos) > 0.0)) { 12.5 } else { 12.2 })) }); let _ha635 = Some({ let mut at2 = at2.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            if (_art.head_sin > 0.15) {
                dc.draw_geometry(Some(&(tomafox::YELLOW.clone())), None, &(wolf::poly(true, &[at2.clone()(352.0, 389.0), at2.clone()(384.0, 453.0), at2.clone()(334.0, 453.0)])));
            }
            }) as MoreFn }); wolf::add(art, _ha634, Some(tomafox::PEACH.clone()), _ha635, &[buddy::shape(at2.clone(), true, &[349.0, 326.0, 349.0, 326.0, 375.0, 378.0, 420.0, 453.0, 420.0, 453.0, 420.0, 468.0, 420.0, 468.0, 304.0, 468.0, 304.0, 468.0, 299.0, 455.0, 299.0, 455.0, 325.0, 392.0])]) };
            wolf::blend(art);
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(tomafox::PEACH.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[422.0, 455.0, 422.0, 455.0, 499.0, 457.0, 577.0, 455.0, 577.0, 455.0, 702.0, 457.0, 702.0, 457.0, 740.0, 490.0, 765.0, 540.0, 772.0, 585.0, 760.0, 640.0, 725.0, 684.0, 665.0, 710.0, 585.0, 721.0, 499.0, 723.0, 413.0, 721.0, 333.0, 710.0, 273.0, 684.0, 238.0, 640.0, 226.0, 585.0, 233.0, 540.0, 258.0, 490.0, 297.0, 457.0, 297.0, 457.0])));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (499.0 + (m * x)), y) }}) };
        let mut at: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, (499.0 + (m * 80.0))) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 39.0, 517.0, 17.0, 12.0, -(0.75))));
            if !(buddy::lid(art, dc, (499.0 + (m * 82.0)), 553.0, 50.0, buddy::COAL.clone(), 12.0)) {
                let mut geometry: Geometry = buddy::shape(at.clone(), true, &[149.0, 522.0, 149.0, 522.0, 17.0, 548.0, 17.0, 548.0, 45.0, 575.0, 80.0, 587.0, 115.0, 578.0, 140.0, 550.0]);
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(geometry.clone()));
                dc.push_clip(&(geometry.clone()));
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), (84.0 + ((m * art.look_x) * 14.0)), 560.0, 11.0, 26.0, 0.0)));
                dc.pop();
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 11.0))), &(geometry.clone()));
            }
        }
    }
    if buddy::shows(art, 499.0) {
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 498.0, 594.0, 8.0, 8.0, 0.0)));
        let mut open: f64 = (1.0 + (0.25 * art.mouth));
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = { let mut open = open.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, x, (612.0 + (((y - 612.0)) * open))) }}) };
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::shape(func2.clone(), true, &[390.0, 612.0, 390.0, 612.0, 440.0, 621.0, 495.0, 613.0, 555.0, 622.0, 610.0, 614.0, 610.0, 614.0, 603.0, 632.0, 570.0, 670.0, 535.0, 687.0, 499.0, 693.0, 463.0, 687.0, 430.0, 672.0, 397.0, 635.0])));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 15.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[378.0, 599.0, 397.0, 614.0, 440.0, 622.0, 495.0, 615.0, 555.0, 623.0, 603.0, 616.0, 632.0, 600.0])));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[func2.clone()(435.0, 636.0), func2.clone()(458.0, 636.0), func2.clone()(447.0, 665.0)])));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(wolf::poly(true, &[func2.clone()(540.0, 637.0), func2.clone()(560.0, 638.0), func2.clone()(551.0, 664.0)])));
        dc.draw_geometry(Some(&(tomafox::LICK.clone())), None, &(buddy::shape(func2.clone(), true, &[459.0, 672.0, 459.0, 672.0, 476.0, 656.0, 500.0, 651.0, 526.0, 656.0, 543.0, 671.0, 543.0, 671.0, 500.0, 682.0])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if buddy::shows_back(art, 499.0) {
        { let _ha636 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha637 = buddy::ink_fn(art, tomafox::YELLOW.clone(), 9.0); buddy::write(art, dc, _ha636, "TOMAFOX".to_string(), 503.0, 575.0, 56.0, _ha637) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    let mut pen: Pen = buddy::ink_fn(art, tomafox::YELLOW.clone(), 9.0);
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[376.0, 806.0, 364.0, 806.0, 359.0, 825.0, 359.0, 825.0, 420.0, 828.0, 420.0, 828.0, 418.0, 808.0, 402.0, 805.0, 390.0, 810.0, 390.0, 826.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[361.0, 864.0, 361.0, 838.0, 361.0, 838.0, 420.0, 841.0, 420.0, 841.0, 419.0, 860.0, 405.0, 865.0, 390.0, 864.0, 390.0, 864.0, 390.0, 842.0])));
}

