#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub const RX: f64 = 241.0;
pub const RY: f64 = 232.0;
pub const BALL: f64 = 28.9;
pub static SEA: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8ACFEC".to_string()));
pub static GRID: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6DB0CD".to_string()));
pub static LAND: LazyLock<Brush> = LazyLock::new(|| wolf::b("#60B44C".to_string()));
pub static RING_BRUSH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F0EC87".to_string()));
pub static RING_EDGE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CFC65A".to_string()));
pub static BOOTS: LazyLock<Brush> = LazyLock::new(|| wolf::b("#EDABCD".to_string()));
pub static BRONZE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#9A7241".to_string()));
pub static NIGHT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#7C5630".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "MR. SATURNWORLD!".to_string();
    buddy::measure(art, 0.12, 0.97, 498.0, 568.0, 952.0, 790.0);
    buddy::stand_square(art);
    art.one_piece = true;
    art.head_room = 4.0;
    art.round = 28.9;
    art.deep = 1.0;
    art.head_low = 29.0;
    art.bd_outline = vec![Point::default(); (72) as usize];
    {
        let mut i: i32 = 0;
        while (i < (art.bd_outline.clone().len() as i32)) {
            let mut num: f64 = ((((i) as f64) * std::f64::consts::PI) / 36.0);
            let _ri572 = (i) as usize;
            art.bd_outline[_ri572] = cat::p((241.0 * ((num) as f64).sin()), (568.0 - (232.0 * ((num) as f64).cos())));
            { let _o = i; i += 1; _o };
        }
    }
    art.all_head = true;
    buddy::rings(art, &[790.0, 45.0, 775.0, 90.0, 740.0, 130.0, 700.0, 150.0]);
    buddy::legs(art, 84.0, 46.0, 48.0);
    art.hand_x = 28.0;
    buddy::arms(art, 448.0, 606.0, 448.0, 606.0, 26.0, 20.0);
    { let _av = saturn::SEA.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
    art.leg_brush = saturn::BOOTS.clone();
    art.arm_brush = saturn::RING_BRUSH.clone();
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        p[(19) as usize] += (7.0 * ((art.bd_stride) as f64).sin());
        p[(4) as usize] = 4.0;
        p[(1) as usize] -= (2.5 * ((((art.bd_stride) as f64).sin()) as f64).abs());
        p[(5) as usize] -= (2.5 * ((((art.bd_stride) as f64).sin()) as f64).abs());
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((p.clone()[((7 + (i * 2))) as usize].clone() * 1.4)) as f64);
                { let _o = i; i += 1; _o };
            }
        }
    }
}

pub fn globe(art: &mut Art, mut dx: f64, mut dy: f64, mut back: bool, seen: &mut bool) -> Point {
    let mut num: f64 = (dx / 241.0);
    let mut num2: f64 = (dy / 232.0);
    let mut num3: f64 = ((num * num) + (num2 * num2));
    if (num3 > 1.0) {
        num3 = ((num3) as f64).sqrt();
        dx /= num3;
        dy /= num3;
        num3 = 1.0;
    }
    let mut num4: f64 = (28.9 * (((1.0 - num3)) as f64).sqrt());
    if back {
        num4 = (0.0 - num4);
        dx = (0.0 - dx);
    }
    let mut point: Point = buddy::fix(art, (498.0 + dx), (568.0 + dy), num4);
    let mut num5: f64 = ((num4 * art.head_sin) - ((dx * 0.12) * art.head_cos));
    (*seen) = (num5 >= 0.0);
    if !((*seen)) {
        let mut point2: Point = { let _ha573 = art.q.clone()[(4) as usize].clone(); let _ha574 = art.q.clone()[(5) as usize].clone(); cat::p(_ha573, _ha574) };
        let mut vector: Vector = (point - point2);
        let mut val: f64 = ((((vector.x * vector.x) + (vector.y * vector.y))) as f64).sqrt();
        point = (point2 + (vector * ((28.9 / ((val) as f64).max((0.5) as f64)))));
    }
    return point;
}

pub fn g(art: &mut Art, mut px: f64, mut py: f64) -> Point {
    let mut seen: bool = false;
    return saturn::globe(art, (px - 498.0), (py - 568.0), false, &mut seen);
}

pub fn gb(art: &mut Art, mut px: f64, mut py: f64) -> Point {
    let mut seen: bool = false;
    return saturn::globe(art, (px - 498.0), (py - 568.0), true, &mut seen);
}

pub fn sees(art: &mut Art, mut px: f64, mut py: f64, mut back: bool) -> bool {
    let mut seen = Default::default();
    saturn::globe(art, (px - 498.0), (py - 568.0), back, &mut seen);
    return seen;
}

pub fn thread_fn(art: &mut Art, dc: &mut DrawingContext, mut pen: Pen, mut at: Rc<dyn Fn(f64) -> Vec<f64>>) {
    let mut list: Vec<Point> = Vec::new();
    {
        let mut i: i32 = 0;
        while (i <= 60) {
            let mut array: Vec<f64> = at.clone()((((i) as f64) / 60.0));
            let mut seen: bool = false;
            let mut item: Point = saturn::globe(art, ((((if ((array.clone()[(2) as usize].clone() < 0.0)) { (-(1.0)) } else { 1.0 })) * array.clone()[(0) as usize].clone()) * 241.0), (array.clone()[(1) as usize].clone() * 232.0), (array.clone()[(2) as usize].clone() < 0.0), &mut seen);
            if seen {
                list.push(item);
            }
            if (((!(seen) || (i == 60))) && ((list.clone().len() as i32) > 0)) {
                if ((list.clone().len() as i32) > 1) {
                    dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &(list.clone()))));
                }
                list.clear();
            }
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn world(art: &mut Art, dc: &mut DrawingContext) {
    let mut pen: Pen = buddy::ink_fn(art, saturn::GRID.clone(), 9.0);
    let mut array: Vec<f64> = vec![-(0.75), -(0.25), 0.25, 0.75];
    for num in array.clone().iter().cloned() {
        let mut la: f64 = num;
        saturn::thread_fn(art, dc, pen.clone(), { let mut la = la.clone(); Rc::new(move |t: f64| {
        let mut num5: f64 = ((t * std::f64::consts::PI) * 2.0);
        return vec![(((la) as f64).cos() * ((num5) as f64).sin()), ((la) as f64).sin(), ((num5) as f64).cos()];
        }) });
    }
    {
        let mut num2: i32 = 0;
        while (num2 < 10) {
            let mut lon: f64 = ((((((num2) as f64) + 0.35)) * std::f64::consts::PI) / 5.0);
            saturn::thread_fn(art, dc, pen.clone(), { let mut lon = lon.clone(); Rc::new(move |t: f64| {
            let mut num5: f64 = (((t - 0.5)) * 2.8);
            return vec![(((num5) as f64).cos() * ((lon) as f64).sin()), ((num5) as f64).sin(), ((lon) as f64).cos()];
            }) });
            { let _o = num2; num2 += 1; _o };
        }
    }
    if saturn::sees(art, 610.0, 470.0, false) {
        dc.draw_geometry(Some(&(saturn::LAND.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::g(&mut _sc, x, y) }) as ProjFn }, true, &[558.0, 470.0, 563.0, 452.0, 577.0, 446.0, 593.0, 455.0, 612.0, 456.0, 610.0, 440.0, 615.0, 427.0, 630.0, 422.0, 647.0, 426.0, 656.0, 442.0, 654.0, 465.0, 658.0, 490.0, 657.0, 532.0, 657.0, 532.0, 632.0, 521.0, 618.0, 508.0, 600.0, 505.0, 590.0, 497.0, 570.0, 490.0])));
        dc.draw_geometry(Some(&(saturn::LAND.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::g(&mut _sc, x, y) }) as ProjFn }, 685.0, 492.0, 12.0, 12.0, 0.0)));
        dc.draw_geometry(Some(&(saturn::LAND.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::g(&mut _sc, x, y) }) as ProjFn }, 687.0, 510.0, 9.0, 9.0, 0.0)));
    }
    if saturn::sees(art, 330.0, 470.0, true) {
        dc.draw_geometry(Some(&(saturn::LAND.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::gb(&mut _sc, x, y) }) as ProjFn }, true, &[330.0, 430.0, 380.0, 415.0, 415.0, 440.0, 400.0, 470.0, 420.0, 500.0, 385.0, 530.0, 350.0, 510.0, 345.0, 480.0, 315.0, 470.0])));
    }
    if saturn::sees(art, 600.0, 440.0, true) {
        dc.draw_geometry(Some(&(saturn::LAND.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::gb(&mut _sc, x, y) }) as ProjFn }, true, &[560.0, 430.0, 600.0, 400.0, 650.0, 430.0, 640.0, 480.0, 660.0, 520.0, 620.0, 540.0, 600.0, 500.0, 570.0, 480.0])));
    }
    let mut pen2: Pen = buddy::ink_fn(art, saturn::RING_BRUSH.clone(), 9.0);
    if saturn::sees(art, 498.0, 700.0, true) {
        { let _ha575 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::gb(&mut _sc, x, y) }) as ProjFn }; buddy::write(art, dc, _ha575, "SATURN".to_string(), 502.0, 672.0, 38.0, pen2.clone()) };
        { let _ha576 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::gb(&mut _sc, x, y) }) as ProjFn }; buddy::write(art, dc, _ha576, "WORLD".to_string(), 502.0, 725.0, 32.0, pen2.clone()) };
    }
    let mut array2: Vec<Vec<f64>> = vec![vec![439.0, 463.0], vec![498.0, 455.0]];
    for array3 in array2.clone().iter().cloned() {
        if (saturn::sees(art, array3.clone()[(0) as usize].clone(), array3.clone()[(1) as usize].clone(), false) && !(saturn::eyelid(art, dc, array3.clone()[(0) as usize].clone(), array3.clone()[(1) as usize].clone()))) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha577 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::g(&mut _sc, x, y) }) as ProjFn }; let _ha578 = (array3.clone()[(0) as usize].clone() + (art.look_x * 3.0)); let _ha579 = (array3.clone()[(1) as usize].clone() + (art.look_y * 3.0)); buddy::oval(_ha577, _ha578, _ha579, 9.0, 9.0, 0.0) }));
        }
    }
    if saturn::sees(art, 475.0, 500.0, false) {
        if (art.mouth > 0.05) {
            dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &({ let _ha580 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::g(&mut _sc, x, y) }) as ProjFn }; let _ha581 = (502.0 + (12.0 * art.mouth)); let _ha582 = (20.0 * art.mouth); buddy::oval(_ha580, 478.0, _ha581, 30.0, _ha582, -(0.1)) }));
        }
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 15.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::g(&mut _sc, x, y) }) as ProjFn }, false, &[434.0, 497.0, 455.0, 502.0, 480.0, 501.0, 503.0, 494.0, 520.0, 483.0])));
    }
    if saturn::sees(art, 610.0, 700.0, false) {
        let mut pen3: Pen = buddy::ink_fn(art, saturn::BRONZE.clone(), 9.0);
        let mut array4: Vec<Vec<f64>> = vec![vec![568.0, 695.0, 603.0, 677.0], vec![572.0, 708.0, 588.0, 699.0], vec![575.0, 721.0, 609.0, 703.0], vec![615.0, 670.0, 621.0, 704.0], vec![628.0, 670.0, 632.0, 689.0], vec![645.0, 666.0, 651.0, 701.0]];
        for array5 in array4.clone().iter().cloned() {
            dc.draw_line(&(pen3.clone()), saturn::g(art, array5.clone()[(0) as usize].clone(), array5.clone()[(1) as usize].clone()), saturn::g(art, array5.clone()[(2) as usize].clone(), array5.clone()[(3) as usize].clone()));
        }
        dc.draw_geometry(Some(&(saturn::BRONZE.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::g(&mut _sc, x, y) }) as ProjFn }, 604.0, 727.0, 6.0, 6.0, 0.0)));
        dc.draw_geometry(Some(&(saturn::BRONZE.clone())), None, &(buddy::star({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); saturn::g(&mut _sc, x, y) }) as ProjFn }, 623.0, 723.0, 12.0, 0.4, 4)));
    }
}

pub fn eyelid(art: &mut Art, dc: &mut DrawingContext, mut x: f64, mut y: f64) -> bool {
    if art.swirl {
        let mut array: Vec<Point> = vec![Point::default(); (26) as usize];
        {
            let mut i: i32 = 0;
            while (i < (array.clone().len() as i32)) {
                let mut num: f64 = ((17.0 * ((i) as f64)) / 26.0);
                let _ri583 = (i) as usize;
                array[_ri583] = saturn::g(art, (x + ((((((i) as f64) * 0.55)) as f64).cos() * num)), (y + ((((((i) as f64) * 0.55)) as f64).sin() * num)));
                { let _o = i; i += 1; _o };
            }
        }
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 5.0))), &(wolf::poly(false, &(array.clone()))));
        return true;
    }
    if art.closed {
        let mut num2: f64 = ((if art.happy { (-(12.0)) } else { 9.0 }));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, buddy::COAL.clone(), 7.0))), &(wolf::bent(false, &[saturn::g(art, (x - 14.0), (y - (num2 * 0.25))), saturn::g(art, x, (y + num2)), saturn::g(art, (x + 14.0), (y - (num2 * 0.25)))])));
        return true;
    }
    return false;
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    saturn::world(art, dc);
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    if (art.head_sin <= -(0.95)) {
        saturn::world(art, dc);
    }
}

pub fn leg_shape(art: &mut Art, mut leg: Geometry, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) -> Geometry {
    return buddy::toe_out(art, leg.clone(), at.clone(), side, sole, 6.6, 3.6);
}

pub fn sleeve(art: &mut Art, mut shoulder: Point, mut hand: Point, mut way: Vector, mut arm: Vec<Point>) -> Geometry {
    return Geometry::Empty;
}

pub fn add_ring(art: &mut Art) {
    let mut list: Vec<Geometry> = Vec::new();
    let mut list2: Vec<Geometry> = Vec::new();
    let mut fingers: Vec<Vec<Point>> = Vec::new();
    let mut num: f64 = ((0.05 * art.bd_go) * ((art.bd_stride) as f64).sin());
    {
        let mut i: i32 = 0;
        let mut _ff584 = true;
        loop {
            if !_ff584 { { let _o = i; i += 1; _o }; } _ff584 = false;
            if !((i < 2)) { break; }
            let mut num2: f64 = ((if ((i == 0)) { (-(1.0)) } else { 1.0 }));
            let mut num3: i32 = (10 + (i * 3));
            let mut vector: Vector = Vector::new(0.0, 0.0);
            let mut num4: f64 = 0.0;
            if (art.pose.clone()[(0) as usize].clone() > -(9.0)) {
                num4 = ((-(6.0)) as f64).max((((18.0) as f64).min((((1.3 * ((1.0 - art.bd_go))) * (((art.pose.clone()[(num3) as usize].clone() - art.bd_b.clone()[(0) as usize].clone()) - art.upright.clone()[(num3) as usize].clone())))) as f64)) as f64);
                let mut num5: f64 = (0.0 - (((art.pose.clone()[((num3 + 1)) as usize].clone() - art.bd_b.clone()[(1) as usize].clone()) - ((art.upright.clone()[((num3 + 1)) as usize].clone() + 20.680851063829785)))));
                vector = (Vector::new(((-(8.0)) as f64).max((((30.0) as f64).min(((1.5 * num5)) as f64)) as f64), ((-(4.0)) as f64).max((((26.0) as f64).min(((art.pose.clone()[((num3 + 2)) as usize].clone() - art.upright.clone()[((num3 + 2)) as usize].clone())) as f64)) as f64)) * ((1.0 - art.bd_go)));
            }
            let mut list3: Vec<Point> = Vec::new();
            let mut flag: bool = false;
            let mut point: Point = cat::p(0.0, 0.0);
            let mut point2: Point = point;
            {
                let mut j: i32 = 0;
                while (j <= 60) {
                    let mut num6: f64 = ((std::f64::consts::PI * ((1.0 - (((j) as f64) / 60.0)))) + ((0.17 * ((j) as f64)) / 60.0));
                    let mut num7: f64 = ((0.0) as f64).max(((1.0 - (num6 / 1.9))) as f64);
                    num7 = ((num7 * num7) * ((3.0 - (2.0 * num7))));
                    let mut num8: f64 = ((32.0 * ((num6) as f64).cos()) + (num7 * num4));
                    let mut num9: f64 = (num2 * (((36.5 * ((num6) as f64).sin()) + (num7 * vector.y))));
                    let mut point3: Point = { let _ha585 = ((art.q.clone()[(4) as usize].clone() + (num8 * art.cos)) - (num9 * art.sin)); let _ha586 = ((-(3.3)) as f64).min(((((art.q.clone()[(5) as usize].clone() + (num9 * ((0.12 + num)))) - (num7 * vector.x)) + (wolf::near(art, num8, num9) * 0.17))) as f64); cat::p(_ha585, _ha586) };
                    let mut flag2: bool = (wolf::near(art, num8, num9) > 0.0);
                    if (j == 0) {
                        flag = flag2;
                    }
                    if (flag2 != flag) {
                        list3.push(point3);
                        (if flag { &mut list } else { &mut list2 }).push(buddy::rope(list3.clone(), 6.8));
                        list3.clear();
                        flag = flag2;
                    }
                    list3.push(point3);
                    point2 = ((if ((j == 57)) { point3 } else { point2 }));
                    point = point3;
                    { let _o = j; j += 1; _o };
                }
            }
            (if flag { &mut list } else { &mut list2 }).push(buddy::rope(list3.clone(), 6.8));
            if !(flag) {
                continue;
            }
            let mut vector2: Vector = (point - point2);
            if (vector2.length() > 0.05) {
                vector2 = vector2.normalize();
                let mut vector3: Vector = Vector::new((0.0 - vector2.y), vector2.x);
                {
                    let mut k: i32 = -(1);
                    while (k <= 1) {
                        list.push(Geometry::ellipse(((point + (vector2 * 2.3)) + ((vector3 * ((k) as f64)) * 2.35)), 1.7, 1.45));
                        { let _o = k; k += 1; _o };
                    }
                }
                fingers.push(vec![((point + (vector2 * 1.4)) + (vector3 * 1.2)), ((point + (vector2 * 4.2)) + (vector3 * 1.2)), ((point + (vector2 * 1.4)) - (vector3 * 1.2)), ((point + (vector2 * 4.2)) - (vector3 * 1.2))]);
            }
        }
    }
    if ((list2.clone().len() as i32) > 0) {
        wolf::add(art, -(6.0), Some(saturn::RING_BRUSH.clone()), None, &[wolf::group(&(list2.clone())).outlined()]);
    }
    if ((list.clone().len() as i32) <= 0) {
        return;
    }
    { let _ha587 = Some({ let mut fingers = fingers.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    for item in fingers.clone().iter().cloned() {
        dc.draw_line(&(cat::line(saturn::RING_EDGE.clone(), 0.7)), item.clone()[(0) as usize].clone(), item.clone()[(1) as usize].clone());
        dc.draw_line(&(cat::line(saturn::RING_EDGE.clone(), 0.7)), item.clone()[(2) as usize].clone(), item.clone()[(3) as usize].clone());
    }
    }) as MoreFn }); wolf::add(art, 2.0, Some(saturn::RING_BRUSH.clone()), _ha587, &[wolf::group(&(list.clone())).outlined()]) };
}

pub fn add_behind(art: &mut Art) {
    { let _ha588 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = ((if (((i % 3) == 0)) { buddy::oval(buddy::flat_fn(), x, y, (r * 0.75), (r * 0.75), 0.0) } else { buddy::star(buddy::flat_fn(), x, y, r, (if (((i % 3) == 1)) { 0.5 } else { 0.35 }), (if (((i % 3) == 1)) { 5 } else { 4 })) }));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line(wolf::SNOW.clone(), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 3) == 0)) { saturn::BOOTS.clone() } else { ((if (((i % 3) == 1)) { saturn::BRONZE.clone() } else { saturn::RING_BRUSH.clone() })) }))), None, &(geometry.clone()));
    if ((i % 3) == 0) {
        dc.draw_geometry(None, Some(&(cat::line(saturn::NIGHT.clone(), 0.9))), &(buddy::oval(buddy::flat_fn(), x, y, (r * 1.35), (r * 0.4), -(0.3))));
    }
    }) as TrailFn }; buddy::trail(art, 9, 5.0, _ha588) };
}

pub fn add_extras(art: &mut Art) {
    saturn::add_ring(art);
    let mut num: f64 = ((art.bd_go * art.bd_go) * ((3.0 - (2.0 * art.bd_go))));
    let mut num2: f64 = (art.bd_clock * 4.5);
    let mut a: Point = buddy::fix(art, 320.0, 385.0, 6.0);
    let mut num3: f64 = ((6.0 * art.head_sin) + (21.0 * art.head_cos));
    let mut point: Point = { let _ha589 = (art.q.clone()[(4) as usize].clone() + (44.0 * ((num2) as f64).cos())); let _ha590 = ((art.q.clone()[(5) as usize].clone() - 4.0) + (11.0 * ((num2) as f64).sin())); cat::p(_ha589, _ha590) };
    let mut num4: f64 = ((num3 * ((1.0 - num))) + ((20.0 * ((num2) as f64).sin()) * num));
    let mut c: Point = wolf::mid(a, point, num);
    let mut lean: f64 = ((-(0.17) + (0.3 * art.ear.clone()[(0) as usize].clone())) + ((num * ((num2) as f64).sin()) * 0.4));
    let mut k: f64 = (0.12 * ((1.0 + ((0.12 * num) * ((num2) as f64).sin()))));
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut c = c.clone(); let mut lean = lean.clone(); let mut k = k.clone(); Rc::new(move |x: f64, y: f64| {cat::p((c.x + ((((((x - 320.0)) * ((lean) as f64).cos()) - (((y - 385.0)) * ((lean) as f64).sin()))) * k)), ((0.0) as f64).min(((c.y + ((((((x - 320.0)) * ((lean) as f64).sin()) + (((y - 385.0)) * ((lean) as f64).cos()))) * k))) as f64))}) };
    { let _ha591 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 306.0, 372.0, 6.0, 6.0, 0.0)));
    dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::oval(at.clone(), 330.0, 368.0, 6.0, 6.0, 0.0)));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, buddy::COAL.clone(), 12.0))), &(buddy::shape(at.clone(), false, &[306.0, 392.0, 320.0, 396.0, 334.0, 392.0, 343.0, 384.0])));
    }) as MoreFn }); wolf::add(art, (if ((num4 > 0.0)) { 2.6 } else { (-(6.5)) }), Some(saturn::BRONZE.clone()), _ha591, &[buddy::star(at.clone(), 320.0, 385.0, 96.0, 0.47, 5)]) };
}

