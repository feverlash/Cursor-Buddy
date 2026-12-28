#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static PLEAT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CDCED0".to_string()));
pub static LEAF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#006B38".to_string()));
pub static STALK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#2BB574".to_string()));
pub static PEACH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FCD9D8".to_string()));
pub static EYE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#373737".to_string()));
pub static RED: LazyLock<Brush> = LazyLock::new(|| wolf::b("#BF3D53".to_string()));
pub static ICE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#C8E9FB".to_string()));
pub static CANDY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F2587F".to_string()));
pub static AMBER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBA91D".to_string()));
pub static RAINBOW: LazyLock<Vec<Brush>> = LazyLock::new(|| vec![wolf::b("#E8242B".to_string()), wolf::b("#3C62AE".to_string()), wolf::b("#4FC1E4".to_string()), wolf::b("#F0667F".to_string()), wolf::b("#FBA324".to_string()), wolf::b("#FDD532".to_string()), wolf::b("#AACF4E".to_string()), wolf::b("#8D5AA5".to_string())]);

pub fn init(art: &mut Art) {
    art.shout = "PAODY!".to_string();
    buddy::measure(art, 0.138, 0.87, 525.0, 545.0, 954.0, 882.0);
    buddy::stand_square(art);
    art.head_room = 6.0;
    art.round = 33.2;
    art.deep = 0.88;
    let mut array: Vec<f64> = vec![540.0, 308.0, 555.0, 311.0, 568.0, 315.0, 590.0, 311.0, 612.0, 319.0, 640.0, 346.0, 690.0, 387.0, 730.0, 432.0, 755.0, 482.0, 766.0, 540.0, 760.0, 598.0, 735.0, 645.0, 692.0, 675.0, 620.0, 690.0, 525.0, 694.0, 430.0, 690.0, 360.0, 675.0, 311.0, 642.0, 289.0, 600.0, 284.0, 550.0, 289.0, 490.0, 308.0, 440.0, 345.0, 398.0, 400.0, 364.0, 450.0, 334.0, 478.0, 315.0, 495.0, 316.0, 508.0, 317.0, 522.0, 313.0];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            array[(i) as usize] -= 525.0;
            i += 2;
        }
    }
    art.bd_outline = buddy::smooth(true, &(array.clone()));
    art.bump = 1.5;
    art.bump_y = 610.0;
    art.bump_r = 10.0;
    buddy::rings(art, &[882.0, 108.0, 840.0, 110.0, 780.0, 108.0, 720.0, 108.0, 680.0, 102.0]);
    buddy::legs(art, 64.0, 46.0, 47.0);
    buddy::arms(art, 415.0, 722.0, 346.0, 766.0, 31.0, 17.0);
    art.bd_skin = wolf::SNOW.clone();
    { let _av = paody::RED.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av };
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(4) as usize] += 3.0;
        p[(10) as usize] = 31.0;
        p[(11) as usize] = (-(37.0) - (3.0 * (((art.bd_stride * 2.0)) as f64).sin()));
        p[(12) as usize] = 27.0;
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((p.clone()[((7 + (i * 2))) as usize].clone() * 1.4)) as f64);
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn build(art: &mut Art) {
    art.paody_arms = 0;
    buddy::build(art);
}

pub fn sleeve(art: &mut Art, mut shoulder: Point, mut hand: Point, mut way: Vector, mut arm: Vec<Point>) -> Geometry {
    if ({ let _o = art.paody_arms; art.paody_arms += 1; _o } == 0) {
        art.paody_fist = hand;
    }
    return buddy::sleeve(art, shoulder, hand, way, arm.clone());
}

pub fn lolly(dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut px: f64, mut py: f64, mut r: f64) {
    {
        let mut i: i32 = 0;
        while (i < 16) {
            let mut array: Vec<Point> = vec![Point::default(); (16) as usize];
            {
                let mut j: i32 = 0;
                while (j < 8) {
                    let mut num: f64 = (((j) as f64) / 7.0);
                    let mut num2: f64 = (((((((i) as f64) + 0.0)) * std::f64::consts::PI) / 8.0) - (1.7 * num));
                    let _ri459 = (j) as usize;
                    array[_ri459] = at.clone()((px + ((r * num) * ((num2) as f64).cos())), (py + ((r * num) * ((num2) as f64).sin())));
                    num2 += (std::f64::consts::PI / 8.0);
                    let _ri460 = ((15 - j)) as usize;
                    array[_ri460] = at.clone()((px + ((r * num) * ((num2) as f64).cos())), (py + ((r * num) * ((num2) as f64).sin())));
                    { let _o = j; j += 1; _o };
                }
            }
            dc.draw_geometry(Some(&(paody::RAINBOW.clone()[((i % 8)) as usize].clone())), Some(&(cat::line(wolf::SNOW.clone(), (r * 0.004)))), &(wolf::poly(true, &(array.clone()))));
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn crown(mut at: Rc<dyn Fn(f64, f64) -> Point>, mut x: f64, mut y: f64, mut r: f64) -> Geometry {
    let mut array: Vec<Point> = vec![Point::default(); (84) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 42.0);
            let mut num2: f64 = (r * ((0.92 + (0.1 * (((((num * 6.0)) as f64).sin()) as f64).abs()))));
            let _ri461 = (i) as usize;
            array[_ri461] = at.clone()((x + (num2 * ((num) as f64).cos())), (y + ((0.86 * num2) * ((num) as f64).sin())));
            { let _o = i; i += 1; _o };
        }
    }
    return wolf::poly(true, &(array.clone()));
}

pub fn add_behind(art: &mut Art) {
    { let _ha462 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    if ((i % 2) == 0) {
        let mut geometry: Geometry = wolf::poly(true, &[cat::p((x - (r * 0.25)), y), cat::p((x + (r * 0.25)), y), cat::p((x + (r * 0.35)), (y + r)), cat::p((x - (r * 0.35)), (y + r))]);
        let mut geometry2: Geometry = paody::crown(buddy::flat_fn(), x, (y - (r * 0.2)), (r * 0.8));
        dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(wolf::group(&[geometry.clone(), geometry2.clone()])));
        dc.draw_geometry(Some(&(paody::STALK.clone())), None, &(geometry.clone()));
        dc.draw_geometry(Some(&(paody::LEAF.clone())), None, &(geometry2.clone()));
    } else if (r > 0.3) {
        dc.draw_ellipse(Some(&(wolf::SNOW.clone())), None, cat::p(x, y), ((r * 0.8) + 1.2), ((r * 0.8) + 1.2));
        paody::lolly(dc, buddy::flat_fn(), x, y, (r * 0.8));
    }
    }) as TrailFn }; buddy::trail(art, 8, 5.4, _ha462) };
}

pub fn add_extras(art: &mut Art) {
    let mut lolly: Rc<dyn Fn(f64, f64) -> Point> = { let _ha463 = (0.5 * ((-(0.3)) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64)); buddy::side(art, 344.0, 344.0, 406.0, 7.0, 0.5, _ha463) };
    { let _ha464 = (if ((art.head_sin < -(0.2))) { 11.4 } else { buddy::side_depth(art, 344.0) }); let _ha465 = Some({ let mut lolly = lolly.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    paody::lolly(dc, lolly.clone(), 344.0, 406.0, 64.0);
    }) as MoreFn }); wolf::add(art, _ha464, Some(wolf::SNOW.clone()), _ha465, &[buddy::oval(lolly.clone(), 344.0, 406.0, 65.0, 65.0, 0.0)]) };
    if !(((art.pose.clone()[(0) as usize].clone() < -(9.0)))) {
        let mut lean: f64 = (0.12 + ((0.22 * art.bd_go) * ((((art.bd_stride * 2.0) - 0.6)) as f64).sin()));
        let mut num: f64 = { let _ha466 = art.pose.clone()[(10) as usize].clone(); let _ha467 = (0.0 - art.pose.clone()[(12) as usize].clone()); wolf::near(art, _ha466, _ha467) };
        let mut turned: f64 = (((0.72) as f64).max((((art.sin) as f64).abs()) as f64) * ((if ((art.sin < 0.0)) { (-(1.0)) } else { 1.0 })));
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut lean = lean.clone(); let mut turned = turned.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {
        let mut num3: f64 = ((((x - 692.0)) * 0.138) * turned);
        let mut num4: f64 = (((y - 768.0)) * 0.147);
        return { let _ha468 = ((_snap.paody_fist.x + (num3 * ((lean) as f64).cos())) - (num4 * ((lean) as f64).sin())); let _ha469 = ((0.0) as f64).min((((_snap.paody_fist.y + (num4 * ((lean) as f64).cos())) + (num3 * ((lean) as f64).sin()))) as f64); cat::p(_ha468, _ha469) };
        }) };
        let mut num2: f64 = ((if ((num > -(8.0))) { 14.0 } else { ((num - 1.0)) }));
        wolf::add(art, num2, Some(paody::LEAF.clone()), None, &[paody::crown(func.clone(), 716.0, 706.0, 68.0)]);
        wolf::add(art, (num2 + 0.1), Some(paody::STALK.clone()), None, &[wolf::poly(true, &[func.clone()(668.0, 776.0), func.clone()(690.0, 693.0), func.clone()(702.0, 698.0), func.clone()(700.0, 734.0), func.clone()(708.0, 738.0), func.clone()(725.0, 715.0), func.clone()(738.0, 726.0), func.clone()(702.0, 789.0)])]);
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut pen: Pen = buddy::ink_fn(art, paody::PLEAT.clone(), 8.0);
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[492.0, 343.0, 486.0, 366.0, 474.0, 396.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[536.0, 343.0, 537.0, 392.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[565.0, 334.0, 575.0, 362.0, 597.0, 389.0])));
    let mut geometry: Geometry = buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 525.0, 546.0, 141.0, 121.0, 0.0);
    dc.draw_geometry(Some(&(paody::PEACH.clone())), None, &(geometry.clone()));
    dc.push_clip(&(geometry.clone()));
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for num in array.clone().iter().cloned() {
        let mut num2: f64 = (530.0 + (num * 63.0));
        if (buddy::shows(art, num2) && !(buddy::lid(art, dc, num2, 596.0, 34.0, paody::EYE.clone(), 10.0))) {
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, (num2 + (num * 14.0)), 594.0, 62.0, 48.0, 0.0)));
            let mut geometry2: Geometry = buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, num2, 590.0, 39.0, 48.0, 0.0);
            dc.draw_geometry(Some(&(paody::EYE.clone())), None, &(geometry2.clone()));
            dc.push_clip(&(geometry2.clone()));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha470 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha471 = ((num2 - 22.0) + (art.look_x * 5.0)); let _ha472 = (628.0 + (art.look_y * 4.0)); buddy::oval(_ha470, _ha471, _ha472, 18.0, 18.0, 0.0) }));
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &({ let _ha473 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha474 = ((num2 + 21.0) + (art.look_x * 5.0)); let _ha475 = (((if ((num < 0.0)) { 566.0 } else { 549.0 })) + (art.look_y * 4.0)); buddy::oval(_ha473, _ha474, _ha475, 17.0, 17.0, 0.0) }));
            dc.pop();
        }
    }
    if buddy::shows(art, 529.0) {
        dc.draw_geometry(Some(&(paody::CANDY.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 529.0, 618.0, 7.0, 7.0, 0.0)));
        buddy::open_mouth(art, dc, 541.0, 636.0, 11.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[533.0, 641.0, 540.0, 634.0, 549.0, 630.0])));
    }
    dc.draw_geometry(Some(&(paody::LEAF.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[380.0, 564.0, 380.0, 564.0, 375.0, 400.0, 375.0, 400.0, 675.0, 400.0, 675.0, 400.0, 668.0, 559.0, 668.0, 559.0, 640.0, 551.0, 621.0, 536.0, 611.0, 518.0, 611.0, 518.0, 597.0, 527.0, 580.0, 529.0, 561.0, 526.0, 547.0, 517.0, 547.0, 517.0, 533.0, 543.0, 508.0, 561.0, 470.0, 567.0, 428.0, 556.0, 428.0, 556.0, 408.0, 563.0])));
    dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0)), buddy::f(art, 555.0, 557.0), buddy::f(art, 581.0, 545.0));
    dc.pop();
}

pub fn sweets(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    paody::lolly(dc, at.clone(), 620.0, 860.0, 30.0);
    let mut array: Vec<Vec<f64>> = vec![vec![457.0, 723.0, 8.0], vec![552.0, 855.0, 8.0]];
    for array2 in array.clone().iter().cloned() {
        dc.draw_geometry(Some(&(paody::AMBER.clone())), None, &(buddy::oval(at.clone(), array2.clone()[(0) as usize].clone(), array2.clone()[(1) as usize].clone(), array2.clone()[(2) as usize].clone(), array2.clone()[(2) as usize].clone(), 0.0)));
    }
    dc.draw_geometry(Some(&(paody::LEAF.clone())), None, &(buddy::oval(at.clone(), 571.0, 702.0, 9.0, 9.0, 0.0)));
    dc.draw_geometry(Some(&(paody::STALK.clone())), None, &(buddy::oval(at.clone(), 440.0, 828.0, 6.0, 6.0, 0.0)));
    dc.draw_geometry(Some(&(paody::CANDY.clone())), None, &(buddy::oval(at.clone(), 616.0, 781.0, 6.0, 6.0, 0.0)));
    let mut pen: Pen = buddy::ink_fn(art, wolf::SNOW.clone(), 5.0);
    dc.draw_line(&(pen.clone()), at.clone()(521.0, 713.0), at.clone()(530.0, 706.0));
    dc.draw_line(&(pen.clone()), at.clone()(431.0, 769.0), at.clone()(439.0, 773.0));
    dc.draw_line(&(pen.clone()), at.clone()(500.0, 880.0), at.clone()(508.0, 874.0));
    let mut geometry: Geometry = buddy::oval(at.clone(), 430.0, 862.0, 30.0, 17.0, 0.45);
    dc.draw_geometry(Some(&(paody::CANDY.clone())), None, &(buddy::star(at.clone(), 463.0, 880.0, 13.0, 0.6, 6)));
    dc.draw_geometry(Some(&(paody::CANDY.clone())), None, &(geometry.clone()));
    dc.push_clip(&(geometry.clone()));
    {
        let mut j: i32 = 0;
        while (j < 3) {
            dc.draw_line(&(buddy::ink_fn(art, paody::ICE.clone(), 7.0)), at.clone()((412.0 + (((j) as f64) * 18.0)), 842.0), at.clone()((404.0 + (((j) as f64) * 18.0)), 890.0));
            { let _o = j; j += 1; _o };
        }
    }
    dc.pop();
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha476 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; paody::sweets(art, dc, _ha476) };
    if (art.sin > 0.0) {
        let mut pen: Pen = buddy::ink_fn(art, paody::ICE.clone(), 11.0);
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[buddy::t(art, 489.0, 760.0), buddy::t(art, 492.0, 809.0), buddy::t(art, 530.0, 793.0), buddy::t(art, 526.0, 785.0), buddy::t(art, 492.0, 775.0)])));
        dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[buddy::t(art, 548.0, 795.0), buddy::t(art, 543.0, 745.0), buddy::t(art, 505.0, 762.0), buddy::t(art, 509.0, 770.0), buddy::t(art, 546.0, 780.0)])));
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha477 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; paody::sweets(art, dc, _ha477) };
    if (art.sin < 0.0) {
        { let _ha478 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; let _ha479 = buddy::ink_fn(art, paody::ICE.clone(), 7.0); buddy::write(art, dc, _ha478, "PAODY".to_string(), 528.0, 770.0, 36.0, _ha479) };
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    let mut vector: Vector = Vector::new((0.0 - way.y), way.x);
    dc.draw_ellipse(Some(&(paody::CANDY.clone())), None, (hand + (vector * 1.2)), 1.2, 1.2);
    dc.draw_line(&(cat::line(wolf::SNOW.clone(), 0.8)), ((hand - (way * 5.0)) - (vector * 1.6)), ((hand - (way * 4.0)) - (vector * 1.0)));
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    let mut point: Point = at.clone()((((side) as f64) * 1.5), (art.foot_r * 0.8));
    dc.draw_ellipse(Some(&((if ((side > 0)) { paody::AMBER.clone() } else { paody::ICE.clone() }))), None, cat::p(point.x, (point.y - (3.0 * ((1.0 - sole))))), 1.3, 1.3);
}

