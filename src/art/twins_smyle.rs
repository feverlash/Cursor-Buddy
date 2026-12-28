#![allow(dead_code, unused_imports, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, unreachable_code, clippy::all)]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use crate::wpf::*;
use super::*;


pub fn init(art: &mut Art) {
    art.is_smyle_twin = true;
    art.arm_reach = 18.0;
    art.colours = get_palette(&("SMYLE".to_string()));
}

pub fn adjust(art: &mut Art, p: &mut Vec<f64>, mut act: Act, mut t: f64, mut moving: bool, mut run: bool, mut now: f64) {
    smyle::adjust(art, p, act, t, moving, run, now);
    if (art.twin_holds && (p.clone()[(0) as usize].clone() > -(9.0))) {
        art.arm_reach = (18.0 + (2.0 * art.twin_close));
        { let _ha639 = art.yaw; let _ha640 = (30.6 - (8.0 * art.twin_close)); let _ha641 = (twins::height(p.clone(), moving) + art.rise); twins::hold(p.clone(), &mut art.twin_arm, _ha639, _ha640, _ha641) };
    }
}

