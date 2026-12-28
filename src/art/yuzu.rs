#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static ORANGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F27434".to_string()));
pub static BLACK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#0B0A0A".to_string()));
pub static SEAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#3A3839".to_string()));
pub static PAW: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EFEDED".to_string()));
pub static PEEL: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F5A623".to_string()));
pub static FLESH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FFE27A".to_string()));
pub static JOIN: LazyLock<Vec<f64>> = LazyLock::new(|| vec![482.0, 380.0, 484.0, 420.0, 494.0, 500.0, 511.0, 580.0, 520.0, 660.0, 520.0, 740.0, 512.0, 810.0, 498.0, 880.0]);
pub static BACK_JOIN: LazyLock<Vec<f64>> = LazyLock::new(|| vec![512.0, 380.0, 508.0, 420.0, 502.0, 500.0, 496.0, 600.0, 496.0, 740.0, 496.0, 880.0]);

pub fn init(art: &mut Art) {
    art.shout = "YUZU MUMU!".to_string();
    buddy::measure(art, 0.148, 0.88, 496.0, 520.0, 940.0, 852.0);
    buddy::stand_square(art);
    art.one_piece = true;
    art.arms_behind = true;
    art.face_you = 0.5;
    art.head_room = 13.0;
    art.round = 29.6;
    art.head_low = 18.0;
    art.deep = 0.8;
    art.bd_outline = buddy::smooth(true, &(buddy::both(&[0.0, 403.0, 60.0, 403.0, 110.0, 409.0, 143.0, 428.0, 163.0, 465.0, 182.0, 510.0, 195.0, 555.0, 180.0, 592.0, 105.0, 606.0, 0.0, 608.0])));
    buddy::rings(art, &[852.0, 98.0, 830.0, 125.0, 780.0, 175.0, 720.0, 204.0, 650.0, 212.0, 590.0, 206.0]);
    buddy::legs(art, 83.0, 42.0, 42.0);
    buddy::arms(art, 318.0, 625.0, 215.0, 725.0, 38.0, 23.0);
    art.hand_r = 6.9;
    art.hand_x = 0.0;
    { let _av = yuzu::ORANGE.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
}

pub fn leg_fill(art: &mut Art, mut side: i32) -> Brush {
    if (side <= 0) {
        return yuzu::BLACK.clone();
    }
    return yuzu::ORANGE.clone();
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((10 + (i * 3))) as usize] = -(26.0);
                p[((11 + (i * 3))) as usize] = (-(44.0) + (5.0 * ((((now * 24.0) + (((i) as f64) * 2.0))) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 26.0;
                { let _o = i; i += 1; _o };
            }
        }
        p[(4) as usize] += 3.0;
        p[(19) as usize] += (3.0 * ((art.bd_stride) as f64).sin());
    }
}

pub fn add_behind(art: &mut Art) {
    { let _ha701 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, cat::p(x, y), (r + 1.3), (r + 1.3));
    dc.draw_ellipse(Some(&((if (((i % 3) == 2)) { yuzu::BLACK.clone() } else { yuzu::PEEL.clone() }))), None, cat::p(x, y), r, r);
    dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, cat::p(x, y), (r * 0.82), (r * 0.82));
    {
        let mut j: i32 = 0;
        while (j < 6) {
            let mut num: f64 = (((((j) as f64) * std::f64::consts::PI) / 3.0) + (_art.bd_clock * 5.0));
            dc.draw_geometry(Some(&((if (((i % 3) == 2)) { yuzu::PEEL.clone() } else { yuzu::FLESH.clone() }))), None, &(wolf::poly(true, &[cat::p((x + ((r * 0.1) * ((num) as f64).cos())), (y + ((r * 0.1) * ((num) as f64).sin()))), cat::p((x + ((r * 0.7) * (((num - 0.42)) as f64).cos())), (y + ((r * 0.7) * (((num - 0.42)) as f64).sin()))), cat::p((x + ((r * 0.76) * ((num) as f64).cos())), (y + ((r * 0.76) * ((num) as f64).sin()))), cat::p((x + ((r * 0.7) * (((num + 0.42)) as f64).cos())), (y + ((r * 0.7) * (((num + 0.42)) as f64).sin())))])));
            { let _o = j; j += 1; _o };
        }
    }
    }) as TrailFn }; buddy::trail(art, 7, 5.2, _ha701) };
}

pub fn add_extras(art: &mut Art) {
    { let _ha703 = vec![buddy::shape({ let _ha702 = (0.45 * art.ear.clone()[(0) as usize].clone()); buddy::side(art, 400.0, 400.0, 430.0, 0.0, 0.7, _ha702) }, true, &[368.0, 460.0, 353.0, 405.0, 360.0, 355.0, 372.0, 327.0, 388.0, 320.0, 405.0, 330.0, 425.0, 366.0, 445.0, 397.0, 470.0, 404.0, 470.0, 460.0])]; wolf::add(art, 0.2, Some(yuzu::ORANGE.clone()), None, &_ha703) };
    wolf::blend(art);
    { let _ha705 = vec![buddy::shape({ let _ha704 = (0.45 * art.ear.clone()[(1) as usize].clone()); buddy::side(art, 590.0, 590.0, 430.0, 0.0, 0.7, _ha704) }, true, &[520.0, 450.0, 522.0, 404.0, 538.0, 392.0, 541.0, 355.0, 555.0, 325.0, 580.0, 310.0, 600.0, 322.0, 613.0, 360.0, 625.0, 400.0, 638.0, 428.0, 618.0, 460.0])]; wolf::add(art, 0.21, Some(yuzu::BLACK.clone()), None, &_ha705) };
    wolf::blend(art);
}

pub fn half(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut seam: Vec<f64>, mut far: f64) -> Geometry {
    let mut list: Vec<Point> = buddy::smooth(false, &(seam.clone())).to_vec();
    let mut y: f64 = list.clone()[(0) as usize].clone().y;
    let mut y2: f64 = list.clone()[(((list.clone().len() as i32) - 1)) as usize].clone().y;
    {
        let mut i: i32 = 0;
        while (i < (list.clone().len() as i32)) {
            list[(i) as usize] = at.clone()(list.clone()[(i) as usize].clone().x, list.clone()[(i) as usize].clone().y);
            { let _o = i; i += 1; _o };
        }
    }
    {
        let mut num: f64 = y2;
        while (num >= y) {
            list.push(at.clone()(far, num));
            num -= 15.0;
        }
    }
    return wolf::poly(true, &(list.clone()));
}

pub fn stitched(dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    dc.draw_geometry(Some(&(yuzu::BLACK.clone())), Some(&(cat::line(yuzu::BLACK.clone(), 0.8))), &(yuzu::half(at.clone(), yuzu::JOIN.clone(), 760.0)));
    let mut array: Vec<f64> = yuzu::JOIN.clone();
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            array[(i) as usize] += 7.0;
            i += 2;
        }
    }
    dc.draw_geometry(None, Some(&(Pen::new(Some(yuzu::SEAM.clone()), 2.0))), &(buddy::shape(at.clone(), false, &(array.clone()))));
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    yuzu::stitched(dc, { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn });
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 508.0, 519.0, 104.0, 78.0, 0.0)));
    if (buddy::shows(art, 448.0) && !(buddy::lid(art, dc, 448.0, 522.0, 24.0, buddy::COAL.clone(), 10.0))) {
        dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha706 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha707 = (448.0 + (art.look_x * 4.0)); let _ha708 = (522.0 + (art.look_y * 4.0)); buddy::oval(_ha706, _ha707, _ha708, 19.0, 24.0, 0.0) }));
    }
    if buddy::shows(art, 502.0) {
        buddy::open_mouth(art, dc, 503.0, 560.0, 13.0);
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 13.0)), buddy::f(art, 500.0, 509.0), buddy::f(art, 500.0, 551.0));
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 13.0)), buddy::f(art, 502.0, 532.0), buddy::f(art, 522.0, 543.0));
    }
    if (buddy::shows(art, 562.0) && !(buddy::lid(art, dc, 562.0, 508.0, 22.0, buddy::COAL.clone(), 11.0))) {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 12.0))), &(wolf::poly(false, &[buddy::f(art, 571.0, 491.0), buddy::f(art, 544.0, 514.0), buddy::f(art, 579.0, 522.0)])));
    }
}

pub fn edge_fn(art: &mut Art) -> Option<Pen> { if art.cos < -0.2 { Some(cat::line(yuzu::BLACK.clone(), 0.8)) } else { None } }
pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    let pen = yuzu::edge_fn(art);
    let _s = art.clone_proj();
    let proj: ProjFn = Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) });
    let g = yuzu::half(proj, yuzu::BACK_JOIN.clone(), 230.0);
    dc.draw_geometry(Some(&yuzu::BLACK.clone()), pen.as_ref(), &g);
}
pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    yuzu::stitched(dc, { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn });
    if (art.sin > -(0.2)) {
        let mut array: Vec<f64> = vec![677.0, 740.0, 801.0];
        for num in array.clone().iter().cloned() {
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 13.0)), buddy::t(art, 499.0, (num + 2.0)), buddy::t(art, 518.0, num));
            dc.draw_line(&(buddy::ink_fn(art, wolf::SNOW.clone(), 11.0)), buddy::t(art, 525.0, num), buddy::t(art, 542.0, (num - 2.0)));
        }
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 11.0)), buddy::t(art, 357.0, 731.0), buddy::t(art, 361.0, 759.0));
        dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 11.0)), buddy::t(art, 376.0, 728.0), buddy::t(art, 380.0, 756.0));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 8.0))), &(wolf::poly(false, &[buddy::t(art, 624.0, 610.0), buddy::t(art, 589.0, 612.0), buddy::t(art, 600.0, 625.0), buddy::t(art, 622.0, 625.0)])));
        dc.draw_line(&(buddy::ink_fn(art, wolf::SNOW.clone(), 8.0)), buddy::t(art, 604.0, 625.0), buddy::t(art, 585.0, 644.0));
        dc.draw_line(&(buddy::ink_fn(art, wolf::SNOW.clone(), 8.0)), buddy::t(art, 634.0, 608.0), buddy::t(art, 632.0, 630.0));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, wolf::SNOW.clone(), 8.0))), &(wolf::poly(false, &[buddy::t(art, 652.0, 610.0), buddy::t(art, 634.0, 624.0), buddy::t(art, 664.0, 640.0)])));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 633.0, 642.0, 5.0, 5.0, 0.0)));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    let pen = yuzu::edge_fn(art);
    let _s = art.clone_proj();
    let proj: ProjFn = Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) });
    let g = yuzu::half(proj, yuzu::BACK_JOIN.clone(), 230.0);
    dc.draw_geometry(Some(&yuzu::BLACK.clone()), pen.as_ref(), &g);
    if art.sin < -0.2 {
        let _s1 = art.clone_proj(); let p1: ProjFn = Rc::new(move |x, y| { let mut _sc = _s1.clone_proj(); buddy::tb(&mut _sc, x, y) }); let ink1 = buddy::ink_fn(art, wolf::SNOW.clone(), 6.0); buddy::write(art, dc, p1, "YUZU".to_string(), 398.0, 700.0, 28.0, ink1);
        let _s2 = art.clone_proj(); let p2: ProjFn = Rc::new(move |x, y| { let mut _sc = _s2.clone_proj(); buddy::tb(&mut _sc, x, y) }); let ink2 = buddy::ink_fn(art, wolf::SNOW.clone(), 6.0); buddy::write(art, dc, p2, "MUMU".to_string(), 398.0, 738.0, 28.0, ink2);
    }
}
pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    dc.draw_geometry(Some(&(yuzu::PAW.clone())), None, &({ let _ha709 = art.hand_r; let _ha710 = (art.hand_r * 0.93); wolf::cone((hand + (way * 0.4)), _ha709, (hand - (way * 1.4)), _ha710) }));
}

