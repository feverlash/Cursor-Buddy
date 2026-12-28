#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;


pub fn init(art: &mut Art) {
    art.is_neona_twin = true;
    art.twin_arm = 1;
    art.arm_reach = 17.0;
    art.colours = get_palette(&("NEONA".to_string()));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    neona::adjust(art, p, act, t, moving, run, now);
    art.neona_wink = false;
    if (art.twin_holds && !(((p.clone()[(0) as usize].clone() <= -(9.0))))) {
        art.arm_reach = (17.0 + (7.0 * art.twin_close));
        { let _ha643 = art.yaw; let _ha644 = (-(26.2) + (6.0 * art.twin_close)); twins::hold(p.clone(), &mut art.twin_arm, _ha643, _ha644, (twins::height(p.clone(), moving) - 1.0)) };
        if (!(moving) && (((art.yaw) as f64).sin() > 0.3)) {
            art.neona_wink = true;
            let mut num: i32 = (1 - art.twin_arm);
            let mut num2: f64 = (25.0 + (2.0 * (((now * 5.0)) as f64).sin()));
            p[((10 + (num * 3))) as usize] = ((num2 * ((art.yaw) as f64).cos()) + (16.0 * ((art.yaw) as f64).sin()));
            p[((11 + (num * 3))) as usize] = (p.clone()[(1) as usize].clone() - 13.0);
            p[((12 + (num * 3))) as usize] = (((((if ((num == 1)) { 1 } else { (-(1)) }))) as f64) * (((16.0 * ((art.yaw) as f64).cos()) - (num2 * ((art.yaw) as f64).sin()))));
        }
    }
}

