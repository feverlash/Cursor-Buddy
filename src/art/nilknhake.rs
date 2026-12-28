#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static CREAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#F7F1EF".to_string()));
pub static FOLD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#DAD8D9".to_string()));
pub static PEACH: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FBD7CF".to_string()));
pub static COAT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#132B49".to_string()));
pub static SEAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#09162A".to_string()));
pub static BRICK: LazyLock<Brush> = LazyLock::new(|| wolf::b("#953F35".to_string()));
pub static BOOT: LazyLock<Brush> = LazyLock::new(|| wolf::b("#232323".to_string()));
pub static CHERRY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#CC2B28".to_string()));
pub static PLUM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#A385BC".to_string()));
pub static BERRY: LazyLock<Brush> = LazyLock::new(|| wolf::b("#2A63AE".to_string()));
pub static LIP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#B3252D".to_string()));
pub static WHISKER: LazyLock<Brush> = LazyLock::new(|| wolf::b("#1D2470".to_string()));

pub fn init(art: &mut Art) {
    art.shout = "NILKNHAKE!".to_string();
    buddy::measure(art, 0.138, 0.87, 511.0, 500.0, 936.0, 838.0);
    buddy::stand_square(art);
    art.head_room = 12.0;
    art.blend_head = true;
    art.round = 30.0;
    let mut array: Vec<f64> = vec![520.0, 313.0, 560.0, 320.0, 602.0, 330.0, 614.0, 342.0, 650.0, 360.0, 670.0, 388.0, 676.0, 418.0, 676.0, 418.0, 702.0, 432.0, 721.0, 465.0, 726.0, 500.0, 715.0, 540.0, 692.0, 562.0, 664.0, 571.0, 664.0, 571.0, 662.0, 600.0, 645.0, 625.0, 610.0, 647.0, 560.0, 661.0, 511.0, 665.0, 460.0, 661.0, 410.0, 647.0, 377.0, 622.0, 361.0, 595.0, 359.0, 578.0, 359.0, 578.0, 335.0, 576.0, 305.0, 560.0, 289.0, 530.0, 290.0, 495.0, 310.0, 462.0, 343.0, 442.0, 343.0, 442.0, 331.0, 415.0, 332.0, 380.0, 352.0, 350.0, 385.0, 334.0, 415.0, 336.0, 415.0, 336.0, 440.0, 322.0, 480.0, 314.0];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            array[(i) as usize] -= 511.0;
            i += 2;
        }
    }
    art.bd_outline = buddy::smooth(true, &(array.clone()));
    art.bump = 2.0;
    art.bump_y = 585.0;
    art.bump_r = 10.0;
    buddy::rings(art, &[838.0, 94.0, 818.0, 98.0, 803.0, 114.0, 740.0, 110.0, 690.0, 108.0, 645.0, 100.0]);
    buddy::legs(art, 54.0, 36.0, 50.0);
    buddy::arms(art, 405.0, 680.0, 350.0, 722.0, 32.0, 17.0);
    art.bd_skin = nilknhake::CREAM.clone();
    { let _av = nilknhake::COAT.clone(); art.arm_brush = _av.clone(); art.body_brush = _av };
    art.leg_brush = nilknhake::PEACH.clone();
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    let mut num: f64 = ((if ((act == Act::Jump)) { (((now * 14.0)) as f64).sin() } else { 0.0 }));
    if ((moving && run) && (act != Act::Play)) {
        num = (((art.bd_stride * 2.0)) as f64).sin();
        p[(1) as usize] -= (2.5 * ((((art.bd_stride) as f64).sin()) as f64).abs());
        p[(5) as usize] -= (3.5 * ((((art.bd_stride) as f64).sin()) as f64).abs());
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((7 + (i * 2))) as usize] = ((0.0) as f64).min(((p.clone()[((7 + (i * 2))) as usize].clone() * 1.3)) as f64);
                p[((12 + (i * 3))) as usize] = 30.0;
                { let _o = i; i += 1; _o };
            }
        }
    } else if moving {
        num = (0.35 * (((art.bd_stride * 2.0)) as f64).sin());
    }
    art.nilknhake_bounce += (((num - art.nilknhake_bounce)) * 0.35);
}

pub fn add_behind(art: &mut Art) {
    { let _ha412 = {  Rc::new(move |_art: &mut Art, dc: &mut DrawingContext, x: f64, y: f64, r: f64, i: i32| {
    let mut geometry: Geometry = ((if (((i % 3) == 0)) { wolf::group(&[Geometry::ellipse(cat::p((x - (r * 0.6)), y), (r * 0.7), (r * 0.7)), Geometry::ellipse(cat::p((x + (r * 0.6)), y), (r * 0.7), (r * 0.7)), Geometry::ellipse(cat::p(x, (y - (r * 0.7))), (r * 0.75), (r * 0.75))]) } else { Geometry::ellipse(cat::p(x, y), (r * 0.8), (r * 0.8)) }));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), Some(&(cat::line((if (((i % 3) == 0)) { nilknhake::FOLD.clone() } else { wolf::SNOW.clone() }), 2.4))), &(geometry.clone()));
    dc.draw_geometry(Some(&((if (((i % 3) == 0)) { nilknhake::CREAM.clone() } else { ((if (((i % 3) == 1)) { nilknhake::PLUM.clone() } else { nilknhake::BERRY.clone() })) }))), None, &(geometry.clone()));
    }) as TrailFn }; buddy::trail(art, 9, 4.4, _ha412) };
}

pub fn puff(art: &mut Art, mut y: f64) -> f64 {
    return (y - ((((0.0) as f64).max(((480.0 - y)) as f64) * 0.09) * art.nilknhake_bounce));
}

pub fn head_shapes(art: &mut Art) -> Vec<Geometry> {
    let mut outline: Vec<Point> = art.bd_outline.clone();
    let mut array: Vec<Point> = vec![Point::default(); ((outline.clone().len() as i32)) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let _ri413 = (i) as usize;
            array[_ri413] = { let _ha414 = (outline.clone()[(i) as usize].clone().x * ((1.0 - (((if ((outline.clone()[(i) as usize].clone().y < 575.0)) { 0.03 } else { 0.0 })) * art.nilknhake_bounce)))); let _ha415 = nilknhake::puff(art, outline.clone()[(i) as usize].clone().y); cat::p(_ha414, _ha415) };
            { let _o = i; i += 1; _o };
        }
    }
    art.bd_outline = array.clone();
    let mut result: Vec<Geometry> = buddy::head_shapes(art);
    art.bd_outline = outline.clone();
    return result.clone();
}

pub fn add_extras(art: &mut Art) {
    let mut lift: f64 = (((-(10.0) * art.nilknhake_bounce) - (14.0 * ((0.0) as f64).max((art.nilknhake_bounce) as f64))) - (30.0 * ((0.0) as f64).max((art.ear.clone()[(0) as usize].clone()) as f64)));
    let mut fruit: Rc<dyn Fn(f64, f64) -> Point> = buddy::side(art, 498.0, 498.0, 340.0, 0.0, 0.96, 0.0);
    let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut lift = lift.clone(); let mut fruit = fruit.clone(); Rc::new(move |x: f64, y: f64| {fruit.clone()(x, (y + lift))}) };
    wolf::add(art, 12.4, Some(nilknhake::CHERRY.clone()), None, &[buddy::oval(at.clone(), 498.0, 303.0, 53.0, 53.0, 0.0)]);
    { let _ha416 = Some({ let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, buddy::COAL.clone(), 6.0))), &(buddy::shape(at.clone(), false, &[500.0, 279.0, 499.0, 255.0, 512.0, 235.0, 538.0, 224.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(_art, buddy::COAL.clone(), 5.0))), &(buddy::shape(at.clone(), false, &[485.0, 266.0, 490.0, 276.0, 502.0, 281.0, 520.0, 278.0])));
    dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval(at.clone(), 474.0, 288.0, 7.0, 12.0, 0.5)));
    }) as MoreFn }); wolf::add(art, 12.5, None, _ha416, &[]) };
    let mut side: Rc<dyn Fn(f64, f64) -> Point> = { let _ha417 = (0.25 * art.nilknhake_bounce); buddy::side(art, 585.0, 585.0, 335.0, 0.0, 0.7, _ha417) };
    let mut tip: Rc<dyn Fn(f64, f64) -> Point> = { let mut side = side.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {side.clone()(x, { let mut _sc = _snap.clone_proj(); nilknhake::puff(&mut _sc, y) })}) };
    { let _ha418 = Some({ let mut tip = tip.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
    dc.draw_geometry(Some(&(nilknhake::FOLD.clone())), None, &(buddy::shape(tip.clone(), true, &[567.0, 282.0, 567.0, 282.0, 583.0, 282.0, 600.0, 298.0, 598.0, 318.0, 580.0, 330.0, 552.0, 326.0, 552.0, 326.0, 574.0, 324.0, 587.0, 311.0, 587.0, 295.0])));
    }) as MoreFn }); wolf::add(art, 11.9, Some(nilknhake::CREAM.clone()), _ha418, &[buddy::shape(tip.clone(), true, &[545.0, 350.0, 545.0, 322.0, 545.0, 322.0, 570.0, 324.0, 585.0, 312.0, 587.0, 296.0, 579.0, 285.0, 565.0, 280.0, 565.0, 280.0, 582.0, 275.0, 602.0, 280.0, 616.0, 297.0, 619.0, 320.0, 612.0, 355.0, 612.0, 355.0])]) };
    wolf::blend(art);
}

pub fn sprinkles(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>) {
    let mut array: Vec<Vec<f64>> = vec![vec![369.0, 342.0, 16.0], vec![423.0, 464.0, 16.0], vec![674.0, 489.0, 16.0]];
    for array2 in array.clone().iter().cloned() {
        dc.draw_geometry(Some(&(nilknhake::PLUM.clone())), None, &(buddy::oval(at.clone(), array2.clone()[(0) as usize].clone(), nilknhake::puff(art, array2.clone()[(1) as usize].clone()), array2.clone()[(2) as usize].clone(), array2.clone()[(2) as usize].clone(), 0.0)));
    }
    let mut array3: Vec<Vec<f64>> = vec![vec![322.0, 476.0, 14.0], vec![600.0, 390.0, 14.0], vec![654.0, 373.0, 14.0]];
    for array4 in array3.clone().iter().cloned() {
        dc.draw_geometry(Some(&(nilknhake::BERRY.clone())), None, &(buddy::oval(at.clone(), array4.clone()[(0) as usize].clone(), nilknhake::puff(art, array4.clone()[(1) as usize].clone()), array4.clone()[(2) as usize].clone(), array4.clone()[(2) as usize].clone(), 0.0)));
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    let mut pen: Pen = buddy::ink_fn(art, nilknhake::FOLD.clone(), 9.0);
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[342.0, 443.0, 356.0, 450.0, 362.0, 462.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[676.0, 417.0, 662.0, 424.0, 654.0, 432.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[350.0, 530.0, 344.0, 510.0, 354.0, 490.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[672.0, 530.0, 680.0, 512.0, 668.0, 490.0])));
    dc.draw_geometry(Some(&(nilknhake::PEACH.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[346.0, 505.0, 346.0, 505.0, 676.0, 505.0, 676.0, 505.0, 677.0, 530.0, 662.0, 553.0, 662.0, 553.0, 668.0, 600.0, 668.0, 700.0, 668.0, 700.0, 355.0, 700.0, 355.0, 700.0, 355.0, 600.0, 360.0, 553.0, 360.0, 553.0, 345.0, 530.0])));
    dc.draw_geometry(Some(&(nilknhake::CREAM.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[364.0, 460.0, 364.0, 460.0, 366.0, 505.0, 372.0, 516.0, 400.0, 518.0, 432.0, 506.0, 458.0, 482.0, 458.0, 482.0, 474.0, 508.0, 505.0, 517.0, 535.0, 508.0, 553.0, 482.0, 553.0, 482.0, 575.0, 508.0, 606.0, 519.0, 636.0, 517.0, 652.0, 505.0, 658.0, 460.0, 658.0, 460.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &({ let _ha419 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha420 = vec![464.0, nilknhake::puff(art, 398.0), 430.0, nilknhake::puff(art, 393.0), 395.0, nilknhake::puff(art, 410.0), 370.0, 445.0, 362.0, 490.0, 368.0, 512.0]; buddy::shape(_ha419, false, &_ha420) }));
    dc.draw_geometry(None, Some(&(pen.clone())), &({ let _ha421 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha422 = vec![552.0, nilknhake::puff(art, 397.0), 580.0, nilknhake::puff(art, 384.0), 615.0, nilknhake::puff(art, 388.0), 645.0, nilknhake::puff(art, 420.0), 658.0, 460.0, 654.0, 505.0]; buddy::shape(_ha421, false, &_ha422) }));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nilknhake::FOLD.clone(), 7.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[468.0, 448.0, 460.0, 470.0, 464.0, 494.0, 472.0, 505.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nilknhake::FOLD.clone(), 7.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[543.0, 448.0, 551.0, 470.0, 547.0, 494.0, 540.0, 505.0])));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nilknhake::FOLD.clone(), 7.0))), &({ let _ha423 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha424 = vec![418.0, nilknhake::puff(art, 336.0), 445.0, nilknhake::puff(art, 350.0), 490.0, nilknhake::puff(art, 358.0), 560.0, nilknhake::puff(art, 364.0), 612.0, nilknhake::puff(art, 346.0)]; buddy::shape(_ha423, false, &_ha424) }));
    { let _ha425 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; nilknhake::sprinkles(art, dc, _ha425) };
    let mut array: Vec<f64> = vec![-(1.0), 1.0];
    for m in array.clone().iter().cloned() {
        let mut num: f64 = (511.0 + (m * 41.0));
        let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut m = m.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::f(&mut _sc, (511.0 + (m * x)), y) }}) };
        let mut func2: Rc<dyn Fn(f64, f64) -> Point> = func.clone();
        if buddy::shows(art, num) {
            dc.draw_line(&(buddy::ink_fn(art, buddy::COAL.clone(), 7.0)), func2.clone()(46.0, 516.0), func2.clone()(33.0, 520.0));
            if !(buddy::lid(art, dc, num, 562.0, 17.0, buddy::COAL.clone(), 7.0)) {
                dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, num, 561.0, 20.0, 36.0, 0.0)));
                dc.draw_geometry(Some(&(buddy::COAL.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[(num - 14.0), 550.0, (num - 10.0), 538.0, num, 533.0, (num + 10.0), 538.0, (num + 14.0), 550.0, (num + 14.0), 573.0, (num + 10.0), 585.0, num, 589.0, (num - 10.0), 585.0, (num - 14.0), 573.0])));
                let mut num2: f64 = ((num + 1.0) + (art.look_x * 4.0));
                let mut num3: f64 = (art.look_y * 4.0);
                dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nilknhake::PLUM.clone(), 5.0))), &(wolf::poly(false, &[buddy::f(art, (num2 - 8.0), (581.0 + num3)), buddy::f(art, (num2 - 3.0), (570.0 + num3)), buddy::f(art, (num2 + 2.0), (578.0 + num3)), buddy::f(art, (num2 + 8.0), (567.0 + num3))])));
            }
        }
        dc.draw_line(&(buddy::ink_fn(art, nilknhake::WHISKER.clone(), 4.0)), func2.clone()(107.0, 571.0), func2.clone()(84.0, 578.0));
        dc.draw_line(&(buddy::ink_fn(art, nilknhake::WHISKER.clone(), 4.0)), func2.clone()(107.0, 584.0), func2.clone()(84.0, 584.0));
        dc.draw_line(&(buddy::ink_fn(art, nilknhake::WHISKER.clone(), 4.0)), func2.clone()(107.0, 598.0), func2.clone()(84.0, 590.0));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nilknhake::FOLD.clone(), 4.0))), &(buddy::shape(func2.clone(), false, &[70.0, 593.0, 63.0, 601.0, 70.0, 611.0])));
    }
    if buddy::shows(art, 511.0) {
        dc.draw_geometry(Some(&(nilknhake::PLUM.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 511.0, 571.0, 11.0, 7.0, 0.0)));
        buddy::open_mouth(art, dc, 511.0, 606.0, 13.0);
        let mut pen2: Pen = buddy::ink_fn(art, nilknhake::LIP.clone(), 5.0);
        dc.draw_geometry(None, Some(&(pen2.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[494.0, 605.0, 503.0, 609.0, 511.0, 610.0, 520.0, 609.0, 529.0, 605.0])));
        dc.draw_geometry(None, Some(&(pen2.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[495.0, 595.0, 492.0, 603.0, 483.0, 608.0])));
        dc.draw_geometry(None, Some(&(pen2.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &[527.0, 595.0, 530.0, 603.0, 540.0, 608.0])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    { let _ha426 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; nilknhake::sprinkles(art, dc, _ha426) };
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nilknhake::FOLD.clone(), 9.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }, false, &[370.0, 575.0, 420.0, 600.0, 511.0, 610.0, 605.0, 600.0, 655.0, 575.0])));
    if buddy::shows_back(art, 511.0) {
        { let _ha427 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha428 = buddy::ink_fn(art, nilknhake::COAT.clone(), 8.0); buddy::write(art, dc, _ha427, "NILK".to_string(), 500.0, 445.0, 50.0, _ha428) };
        { let _ha429 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha430 = buddy::ink_fn(art, nilknhake::COAT.clone(), 8.0); buddy::write(art, dc, _ha429, "NHAKE".to_string(), 520.0, 515.0, 50.0, _ha430) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(nilknhake::BRICK.clone())), None, &({ let _ha431 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha431, 808.0, 868.0) }));
    let mut pen: Pen = buddy::ink_fn(art, nilknhake::SEAM.clone(), 6.0);
    dc.draw_geometry(None, Some(&(pen.clone())), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, false, &[390.0, 802.0, 450.0, 811.0, 511.0, 806.0, 511.0, 806.0, 570.0, 811.0, 632.0, 802.0])));
    dc.draw_geometry(None, Some(&(pen.clone())), &(wolf::poly(false, &[buddy::t(art, 400.0, 645.0), buddy::t(art, 464.0, 731.0), buddy::t(art, 511.0, 662.0), buddy::t(art, 559.0, 731.0), buddy::t(art, 622.0, 645.0)])));
    if (art.sin > 0.0) {
        dc.draw_line(&(buddy::ink_fn(art, nilknhake::SEAM.clone(), 8.0)), buddy::t(art, 511.0, 665.0), buddy::t(art, 511.0, 806.0));
        dc.draw_line(&(buddy::ink_fn(art, nilknhake::SEAM.clone(), 4.0)), buddy::t(art, 511.0, 812.0), buddy::t(art, 511.0, 840.0));
        let mut array: Vec<f64> = vec![721.0, 750.0, 779.0];
        for py in array.clone().iter().cloned() {
            dc.draw_geometry(Some(&(wolf::SNOW.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, 529.0, py, 7.0, 7.0, 0.0)));
        }
    }
}

pub fn back_of_body(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(nilknhake::BRICK.clone())), None, &({ let _ha432 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }; buddy::cover(art, _ha432, 808.0, 868.0) }));
    dc.draw_geometry(None, Some(&(buddy::ink_fn(art, nilknhake::SEAM.clone(), 6.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::tb(&mut _sc, x, y) }) as ProjFn }, false, &[390.0, 802.0, 450.0, 809.0, 511.0, 811.0, 570.0, 809.0, 632.0, 802.0])));
    if (art.sin < 0.0) {
        dc.draw_line(&(buddy::ink_fn(art, nilknhake::SEAM.clone(), 4.0)), buddy::tb(art, 511.0, 812.0), buddy::tb(art, 511.0, 840.0));
    }
}

pub fn hand(art: &mut Art, dc: &mut DrawingContext, mut hand: Point, mut way: Vector) {
    dc.draw_geometry(Some(&(nilknhake::SEAM.clone())), None, &({ let _ha433 = art.hand_r; let _ha434 = art.hand_r; wolf::cone((hand + (way * 0.4)), _ha433, (hand - (way * 1.4)), _ha434) }));
    dc.draw_geometry(Some(&(nilknhake::PEACH.clone())), None, &({ let _ha435 = art.hand_r; let _ha436 = art.hand_r; wolf::cone((hand + (way * 0.4)), _ha435, (hand - (way * 0.6)), _ha436) }));
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    dc.draw_geometry(Some(&(nilknhake::BOOT.clone())), None, &(buddy::shoe(art, at.clone(), sole, 7.5)));
}

