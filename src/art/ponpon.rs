#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;

pub static FUR: LazyLock<Brush> = LazyLock::new(|| wolf::b("#8D5637".to_string()));
pub static RIB: LazyLock<Brush> = LazyLock::new(|| wolf::b("#B27E58".to_string()));
pub static FOLD: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6B3A1E".to_string()));
pub static CREAM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#FAE8C8".to_string()));
pub static BLUE: LazyLock<Brush> = LazyLock::new(|| wolf::b("#1F4C9A".to_string()));
pub static BLOSSOM: LazyLock<Brush> = LazyLock::new(|| wolf::b("#E88E90".to_string()));
pub static LIP: LazyLock<Brush> = LazyLock::new(|| wolf::b("#6B4A2A".to_string()));
pub static LEAF: LazyLock<Brush> = LazyLock::new(|| wolf::b("#4FA356".to_string()));
pub static BLUSH: LazyLock<Brush> = LazyLock::new(|| ponpon::soft());
pub static RIBS: LazyLock<Vec<Vec<f64>>> = LazyLock::new(|| vec![vec![640.0, 226.0, 520.0, 236.0, 420.0, 275.0, 345.0, 345.0, 300.0, 430.0, 286.0, 500.0, 300.0, 560.0], vec![645.0, 228.0, 560.0, 260.0, 460.0, 335.0, 385.0, 410.0, 345.0, 470.0, 330.0, 540.0], vec![650.0, 229.0, 590.0, 275.0, 530.0, 340.0, 478.0, 412.0, 460.0, 500.0], vec![655.0, 230.0, 650.0, 290.0, 632.0, 350.0, 610.0, 405.0, 590.0, 480.0], vec![660.0, 232.0, 682.0, 310.0, 688.0, 390.0, 676.0, 480.0, 660.0, 540.0]]);

pub fn init(art: &mut Art) {
    art.ponpon_middle = HashMap::new();
    art.shout = "PONPON!".to_string();
    buddy::measure(art, 0.132, 0.86, 496.0, 460.0, 954.0, 822.0);
    art.head_room = 11.0;
    art.face_you = 0.4;
    art.glance = 0.0;
    art.round = 28.5;
    art.bd_outline = buddy::smooth(true, &[164.0, 222.0, 164.0, 222.0, 192.0, 288.0, 212.0, 360.0, 220.0, 420.0, 214.0, 500.0, 186.0, 570.0, 140.0, 612.0, 80.0, 640.0, 0.0, 648.0, -(90.0), 640.0, -(150.0), 610.0, -(190.0), 562.0, -(214.0), 505.0, -(216.0), 450.0, -(200.0), 390.0, -(160.0), 322.0, -(90.0), 262.0, 10.0, 230.0, 100.0, 222.0]);
    buddy::rings(art, &[822.0, 104.0, 780.0, 122.0, 730.0, 146.0, 690.0, 150.0, 640.0, 128.0]);
    buddy::legs(art, 68.0, 54.0, 58.0);
    buddy::arms(art, 385.0, 668.0, 222.0, 742.0, 30.0, 24.0);
    { let _av = ponpon::FUR.clone(); art.arm_brush = _av.clone(); art.leg_brush = _av.clone(); art.body_brush = _av.clone(); art.bd_skin = _av };
}

pub fn soft() -> Brush {
    let mut radial_gradient_brush: Brush = Brush::radial(Color::from_argb((210) as u8, (240) as u8, (168) as u8, (155) as u8), Color::from_argb((0) as u8, (240) as u8, (178) as u8, (165) as u8), &[]);
    ();
    return radial_gradient_brush.clone();
}

pub fn lean(art: &mut Art, y: f64) -> f64 {
    let key = y.to_bits();
    if let Some(&v) = art.ponpon_middle.get(&key) { return v; }
    let (mut lo, mut hi) = (1000.0_f64, -1000.0_f64);
    let n = art.bd_outline.len();
    for i in 0..n { let p = art.bd_outline[i]; let q = art.bd_outline[(i + 1) % n]; if p.y.min(q.y) <= y && p.y.max(q.y) >= y { let x = if p.y == q.y { p.x } else { p.x + (q.x - p.x) * (y - p.y) / (q.y - p.y) }; lo = lo.min(x); hi = hi.max(x); } }
    let v = (lo + hi) * 0.5; art.ponpon_middle.insert(key, v); v
}
pub fn step(art: &mut Art, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut phase: f64, mut rest: i32, mut blink: bool, mut yaw_target: f64, mut now: f64, mut dt: f64) {
    if (!(moving) && (((yaw_target) as f64).sin() > 0.9)) {
        yaw_target = (std::f64::consts::PI / 2.0);
    }
    buddy::step(art, act, t, moving, run, phase, rest, blink, yaw_target, now, dt);
    let mut num: f64 = ((if (((art.bd_go > 0.3) || (act == Act::Purr))) { (((now * 10.0)) as f64).sin() } else { ((0.25 * (((now * 1.8)) as f64).sin())) }));
    art.ponpon_curl += (((num - art.ponpon_curl)) * ((1.0 - (((((0.0 - dt)) * 14.0)) as f64).exp())));
    art.rise = ((art.bd_go * 3.0) * ((((phase) as f64).sin()) as f64).abs());
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    buddy::adjust(art, p, act, t, moving, run, now);
    if ((moving && run) && (act != Act::Play)) {
        {
            let mut i: i32 = 0;
            while (i < 2) {
                p[((10 + (i * 3))) as usize] = (6.0 * (((art.bd_stride + (((i) as f64) * std::f64::consts::PI))) as f64).cos());
                p[((11 + (i * 3))) as usize] = (-(54.0) - (7.0 * (((art.bd_stride + (((i) as f64) * std::f64::consts::PI))) as f64).sin()));
                p[((12 + (i * 3))) as usize] = 40.0;
                { let _o = i; i += 1; _o };
            }
        }
        p[(19) as usize] += (7.0 * ((art.bd_stride) as f64).sin());
    }
}

pub fn add_behind(art: &mut Art) {
    let mut list: Vec<Point> = Vec::new();
    let mut turn: f64 = ((-(1.25) * buddy::aside(art)) + (0.3 * art.ponpon_curl));
    let mut func: Rc<dyn Fn(f64, f64) -> Point> = { let mut turn = turn.clone(); let mut _snap = art.clone_proj(); Rc::new(move |u: f64, v: f64| {{ let mut _sc = _snap.clone_proj(); cat::see(&mut _sc, ((_snap.bd_b.clone()[(0) as usize].clone() - 8.0) - (u * ((turn) as f64).cos())), ((-(3.0)) as f64).min((((_snap.bd_b.clone()[(1) as usize].clone() - 1.0) - v)) as f64), (u * ((turn) as f64).sin()), 0.3) }}) };
    {
        let mut num: i32 = 0;
        while (num <= 17) {
            list.push(func.clone()(((num) as f64), 0.0));
            { let _o = num; num += 1; _o };
        }
    }
    let mut num2: f64 = (1.4 + (0.2 * art.ponpon_curl));
    {
        let mut num3: i32 = 0;
        while (num3 <= 44) {
            let mut num4: f64 = (((num3) as f64) / 44.0);
            let mut num5: f64 = (((num4 * num2) * std::f64::consts::PI) * 2.0);
            let mut num6: f64 = (11.5 - (9.0 * num4));
            list.push(func.clone()((17.0 + (num6 * ((num5) as f64).sin())), (11.5 - (num6 * ((num5) as f64).cos()))));
            { let _o = num3; num3 += 1; _o };
        }
    }
    { let _ha510 = (wolf::near(art, (-(18.0) * ((turn) as f64).cos()), (18.0 * ((turn) as f64).sin())) - 2.0); wolf::add(art, _ha510, Some(ponpon::FUR.clone()), None, &[buddy::rope(list.clone(), 3.8)]) };
}

pub fn add_extras(art: &mut Art) {
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut m: f64 = ((((if ((i != 0)) { 1 } else { (-(1)) }))) as f64);
            let mut px: f64 = (496.0 + (m * 226.0));
            let mut c: Point = buddy::fix(art, px, 503.0, -(2.0));
            let mut wide: f64 = ((0.6) as f64).max((((art.head_sin) as f64).abs()) as f64);
            let mut back: f64 = (4.0 * art.ear.clone()[(i) as usize].clone());
            let mut at: Rc<dyn Fn(f64, f64) -> Point> = { let mut px = px.clone(); let mut c = c.clone(); let mut wide = wide.clone(); let mut back = back.clone(); let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {cat::p((c.x + (((((x - px)) * 0.132) * wide) * ((((if (!(((_snap.head_sin < 0.0)))) { 1 } else { (-(1)) }))) as f64))), ((c.y + (((y - 503.0)) * 0.132)) - (back * 0.3)))}) };
            { let _ha511 = buddy::side_depth(art, px); let _ha512 = Some({ let mut m = m.clone(); let mut at = at.clone(); Rc::new(move |_art: &mut Art, dc: &mut DrawingContext| {
            if ((m > 0.0) && (_art.head_sin > 0.2)) {
                dc.draw_geometry(Some(&(ponpon::LEAF.clone())), None, &(buddy::star(at.clone(), 712.0, 553.0, 19.0, 0.35, 4)));
            }
            }) as MoreFn }); wolf::add(art, _ha511, Some(ponpon::CREAM.clone()), _ha512, &[buddy::oval(at.clone(), px, 503.0, 54.0, 84.0, (m * 0.18))]) };
            { let _o = i; i += 1; _o };
        }
    }
}

pub fn face_fn(art: &mut Art, dc: &mut DrawingContext) {
    if (art.head_sin > 0.0) {
        let mut ribs: Vec<Vec<f64>> = ponpon::RIBS.clone();
        for p in ribs.clone().iter().cloned() {
            dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ponpon::RIB.clone(), 11.0))), &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, false, &(p.clone()))));
        }
    }
    let mut geometry: Geometry = buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, true, &[496.0, 430.0, 496.0, 430.0, 472.0, 404.0, 430.0, 393.0, 382.0, 406.0, 354.0, 436.0, 346.0, 466.0, 346.0, 466.0, 318.0, 494.0, 308.0, 535.0, 326.0, 585.0, 356.0, 625.0, 370.0, 670.0, 622.0, 670.0, 636.0, 625.0, 666.0, 585.0, 684.0, 535.0, 674.0, 494.0, 646.0, 466.0, 646.0, 466.0, 638.0, 436.0, 610.0, 406.0, 562.0, 393.0, 520.0, 404.0]);
    dc.draw_geometry(Some(&(ponpon::CREAM.clone())), None, &(geometry.clone()));
    dc.push_clip(&(geometry.clone()));
    if buddy::shows(art, 360.0) {
        dc.draw_geometry(Some(&(ponpon::BLUSH.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 352.0, 560.0, 82.0, 82.0, 0.0)));
    }
    if buddy::shows(art, 632.0) {
        dc.draw_geometry(Some(&(ponpon::BLUSH.clone())), None, &(buddy::oval({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }, 640.0, 560.0, 82.0, 82.0, 0.0)));
    }
    dc.pop();
    let mut array: Vec<f64> = vec![438.0, 553.0];
    for num in array.clone().iter().cloned() {
        if (buddy::shows(art, num) && !(buddy::lid(art, dc, num, 530.0, 21.0, ponpon::BLUE.clone(), 9.0))) {
            dc.draw_geometry(Some(&(ponpon::BLUE.clone())), None, &({ let _ha513 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::f(&mut _sc, x, y) }) as ProjFn }; let _ha514 = (num + (art.look_x * 3.0)); let _ha515 = (530.0 + (art.look_y * 3.0)); buddy::oval(_ha513, _ha514, _ha515, 17.0, 22.0, 0.0) }));
        }
    }
    if buddy::shows(art, 496.0) {
        buddy::open_mouth(art, dc, 496.0, 558.0, 15.0);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ponpon::BLOSSOM.clone(), 7.0))), &(wolf::poly(false, &[buddy::f(art, 483.0, 530.0), buddy::f(art, 496.0, 543.0), buddy::f(art, 509.0, 530.0)])));
        dc.draw_line(&(buddy::ink_fn(art, ponpon::LIP.clone(), 6.0)), buddy::f(art, 496.0, 545.0), buddy::f(art, 496.0, 558.0));
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ponpon::LIP.clone(), 6.0))), &(wolf::bent(false, &[buddy::f(art, 478.0, 553.0), buddy::f(art, 496.0, 565.0), buddy::f(art, 514.0, 553.0)])));
    }
}

pub fn back_of_head(art: &mut Art, dc: &mut DrawingContext) {
    let mut ribs: Vec<Vec<f64>> = ponpon::RIBS.clone();
    for array in ribs.clone().iter().cloned() {
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ponpon::RIB.clone(), 11.0))), &(buddy::shape({ let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::k(&mut _sc, (992.0 - x), y) }}) }, false, &(array.clone()))));
        let mut list: Vec<f64> = Vec::new();
        let mut num: i32 = (array.clone().len() as i32);
        list.extend(vec![array.clone()[((num - 2)) as usize].clone(), array.clone()[((num - 1)) as usize].clone(), (496.0 + (((array.clone()[((num - 2)) as usize].clone() - 496.0)) * 0.7)), 660.0]);
        dc.draw_geometry(None, Some(&(buddy::ink_fn(art, ponpon::RIB.clone(), 11.0))), &(buddy::shape({ let mut _snap = art.clone_proj(); Rc::new(move |x: f64, y: f64| {{ let mut _sc = _snap.clone_proj(); buddy::k(&mut _sc, (992.0 - x), y) }}) }, false, &(list.clone()))));
    }
    if buddy::shows_back(art, 496.0) {
        { let _ha516 = { let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::k(&mut _sc, x, y) }) as ProjFn }; let _ha517 = buddy::ink_fn(art, buddy::COAL.clone(), 8.0); buddy::write(art, dc, _ha516, "PONPON".to_string(), 500.0, 480.0, 38.0, _ha517) };
    }
}

pub fn front(art: &mut Art, dc: &mut DrawingContext) {
    dc.draw_geometry(Some(&(ponpon::CREAM.clone())), None, &(buddy::shape({ let _s = art.clone_proj(); Rc::new(move |x, y| { let mut _sc = _s.clone_proj(); buddy::t(&mut _sc, x, y) }) as ProjFn }, true, &[405.0, 600.0, 398.0, 690.0, 410.0, 740.0, 450.0, 776.0, 500.0, 783.0, 550.0, 776.0, 592.0, 740.0, 604.0, 690.0, 596.0, 600.0])));
    if (art.sin > 0.0) {
        dc.draw_line(&(buddy::ink_fn(art, ponpon::BLOSSOM.clone(), 7.0)), buddy::t(art, 489.0, 733.0), buddy::t(art, 503.0, 746.0));
        dc.draw_line(&(buddy::ink_fn(art, ponpon::BLOSSOM.clone(), 7.0)), buddy::t(art, 503.0, 733.0), buddy::t(art, 489.0, 746.0));
    }
}

pub fn foot(art: &mut Art, dc: &mut DrawingContext, mut at: Rc<dyn Fn(f64, f64) -> Point>, mut side: i32, mut sole: f64) {
    if ((art.sin > 0.0) && (sole < 0.4)) {
        let mut point: Point = at.clone()(-(4.6), 4.0);
        let mut point2: Point = at.clone()(4.6, 4.0);
        let mut point3: Point = at.clone()(0.0, 4.0);
        dc.draw_geometry(None, Some(&(cat::line(ponpon::FOLD.clone(), 0.9))), &(wolf::bent(false, &[cat::p(point.x, (point.y - 5.6)), cat::p(point3.x, (point3.y - 8.6)), cat::p(point2.x, (point2.y - 5.6))])));
    }
}

