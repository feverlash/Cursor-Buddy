//! Pure-Rust synthesized character voices ported 100% from CursorBuddy.exe `Sounds.cs`.
#![allow(dead_code, unused_mut, unused_variables, unused_parens, non_snake_case, unused_assignments, clippy::all)]
use std::sync::{LazyLock, Mutex};
pub const RATE: u32 = 22050;
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: i32) -> Self { let mut s = (seed as u64).wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(1); if s == 0 { s = 1; } Self(s) }
    pub fn next_double(&mut self) -> f64 { let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; (x as f64) / (u64::MAX as f64) }
    pub fn next(&mut self, max: usize) -> usize { if max == 0 { 0 } else { ((self.next_double() * max as f64) as usize) % max } }
}
fn wave(s: &[f64], gain: f64) -> Vec<f32> { let mut m = 1e-9_f64; for &v in s { m = m.max(v.abs()); } s.iter().map(|&v| ((v / m) * gain) as f32).collect() }
pub fn purr_samples() -> Vec<f32> { purr() }
static VOICE_RNG: LazyLock<Mutex<Rng>> = LazyLock::new(|| Mutex::new(Rng::new(42)));
pub fn voice_samples(name: &str) -> Vec<f32> { let opts = make_voice_bank(name); let mut rng = VOICE_RNG.lock().unwrap(); let i = rng.next(opts.len()); opts[i].clone() }
fn make_voice_bank(name: &str) -> Vec<Vec<f32>> { match name {
    "FLAREY" => vec![roar(1.0, 0.8, 0.5), roar(1.18, 0.65, 0.5)],
    "JEWEL" => vec![yip(1.0), yip(1.14)],
    "METAA" => vec![boing(1.0), boing(1.2)],
    "PONPON" => vec![hoot(1.0), hoot(1.13)],
    "PERMPOON" => vec![tune(&[523.3, 659.3, 784.0, 659.3, 1046.5]), tune(&[587.3, 784.0, 880.0, 1174.7, 987.8])],
    "REXXA" => vec![roar(1.75, 0.6, 0.18), roar(2.0, 0.5, 0.18)],
    "LUNAR" => vec![quack(1.0), quack(1.15)],
    "VIMMY" => vec![buzz(1.0), buzz(1.14)],
    "MUVMUV" => vec![woof(1.0), woof(1.12)],
    "AVOCEAN" => vec![bubbles(3), bubbles(8)],
    "YUZU MUMU" => vec![duet(&[1.25, 0.8]), duet(&[0.8, 1.25])],
    "WESLEY" => vec![strum(&[196.0, 246.9, 293.7, 392.0, 493.9]), strum(&[164.8, 246.9, 329.6, 415.3, 493.9])],
    "KING MAN" => vec![roar(1.45, 0.65, 0.2), roar(1.6, 0.55, 0.2)],
    "LOOK KHUNNOO" => vec![mouse(2, 1.0), mouse(3, 1.1)],
    "NONG NOOONG" => vec![squeak(4, 0.62), squeak(3, 0.7)],
    "POLCASAN" => vec![whale(1.0), whale(1.2)],
    "TOMAFOX" => vec![cackle(1.0), cackle(1.14)],
    "TING TING" => vec![chime_2(1318.5, 1760.0), chime_2(1568.0, 2093.0)],
    "BABII" => vec![coo(1.0), coo(1.12)],
    "JUMMO" => vec![tune(&[523.3, 659.3, 784.0, 1046.5]), tune(&[784.0, 659.3, 784.0, 1046.5])],
    "NILKNHAKE" => vec![slurp(1.0), slurp(1.15)],
    "PAODY" => vec![pops(&[1.0, 1.26, 1.5]), pops(&[1.5, 1.26, 1.5, 2.0])],
    "RENJIN" => vec![kiai(1.0), kiai(1.12)],
    "SAMRUAY" => vec![coins(4, 1), coins(6, 2)],
    "CERI" => vec![twinkle(1.0), twinkle(1.189)],
    "JAIDEE" => vec![whistle(1.0), whistle(1.12)],
    "MOMO" => vec![honk(1.0, 2), honk(1.15, 3)],
    "MR. SATURNWORLD" => vec![theremin(1.0), theremin(1.26)],
    "NEONA" => vec![synth(&[110.0, 110.0, 164.8, 220.0]), synth(&[98.0, 146.8, 196.0, 146.8])],
    "SMYLE" => vec![weather(1046.5, 1), weather(1174.7, 2)],
    "SMYLE-NEONA" => vec![twins(1.0, 1.26), twins(1.33, 1.06)],
    "LUME" => vec![charm(1.0), charm(1.12)],
    "GUINZLY" => vec![bounce(1.0), bounce(1.12)],
    "ANY" => vec![chime(&[1046.5, 1318.5, 1568.0, 2093.0]), chime(&[1174.7, 1568.0, 1760.0, 2349.3])],
    "DOMIIA" => vec![riff(110.0, 130.8), riff(98.0, 146.8)],
    "LYKYOU" => vec![howl(1.0, 1.25), howl(1.12, 1.1)],
    _ => vec![meow(1.0, 0.55), meow(1.15, 0.42), meow(0.88, 0.68)],
} }
fn roar(pitch: f64, seconds: f64, breath: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (((((22050.0 * seconds))) as i32)) as usize];
    let mut random: Rng = Rng::new(11);
    let mut num: f64 = 0.0;
    let mut num2: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num3: f64 = (((i) as f64) / (((array.clone().len() as i32)) as f64));
            let mut num4: f64 = (((i) as f64) / 22050.0);
            let mut num5: f64 = ((pitch * (((150.0 + (130.0 * (((std::f64::consts::PI * ((num3) as f64).powf((0.6) as f64))) as f64).sin())) - (50.0 * num3)))) * ((1.0 + (0.05 * ((((std::f64::consts::PI * 54.0) * num4)) as f64).sin()))));
            num += (((std::f64::consts::PI * 2.0) * num5) / 22050.0);
            let mut num6: f64 = (500.0 + (700.0 * (((std::f64::consts::PI * num3)) as f64).sin()));
            let mut num7: f64 = 0.0;
            {
                let mut j: i32 = 1;
                while (j <= 14) {
                    num7 += ((((num * ((j) as f64))) as f64).sin() * ((peak((num5 * ((j) as f64)), (num6 * ((pitch) as f64).sqrt()), 450.0) + (0.25 / ((j) as f64)))));
                    { let _o = j; j += 1; _o };
                }
            }
            num2 += (0.35 * ((((random.next_double() * 2.0) - 1.0) - num2)));
            array[(i) as usize] = (((((((num7 * 0.9)).tanh() * ((0.75 + (0.25 * ((((std::f64::consts::PI * 62.0) * num4)) as f64).sin())))) + ((breath * 1.6) * num2))) * ((1.0) as f64).min(((num3 * 14.0)) as f64)) * (((1.0 - num3)) as f64).powf((0.7) as f64));
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.42);
}
fn yip(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (11025) as usize];
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = (((((0.21 * ((i) as f64)) * 22050.0))) as i32);
            let mut num2: i32 = 3748;
            let mut num3: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while (j < num2) {
                    let mut num4: f64 = (((j) as f64) / ((num2) as f64));
                    let mut num5: f64 = ((pitch * ((1.0 + (0.1 * ((i) as f64))))) * ((620.0 + (620.0 * (((std::f64::consts::PI * ((num4) as f64).powf((0.55) as f64))) as f64).sin()))));
                    num3 += (((std::f64::consts::PI * 2.0) * num5) / 22050.0);
                    array[((num + j)) as usize] += (((((((num3) as f64).sin() + (0.45 * (((2.0 * num3)) as f64).sin())) + (0.2 * (((3.0 * num3)) as f64).sin()))) * ((1.0) as f64).min(((num4 * 12.0)) as f64)) * ((1.0 - num4)));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.34);
}
fn charm(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (20947) as usize];
    let mut num: i32 = 4410;
    let mut num2: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < num) {
            let mut num3: f64 = (((i) as f64) / ((num) as f64));
            let mut num4: f64 = (pitch * ((430.0 + (520.0 * (((std::f64::consts::PI * ((num3) as f64).powf((0.7) as f64))) as f64).sin()))));
            num2 += (((std::f64::consts::PI * 2.0) * num4) / 22050.0);
            array[(i) as usize] = (((((((num2) as f64).sin() + (0.5 * (((2.0 * num2)) as f64).sin())) + (0.25 * (((3.0 * num2)) as f64).sin()))) * ((1.0) as f64).min(((num3 * 12.0)) as f64)) * ((1.0 - num3)));
            { let _o = i; i += 1; _o };
        }
    }
    let mut array2: Vec<f64> = vec![1046.5, 1318.5, 1568.0];
    {
        let mut j: i32 = 0;
        while (j < 3) {
            let mut num5: i32 = ((((((0.22 + (0.09 * ((j) as f64)))) * 22050.0))) as i32);
            {
                let mut k: i32 = num5;
                while (k < (array.clone().len() as i32)) {
                    let mut num6: f64 = (((((k - num5))) as f64) / 22050.0);
                    let mut num7: f64 = ((((std::f64::consts::PI * 2.0) * array2.clone()[(j) as usize].clone()) * pitch) * num6);
                    let mut num8: f64 = ((1.0) as f64).min(((((((((array.clone().len() as i32) - 1) - k))) as f64) / 2646.0)) as f64);
                    array[(k) as usize] += ((((0.42 * num8) * ((1.0) as f64).min(((num6 * 250.0)) as f64)) * (((-(7.0) * num6)) as f64).exp()) * ((((num7) as f64).sin() + (0.25 * (((2.0 * num7)) as f64).sin()))));
                    { let _o = k; k += 1; _o };
                }
            }
            { let _o = j; j += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.34);
}
fn boing(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (17640) as usize];
    let mut num: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num2: f64 = (((i) as f64) / 22050.0);
            let mut num3: f64 = ((pitch * ((230.0 + (520.0 * ((1.0) as f64).min(((num2 / 0.35)) as f64))))) * ((1.0 + ((0.16 * (((-(4.0) * num2)) as f64).exp()) * ((((std::f64::consts::PI * 34.0) * num2)) as f64).sin()))));
            num += (((std::f64::consts::PI * 2.0) * num3) / 22050.0);
            array[(i) as usize] = ((((((num) as f64).sin() + (0.3 * (((2.0 * num)) as f64).sin()))) * ((1.0) as f64).min(((num2 * 80.0)) as f64)) * (((-(6.0) * num2)) as f64).exp());
            let mut num4: f64 = (num2 - 0.28);
            if (num4 > 0.0) {
                let mut num5: f64 = ((1.0) as f64).min(((((0.8 - num2)) * 12.0)) as f64);
                array[(i) as usize] += ((((0.3 * num5) * ((1.0) as f64).min(((num4 * 400.0)) as f64)) * (((-(8.0) * num4)) as f64).exp()) * (((((((std::f64::consts::PI * 4186.0) * pitch) * num4)) as f64).sin() + (0.7 * (((((std::f64::consts::PI * 6272.0) * pitch) * num4)) as f64).sin()))));
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.36);
}
fn hoot(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (18742) as usize];
    {
        let mut i: i32 = 0;
        while (i < 4) {
            let mut flag: bool = (i >= 2);
            let mut num: i32 = (((((((0.19 * ((i) as f64)) + 0.02)) * 22050.0))) as i32);
            let mut num2: i32 = ((((((if flag { 0.15 } else { 0.13 })) * 22050.0))) as i32);
            let mut num3: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while (j < num2) {
                    let mut num4: f64 = (((j) as f64) / ((num2) as f64));
                    let mut num5: f64 = (pitch * ((if flag { ((640.0 + (260.0 * (((std::f64::consts::PI * num4)) as f64).sin()))) } else { ((400.0 + (170.0 * (((std::f64::consts::PI * num4)) as f64).sin()))) })));
                    num3 += (((std::f64::consts::PI * 2.0) * num5) / 22050.0);
                    array[((num + j)) as usize] += (((((((num3) as f64).sin() + (((if flag { 0.7 } else { 0.15 })) * (((2.0 * num3)) as f64).sin())) + (((if flag { 0.45 } else { 0.05 })) * (((3.0 * num3)) as f64).sin()))) * ((1.0) as f64).min(((num4 * 9.0)) as f64)) * (((1.0 - num4)) as f64).powf((0.6) as f64));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.36);
}
fn tune(notes: &[f64]) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (29767) as usize];
    {
        let mut i: i32 = 0;
        while (i < (notes.len() as i32)) {
            let mut num: i32 = (((((((i) as f64) * 0.15) * 22050.0))) as i32);
            {
                let mut j: i32 = num;
                while (j < (array.clone().len() as i32)) {
                    let mut num2: f64 = (((((j - num))) as f64) / 22050.0);
                    let mut num3: f64 = (((std::f64::consts::PI * 2.0) * notes[(i) as usize].clone()) * num2);
                    let mut num4: f64 = ((1.0) as f64).min((((((((array.clone().len() as i32) - j))) as f64) / 3307.5)) as f64);
                    array[(j) as usize] += (((num4 * ((1.0) as f64).min(((num2 * 200.0)) as f64)) * (((-(4.5) * num2)) as f64).exp()) * (((num3 + ((1.1 * (((-(9.0) * num2)) as f64).exp()) * (((2.0 * num3)) as f64).sin()))) as f64).sin());
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.34);
}
fn squeak(count: i32, pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (((((22050.0 * ((0.12 + (0.13 * ((count) as f64))))))) as i32)) as usize];
    {
        let mut i: i32 = 0;
        while (i < count) {
            let mut num: i32 = (((((0.13 * ((i) as f64)) * 22050.0))) as i32);
            let mut num2: i32 = 2425;
            let mut num3: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while (j < num2) {
                    let mut num4: f64 = (((j) as f64) / ((num2) as f64));
                    let mut num5: f64 = (pitch * (((1500.0 + (80.0 * ((i) as f64))) + (700.0 * ((((std::f64::consts::PI * num4) * 0.8)) as f64).sin()))));
                    num3 += (((std::f64::consts::PI * 2.0) * num5) / 22050.0);
                    array[((num + j)) as usize] += ((((((num3) as f64).sin() + (0.35 * (((num3 * 2.0)) as f64).sin())) + (0.12 * (((num3 * 3.0)) as f64).sin()))) * (((std::f64::consts::PI * ((num4) as f64).powf((0.6) as f64))) as f64).sin());
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.24);
}
fn sing(array: &mut Vec<f64>, from: f64, seconds: f64, pitch: &dyn Fn(f64) -> f64, low: &[f64], high: &[f64], breath: f64) {
    let mut num: i32 = ((((from * 22050.0))) as i32);
    let mut num2: i32 = ((((((seconds * 22050.0))) as i32)) as i32).min((((array.clone().len() as i32) - num)) as i32);
    let mut num3: f64 = 0.0;
    let mut array2: Vec<f64> = vec![0.0; (4) as usize];
    let mut random: Rng = Rng::new(7);
    {
        let mut i: i32 = 0;
        while (i < num2) {
            let mut num4: f64 = (((i) as f64) / ((num2) as f64));
            num3 = (((num3 + (pitch.clone()(num4) / 22050.0))) % 1.0);
            let mut num5: f64 = ((1.0 - (2.0 * num3)) + (breath * (((random.next_double() * 2.0) - 1.0))));
            let mut num6: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while (j < 2) {
                    let mut array3: &[f64] = ((if ((j == 0)) { low.clone() } else { high.clone() }));
                    let mut num7: f64 = ((((-(std::f64::consts::PI) * ((if ((j == 0)) { 110.0 } else { 170.0 }))) / 22050.0)) as f64).exp();
                    let mut num8: f64 = ((2.0 * num7) * (((((std::f64::consts::PI * 2.0) * ((array3.clone()[(0) as usize].clone() + (((array3.clone()[(1) as usize].clone() - array3.clone()[(0) as usize].clone())) * num4)))) / 22050.0)) as f64).cos());
                    let mut num9: f64 = (((num5 * ((1.0 - num7))) + (num8 * array2.clone()[((j * 2)) as usize].clone())) - ((num7 * num7) * array2.clone()[(((j * 2) + 1)) as usize].clone()));
                    array2[(((j * 2) + 1)) as usize] = array2.clone()[((j * 2)) as usize].clone();
                    array2[((j * 2)) as usize] = num9;
                    num6 += (num9 * ((if ((j == 0)) { 1.0 } else { 0.7 })));
                    { let _o = j; j += 1; _o };
                }
            }
            array[((num + i)) as usize] += ((num6 * ((1.0) as f64).min(((num4 / 0.06)) as f64)) * ((1.0) as f64).min(((((1.0 - num4)) / 0.3)) as f64));
            { let _o = i; i += 1; _o };
        }
    }
}
fn coo(high: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (18742) as usize];
    sing(&mut array, 0.0, 0.26, &|t: f64| (high * ((390.0 + (60.0 * (((std::f64::consts::PI * t)) as f64).sin())))), &(vec![850.0, 700.0]), &(vec![1700.0, 1300.0]), 0.04);
    sing(&mut array, 0.3, 0.5, &|t: f64| (high * ((360.0 + (190.0 * (((std::f64::consts::PI * ((t) as f64).powf((0.8) as f64))) as f64).sin())))), &(vec![380.0, 460.0]), &(vec![900.0, 1050.0]), 0.04);
    return wave(&(array.clone()), 0.32);
}
fn twins(one: f64, other: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (25357) as usize];
    let mut low: Vec<f64> = vec![420.0, 760.0];
    let mut high: Vec<f64> = vec![1900.0, 1500.0];
    sing(&mut array, 0.0, 0.24, &|t: f64| (one * ((400.0 + (90.0 * (((std::f64::consts::PI * t)) as f64).sin())))), &(low.clone()), &(high.clone()), 0.04);
    sing(&mut array, 0.27, 0.24, &|t: f64| (other * ((400.0 + (90.0 * (((std::f64::consts::PI * t)) as f64).sin())))), &(low.clone()), &(high.clone()), 0.04);
    sing(&mut array, 0.56, 0.55, &|t: f64| (one * ((420.0 + (130.0 * (((std::f64::consts::PI * ((t) as f64).powf((0.8) as f64))) as f64).sin())))), &(low.clone()), &(high.clone()), 0.04);
    sing(&mut array, 0.56, 0.55, &|t: f64| (other * ((420.0 + (130.0 * (((std::f64::consts::PI * ((t) as f64).powf((0.8) as f64))) as f64).sin())))), &(low.clone()), &(high.clone()), 0.04);
    return wave(&(array.clone()), 0.32);
}
fn kiai(high: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (12127) as usize];
    sing(&mut array, 0.0, 0.14, &|t: f64| (high * ((230.0 + (90.0 * t)))), &(vec![330.0, 600.0]), &(vec![2300.0, 1700.0]), 0.15);
    sing(&mut array, 0.1, 0.36, &|t: f64| (high * ((340.0 - ((110.0 * t) * t)))), &(vec![780.0, 700.0]), &(vec![1350.0, 1200.0]), 0.25);
    return wave(&(array.clone()), 0.34);
}
fn slurp(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (16537) as usize];
    let mut random: Rng = Rng::new(11);
    let mut num: f64 = 0.0;
    let mut num2: f64 = 0.0;
    let mut num3: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num4: f64 = (((i) as f64) / (((array.clone().len() as i32)) as f64));
            let mut num5: f64 = (pitch * ((500.0 + ((900.0 * num4) * num4))));
            let mut num6: f64 = 0.975;
            let mut num7: f64 = ((((random.next_double() * 2.0) - 1.0) + (((2.0 * num6) * (((((std::f64::consts::PI * 2.0) * num5) / 22050.0)) as f64).cos()) * num)) - ((num6 * num6) * num2));
            num2 = num;
            num = num7;
            num3 += (((18.0 + (16.0 * num4))) / 22050.0);
            let mut num8: f64 = (0.25 + (0.75 * (((((((std::f64::consts::PI * num3)) as f64).sin()) as f64).abs()) as f64).powf((1.5) as f64)));
            array[(i) as usize] = (((num7 * num8) * ((1.0) as f64).min(((num4 / 0.08)) as f64)) * ((1.0) as f64).min(((((1.0 - num4)) / 0.12)) as f64));
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.26);
}
fn pops(pitches: &[f64]) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (((((22050.0 * ((0.1 + (0.16 * (((pitches.len() as i32)) as f64))))))) as i32)) as usize];
    {
        let mut i: i32 = 0;
        while (i < (pitches.len() as i32)) {
            let mut num: i32 = (((((0.16 * ((i) as f64)) * 22050.0))) as i32);
            let mut num2: i32 = 2425;
            let mut num3: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while (j < num2) {
                    let mut num4: f64 = (((j) as f64) / ((num2) as f64));
                    num3 += ((((std::f64::consts::PI * 2.0) * pitches[(i) as usize].clone()) * ((330.0 + (520.0 * ((1.0) as f64).min(((num4 / 0.45)) as f64))))) / 22050.0);
                    array[((num + j)) as usize] += ((((((num3) as f64).sin() + (0.25 * (((num3 * 2.0)) as f64).sin()))) * ((1.0) as f64).min(((num4 / 0.04)) as f64)) * (((1.0 - num4)) as f64).powf((1.8) as f64));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.32);
}
fn twinkle(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![1.0, 1.125, 1.25, 1.5, 1.667, 2.0, 2.25, 2.5];
    let mut array2: Vec<f64> = vec![0.0; (22050) as usize];
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num: i32 = (((((0.055 * ((i) as f64)) * 22050.0))) as i32);
            {
                let mut j: i32 = 0;
                while ((num + j) < (array2.clone().len() as i32)) {
                    let mut num2: f64 = (((j) as f64) / 22050.0);
                    let mut num3: f64 = ((1.0) as f64).min(((((((((array2.clone().len() as i32) - num) - j))) as f64) / 2205.0)) as f64);
                    let mut num4: f64 = ((((std::f64::consts::PI * 2637.0) * pitch) * array.clone()[(i) as usize].clone()) * num2);
                    array2[((num + j)) as usize] += (((num3 * ((1.0) as f64).min(((num2 * 400.0)) as f64)) * (((-(9.0) * num2)) as f64).exp()) * ((((num4) as f64).sin() + ((0.3 * (((num4 * 2.76)) as f64).sin()) * (((-(14.0) * num2)) as f64).exp()))));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array2.clone()), 0.28);
}
fn whistle(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (16537) as usize];
    let mut random: Rng = Rng::new(5);
    let mut num: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num2: f64 = (((i) as f64) / 22050.0);
            let mut flag: bool = (num2 > 0.24);
            let mut num3: f64 = ((if flag { ((((num2 - 0.24)) / 0.5)) } else { ((num2 / 0.2)) }));
            let mut num4: f64 = ((if flag { (((1500.0 + (420.0 * (((num3 * 4.4)) as f64).cos())) + (14.0 * (((num2 * 38.0)) as f64).sin()))) } else { ((1250.0 + (650.0 * num3))) }));
            num += ((((std::f64::consts::PI * 2.0) * pitch) * num4) / 22050.0);
            let mut num5: f64 = ((if (((num3 > 1.0) || (num3 < 0.0))) { 0.0 } else { ((((1.0) as f64).min(((num3 / 0.12)) as f64) * ((1.0) as f64).min(((((1.0 - num3)) / 0.25)) as f64))) }));
            array[(i) as usize] = (num5 * (((((num) as f64).sin() + (0.05 * (((num * 2.0)) as f64).sin())) + (0.05 * (((random.next_double() * 2.0) - 1.0))))));
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.26);
}
fn honk(pitch: f64, count: i32) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (((((22050.0 * ((0.08 + (0.2 * ((count) as f64))))))) as i32)) as usize];
    {
        let mut i: i32 = 0;
        while (i < count) {
            let mut high: f64 = (pitch * ((if ((i == (count - 1))) { 1.0 } else { 1.12 })));
            sing(&mut array, (0.2 * ((i) as f64)), 0.18, &|t: f64| (high * ((300.0 + (45.0 * (((std::f64::consts::PI * ((1.0) as f64).min(((t * 1.4)) as f64))) as f64).sin())))), &(vec![620.0, 560.0]), &(vec![1500.0, 1350.0]), 0.06);
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.3);
}
fn theremin(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (23152) as usize];
    let mut num: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < (array.clone().len() as i32)) {
            let mut num2: f64 = (((i) as f64) / (((array.clone().len() as i32)) as f64));
            let mut num3: f64 = (pitch * (((392.0 + (330.0 * (((std::f64::consts::PI * ((num2) as f64).powf((0.75) as f64))) as f64).sin())) + (70.0 * num2))));
            num3 *= (1.0 + ((0.03 * ((1.0) as f64).min(((num2 * 4.0)) as f64)) * ((((((((i) as f64) / 22050.0) * std::f64::consts::PI) * 2.0) * 6.5)) as f64).sin()));
            num += (((std::f64::consts::PI * 2.0) * num3) / 22050.0);
            array[(i) as usize] = ((((1.0) as f64).min(((num2 / 0.1)) as f64) * ((1.0) as f64).min(((((1.0 - num2)) / 0.3)) as f64)) * (((((num) as f64).sin() + (0.22 * (((num * 2.0)) as f64).sin())) + (0.08 * (((num * 3.0)) as f64).sin()))));
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.26);
}
fn synth(notes: &[f64]) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (((((22050.0 * ((0.25 + (0.15 * (((notes.len() as i32)) as f64))))))) as i32)) as usize];
    let mut random: Rng = Rng::new(3);
    {
        let mut i: i32 = 0;
        while (i < (notes.len() as i32)) {
            let mut num: i32 = (((((0.15 * ((i) as f64)) * 22050.0))) as i32);
            let mut num2: f64 = 0.0;
            let mut num3: f64 = 0.0;
            let mut num4: i32 = ((((array.clone().len() as i32) - num)) as i32).min((((((22050.0 * ((if ((i == ((notes.len() as i32) - 1))) { 0.38 } else { 0.17 }))))) as i32)) as i32);
            {
                let mut j: i32 = 0;
                while (j < num4) {
                    let mut num5: f64 = (((j) as f64) / ((num4) as f64));
                    num3 = (((num3 + ((notes[(i) as usize].clone() * 2.0) / 22050.0))) % 1.0);
                    let mut num6: f64 = ((1.0 - (2.0 * num3)) + ((if ((num3 < 0.5)) { 0.5 } else { (-(0.5)) })));
                    num2 += (((num6 - num2)) * ((0.08 + (0.4 * (((-(7.0) * num5)) as f64).exp()))));
                    let mut num7: f64 = ((if ((j < 367)) { (((0.35 * (((random.next_double() * 2.0) - 1.0))) * ((((((-(j))) as f64) * 0.012)) as f64).exp())) } else { 0.0 }));
                    array[((num + j)) as usize] += ((((num2 + num7)) * ((1.0) as f64).min(((num5 / 0.02)) as f64)) * (((1.0 - num5)) as f64).powf((0.8) as f64));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.26);
}
fn weather(high: f64, seed: i32) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (33075) as usize];
    let mut random: Rng = Rng::new(seed);
    let mut num: f64 = 0.0;
    let mut num2: f64 = 0.0;
    let mut num3: i32 = 16537;
    {
        let mut i: i32 = 0;
        while (i < num3) {
            let mut num4: f64 = (((i) as f64) / ((num3) as f64));
            num += (((((random.next_double() * 2.0) - 1.0) - num)) * 0.07);
            num2 += (((num - num2)) * 0.12);
            array[(i) as usize] = ((((9.0 * num2) * ((1.0) as f64).min(((num4 / 0.04)) as f64)) * (((1.0 - num4)) as f64).powf((1.3) as f64)) * ((0.7 + (0.3 * (((num4 * 26.0)) as f64).sin()))));
            { let _o = i; i += 1; _o };
        }
    }
    let mut array2: Vec<f64> = vec![1.0, 1.25, 1.5];
    {
        let mut j: i32 = 0;
        while (j < 3) {
            let mut num5: i32 = ((((22050.0 * ((0.6 + (0.11 * ((j) as f64))))))) as i32);
            {
                let mut k: i32 = 0;
                while ((num5 + k) < (array.clone().len() as i32)) {
                    let mut num6: f64 = (((k) as f64) / 22050.0);
                    let mut num7: f64 = ((1.0) as f64).min(((((((((array.clone().len() as i32) - num5) - k))) as f64) / 2646.0)) as f64);
                    array[((num5 + k)) as usize] += ((((0.9 * num7) * ((1.0) as f64).min(((num6 * 300.0)) as f64)) * (((-(5.0) * num6)) as f64).exp()) * ((((((std::f64::consts::PI * 2.0) * high) * array2.clone()[(j) as usize].clone()) * num6)) as f64).sin());
                    { let _o = k; k += 1; _o };
                }
            }
            { let _o = j; j += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.32);
}
fn coins(count: i32, seed: i32) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (((((22050.0 * ((0.45 + (0.11 * ((count) as f64))))))) as i32)) as usize];
    let mut random: Rng = Rng::new(seed);
    {
        let mut i: i32 = 0;
        while (i < count) {
            let mut num: i32 = (((((((0.1 * ((i) as f64)) + (0.03 * random.next_double()))) * 22050.0))) as i32);
            let mut num2: f64 = (2300.0 + (900.0 * random.next_double()));
            {
                let mut j: i32 = 0;
                while ((num + j) < (array.clone().len() as i32)) {
                    let mut num3: f64 = (((j) as f64) / 22050.0);
                    let mut num4: f64 = ((((((((std::f64::consts::PI * 2.0) * num2) * num3)) as f64).sin() * (((((0.0 - num3)) * 11.0)) as f64).exp()) + ((0.6 * ((((((std::f64::consts::PI * 2.0) * num2) * 1.53) * num3)) as f64).sin()) * (((((0.0 - num3)) * 16.0)) as f64).exp())) + ((0.35 * ((((((std::f64::consts::PI * 2.0) * num2) * 2.31) * num3)) as f64).sin()) * (((((0.0 - num3)) * 24.0)) as f64).exp()));
                    array[((num + j)) as usize] += ((num4 * ((1.0) as f64).min(((num3 * 900.0)) as f64)) * ((1.0) as f64).min(((((((((array.clone().len() as i32) - num) - j))) as f64) / 2205.0)) as f64));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.32);
}
fn mouse(count: i32, pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (((((22050.0 * ((0.06 + (0.17 * ((count) as f64))))))) as i32)) as usize];
    {
        let mut i: i32 = 0;
        while (i < count) {
            let mut num: i32 = (((((0.17 * ((i) as f64)) * 22050.0))) as i32);
            let mut num2: i32 = 2866;
            let mut num3: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while (j < num2) {
                    let mut num4: f64 = (((j) as f64) / ((num2) as f64));
                    let mut num5: f64 = ((1.0) as f64).min(((num4 / 0.22)) as f64);
                    let mut num6: f64 = (pitch * ((((2500.0 + (1500.0 * ((((num5 * std::f64::consts::PI) / 2.0)) as f64).sin())) - (900.0 * ((num4) as f64).powf((3.0) as f64))) + (90.0 * (((((std::f64::consts::PI * 84.0) * num4) * 0.13)) as f64).sin()))));
                    num3 += (((std::f64::consts::PI * 2.0) * num6) / 22050.0);
                    let mut num7: f64 = (((1.0) as f64).min(((num4 / 0.05)) as f64) * (((1.0 - num4)) as f64).powf((0.6) as f64));
                    array[((num + j)) as usize] += (((((num3) as f64).sin() + (0.22 * (((num3 * 2.0)) as f64).sin()))) * num7);
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.2);
}
fn whale(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (33075) as usize];
    let mut num: i32 = 23152;
    let mut num2: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < num) {
            let mut num3: f64 = (((i) as f64) / ((num) as f64));
            let mut num4: f64 = (pitch * (((300.0 + (420.0 * (((((std::f64::consts::PI * ((num3) as f64).powf((1.5) as f64))) as f64).sin()) as f64).powf((2.0) as f64))) + (14.0 * ((((std::f64::consts::PI * 12.0) * num3)) as f64).sin()))));
            num2 += (((std::f64::consts::PI * 2.0) * num4) / 22050.0);
            let mut num5: f64 = ((((((num2) as f64).sin() + (0.3 * (((num2 * 2.0)) as f64).sin())) + (0.1 * (((num2 * 3.0)) as f64).sin()))) * (((((std::f64::consts::PI * num3)) as f64).sin()) as f64).powf((0.8) as f64));
            array[(i) as usize] += num5;
            {
                let mut j: i32 = 1;
                while (j <= 3) {
                    let mut num6: i32 = (i + (((((0.14 * ((j) as f64)) * 22050.0))) as i32));
                    if (num6 < (array.clone().len() as i32)) {
                        array[(num6) as usize] += (num5 * ((0.4) as f64).powf((j) as f64));
                    }
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.3);
}
fn cackle(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (17640) as usize];
    {
        let mut i: i32 = 0;
        while (i < 5) {
            bark(&mut array, (0.14 * ((i) as f64)), 0.12, (pitch * ((1.75 - (0.13 * ((i) as f64))))));
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.32);
}
fn chime_2(first: f64, second: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (26460) as usize];
    let mut array2: Vec<f64> = vec![first, second];
    let mut array3: Vec<f64> = vec![1.0, 2.76, 5.4];
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = (((((0.22 * ((i) as f64)) * 22050.0))) as i32);
            {
                let mut j: i32 = 0;
                while ((num + j) < (array.clone().len() as i32)) {
                    let mut num2: f64 = (((j) as f64) / 22050.0);
                    let mut num3: f64 = 0.0;
                    {
                        let mut k: i32 = 0;
                        while (k < 3) {
                            num3 += ((((((((std::f64::consts::PI * 2.0) * array2.clone()[(i) as usize].clone()) * array3.clone()[(k) as usize].clone()) * num2)) as f64).sin() * (((((0.0 - num2)) * ((4.5 + (5.0 * ((k) as f64)))))) as f64).exp()) / ((1.0 + (1.6 * ((k) as f64)))));
                            { let _o = k; k += 1; _o };
                        }
                    }
                    array[((num + j)) as usize] += ((num3 * ((1.0) as f64).min(((num2 * 400.0)) as f64)) * ((1.0) as f64).min(((((((((array.clone().len() as i32) - num) - j))) as f64) / 4410.0)) as f64));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.24);
}
fn quack(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (12127) as usize];
    {
        let mut i: i32 = 0;
        while (i < 2) {
            let mut num: i32 = (((((0.25 * ((i) as f64)) * 22050.0))) as i32);
            let mut num2: i32 = ((((((0.2 + (0.05 * ((i) as f64)))) * 22050.0))) as i32);
            let mut num3: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while (j < num2) {
                    let mut num4: f64 = (((j) as f64) / ((num2) as f64));
                    let mut num5: f64 = (pitch * (((300.0 - (70.0 * num4)) + (40.0 * (((std::f64::consts::PI * ((1.0) as f64).min(((num4 * 3.0)) as f64))) as f64).sin()))));
                    num3 += (((std::f64::consts::PI * 2.0) * num5) / 22050.0);
                    let mut num6: f64 = 0.0;
                    {
                        let mut k: i32 = 1;
                        while (k <= 16) {
                            num6 += ((((num3 * ((k) as f64))) as f64).sin() * (((peak((num5 * ((k) as f64)), 1150.0, 330.0) + (0.6 * peak((num5 * ((k) as f64)), 2300.0, 420.0))) + (0.1 / ((k) as f64)))));
                            { let _o = k; k += 1; _o };
                        }
                    }
                    array[((num + j)) as usize] += ((num6 * ((1.0) as f64).min(((num4 * 16.0)) as f64)) * (((1.0 - num4)) as f64).powf((0.7) as f64));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.34);
}
fn buzz(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (18742) as usize];
    let mut num: f64 = 0.0;
    let mut num2: i32 = 12789;
    {
        let mut i: i32 = 0;
        while (i < num2) {
            let mut num3: f64 = (((i) as f64) / ((num2) as f64));
            let mut num4: f64 = (pitch * (((215.0 + (45.0 * (((std::f64::consts::PI * num3)) as f64).sin())) + (9.0 * ((((std::f64::consts::PI * 26.0) * num3)) as f64).sin()))));
            num += (((std::f64::consts::PI * 2.0) * num4) / 22050.0);
            let mut num5: f64 = 0.0;
            {
                let mut j: i32 = 1;
                while (j <= 9) {
                    num5 += ((((num * ((j) as f64))) as f64).sin() / ((j) as f64));
                    { let _o = j; j += 1; _o };
                }
            }
            array[(i) as usize] = ((0.45 * num5) * (((std::f64::consts::PI * num3)) as f64).sin());
            { let _o = i; i += 1; _o };
        }
    }
    bark(&mut array, 0.6, 0.18, (pitch * 1.5));
    return wave(&(array.clone()), 0.32);
}
fn woof(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (12127) as usize];
    bark(&mut array, 0.0, 0.19, pitch);
    bark(&mut array, 0.27, 0.23, (pitch * 1.06));
    return wave(&(array.clone()), 0.4);
}
fn bark(into: &mut Vec<f64>, start: f64, seconds: f64, pitch: f64) {
    let mut num: i32 = ((((start * 22050.0))) as i32);
    let mut num2: i32 = ((((seconds * 22050.0))) as i32);
    let mut random: Rng = Rng::new(9);
    let mut num3: f64 = 0.0;
    let mut num4: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while ((i < num2) && ((num + i) < (into.clone().len() as i32))) {
            let mut num5: f64 = (((i) as f64) / ((num2) as f64));
            let mut num6: f64 = (pitch * (((330.0 + (230.0 * (((std::f64::consts::PI * ((num5) as f64).powf((0.5) as f64))) as f64).sin())) - (60.0 * num5))));
            num3 += (((std::f64::consts::PI * 2.0) * num6) / 22050.0);
            let mut centre: f64 = (pitch * ((700.0 + (500.0 * (((std::f64::consts::PI * num5)) as f64).sin()))));
            let mut num7: f64 = 0.0;
            {
                let mut j: i32 = 1;
                while (j <= 10) {
                    num7 += ((((num3 * ((j) as f64))) as f64).sin() * ((peak((num6 * ((j) as f64)), centre, 480.0) + (0.2 / ((j) as f64)))));
                    { let _o = j; j += 1; _o };
                }
            }
            num4 += (0.4 * ((((random.next_double() * 2.0) - 1.0) - num4)));
            into[((num + i)) as usize] += (((((num7).tanh() + (0.35 * num4))) * ((1.0) as f64).min(((num5 * 18.0)) as f64)) * (((1.0 - num5)) as f64).powf((0.9) as f64));
            { let _o = i; i += 1; _o };
        }
    }
}
fn bubbles(seed: i32) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (20947) as usize];
    let mut random: Rng = Rng::new(seed);
    let mut num: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < 9) {
            let mut num2: f64 = (380.0 + (620.0 * random.next_double()));
            let mut num3: f64 = (0.07 + (0.05 * random.next_double()));
            let mut num4: i32 = ((((num * 22050.0))) as i32);
            let mut num5: i32 = ((((num3 * 22050.0))) as i32);
            let mut num6: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while ((j < num5) && ((num4 + j) < (array.clone().len() as i32))) {
                    let mut num7: f64 = (((j) as f64) / ((num5) as f64));
                    num6 += ((((std::f64::consts::PI * 2.0) * num2) * ((1.0 + ((0.9 * num7) * num7)))) / 22050.0);
                    array[((num4 + j)) as usize] += ((((((0.6 + (0.4 * random.next_double()))) * 0.12) * (((num6 * 2.0)) as f64).sin()) * ((1.0 - num7))) + ((((num6) as f64).sin() * ((1.0) as f64).min(((num7 * 14.0)) as f64)) * (((1.0 - num7)) as f64).powf((1.3) as f64)));
                    { let _o = j; j += 1; _o };
                }
            }
            num += (0.05 + (0.07 * random.next_double()));
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.34);
}
fn duet(pitches: &[f64]) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (19845) as usize];
    {
        let mut i: i32 = 0;
        while (i < (pitches.len() as i32)) {
            let mut num: i32 = (((((0.4 * ((i) as f64)) * 22050.0))) as i32);
            let mut num2: i32 = 10143;
            let mut num3: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while ((j < num2) && ((num + j) < (array.clone().len() as i32))) {
                    let mut num4: f64 = (((j) as f64) / ((num2) as f64));
                    let mut num5: f64 = (((std::f64::consts::PI * ((num4) as f64).powf((0.75) as f64))) as f64).sin();
                    let mut num6: f64 = (pitches[(i) as usize].clone() * (((440.0 + (260.0 * num5)) - (90.0 * num4))));
                    num3 += (((std::f64::consts::PI * 2.0) * num6) / 22050.0);
                    let mut num7: f64 = 0.0;
                    {
                        let mut k: i32 = 1;
                        while (k <= 10) {
                            num7 += ((((num3 * ((k) as f64))) as f64).sin() * (((peak((num6 * ((k) as f64)), (480.0 + (750.0 * num5)), 420.0) + (0.5 * peak((num6 * ((k) as f64)), (1300.0 + (900.0 * num5)), 420.0))) + (0.12 / ((k) as f64)))));
                            { let _o = k; k += 1; _o };
                        }
                    }
                    array[((num + j)) as usize] += ((num7 * ((1.0) as f64).min(((num4 * 10.0)) as f64)) * (((1.0 - num4)) as f64).powf((0.6) as f64));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.4);
}
fn strum(notes: &[f64]) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (30869) as usize];
    let mut random: Rng = Rng::new(4);
    {
        let mut i: i32 = 0;
        while (i < (notes.len() as i32)) {
            let mut array2: Vec<f64> = vec![0.0; ((((((22050.0 / notes[(i) as usize].clone())) as f64).round()) as i32)) as usize];
            let mut num: f64 = 0.0;
            {
                let mut j: i32 = 0;
                while (j < (array2.clone().len() as i32)) {
                    { let _av = (num + (0.5 * ((((random.next_double() * 2.0) - 1.0) - num)))); array2[(j) as usize] = _av; num = _av };
                    { let _o = j; j += 1; _o };
                }
            }
            let mut num2: i32 = (((((0.035 * ((i) as f64)) * 22050.0))) as i32);
            {
                let mut k: i32 = 0;
                while ((num2 + k) < (array.clone().len() as i32)) {
                    let mut num3: i32 = (k % (array2.clone().len() as i32));
                    array[((num2 + k)) as usize] += (array2.clone()[(num3) as usize].clone() * ((1.0) as f64).min(((((((((array.clone().len() as i32) - num2) - k))) as f64) / 6615.0)) as f64));
                    array2[(num3) as usize] = (0.498 * ((array2.clone()[(num3) as usize].clone() + array2.clone()[((((num3 + 1)) % (array2.clone().len() as i32))) as usize].clone())));
                    { let _o = k; k += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.38);
}
fn peak(f: f64, centre: f64, width: f64) -> f64 {
    let mut num: f64 = (((f - centre)) / width);
    return (((((0.0 - num)) * num)) as f64).exp();
}
fn meow(pitch: f64, seconds: f64) -> Vec<f32> {
    let mut num: i32 = ((((22050.0 * seconds))) as i32);
    let mut array: Vec<f64> = vec![0.0; (num) as usize];
    let mut num2: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < num) {
            let mut num3: f64 = (((i) as f64) / ((num) as f64));
            let mut num4: f64 = (((std::f64::consts::PI * ((num3) as f64).powf((0.75) as f64))) as f64).sin();
            let mut num5: f64 = ((pitch * (((430.0 + (270.0 * num4)) - (90.0 * num3)))) * ((1.0 + (0.012 * (((((std::f64::consts::PI * 14.0) * ((i) as f64)) / 22050.0)) as f64).sin()))));
            num2 += (((std::f64::consts::PI * 2.0) * num5) / 22050.0);
            let mut centre: f64 = (480.0 + (750.0 * num4));
            let mut centre2: f64 = (1300.0 + (900.0 * (((std::f64::consts::PI * ((1.0) as f64).min(((num3 * 1.5)) as f64))) as f64).sin()));
            let mut num6: f64 = 0.0;
            {
                let mut j: i32 = 1;
                while (j <= 11) {
                    let mut num7: f64 = (num5 * ((j) as f64));
                    if (num7 > 10022.727272727272) {
                        break;
                    }
                    num6 += ((((num2 * ((j) as f64))) as f64).sin() * (((peak(num7, centre, 420.0) + (0.55 * peak(num7, centre2, 420.0))) + (0.12 / ((j) as f64)))));
                    { let _o = j; j += 1; _o };
                }
            }
            array[(i) as usize] = ((num6 * ((1.0) as f64).min(((num3 * 9.0)) as f64)) * (((1.0 - num3)) as f64).powf((0.6) as f64));
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.45);
}
fn howl(pitch: f64, seconds: f64) -> Vec<f32> {
    let mut num: i32 = ((((22050.0 * seconds))) as i32);
    let mut array: Vec<f64> = vec![0.0; (num) as usize];
    let mut num2: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < num) {
            let mut num3: f64 = (((i) as f64) / ((num) as f64));
            let mut num4: f64 = ((1.0) as f64).min(((num3 / 0.28)) as f64);
            let mut num5: f64 = ((0.0) as f64).max(((((num3 - 0.62)) / 0.38)) as f64);
            let mut num6: f64 = ((pitch * (((310.0 + (((270.0 * num4) * num4) * ((3.0 - (2.0 * num4))))) - ((170.0 * num5) * num5)))) * ((1.0 + ((0.013 * num4) * (((((std::f64::consts::PI * 11.0) * ((i) as f64)) / 22050.0)) as f64).sin()))));
            num2 += (((std::f64::consts::PI * 2.0) * num6) / 22050.0);
            array[(i) as usize] = ((((((((num2) as f64).sin() + (0.38 * (((2.0 * num2)) as f64).sin())) + (0.16 * (((3.0 * num2)) as f64).sin())) + (0.05 * (((4.0 * num2)) as f64).sin()))) * ((1.0) as f64).min(((num3 * 10.0)) as f64)) * (((1.0 - num3)) as f64).powf((0.8) as f64));
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.4);
}
fn bounce(pitch: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (27562) as usize];
    let mut random: Rng = Rng::new(7);
    let mut num: f64 = 0.0;
    let mut num2: f64 = 0.34;
    {
        let mut num3: f64 = 1.0;
        while (num3 > 0.2) {
            let mut num4: f64 = 0.0;
            let mut num5: f64 = 0.0;
            let mut num6: i32 = ((((num * 22050.0))) as i32);
            {
                let mut i: i32 = 0;
                while ((i < 5512) && ((num6 + i) < (array.clone().len() as i32))) {
                    let mut num7: f64 = (((i) as f64) / 22050.0);
                    num4 += ((((std::f64::consts::PI * 2.0) * pitch) * ((95.0 + (130.0 * (((-(45.0) * num7)) as f64).exp())))) / 22050.0);
                    num5 += (0.35 * ((((random.next_double() * 2.0) - 1.0) - num5)));
                    let mut num8: f64 = ((0.22 * (((((std::f64::consts::PI * 820.0) * pitch) * num7)) as f64).sin()) * (((-(38.0) * num7)) as f64).exp());
                    array[((num6 + i)) as usize] += ((num3 * ((1.0) as f64).min(((num7 * 1500.0)) as f64)) * ((((((num4) as f64).sin() * (((-(19.0) * num7)) as f64).exp()) + num8) + ((0.7 * num5) * (((-(120.0) * num7)) as f64).exp()))));
                    { let _o = i; i += 1; _o };
                }
            }
            num += num2;
            num2 *= 0.76;
            num3 *= 0.78;
        }
    }
    return wave(&(array.clone()), 0.5);
}
fn chime(notes: &[f64]) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (24255) as usize];
    {
        let mut i: i32 = 0;
        while (i < (notes.len() as i32)) {
            let mut num: i32 = (((((((i) as f64) * 0.085) * 22050.0))) as i32);
            {
                let mut j: i32 = num;
                while (j < (array.clone().len() as i32)) {
                    let mut num2: f64 = (((((j - num))) as f64) / 22050.0);
                    let mut num3: f64 = (((std::f64::consts::PI * 2.0) * notes[(i) as usize].clone()) * num2);
                    let mut num4: f64 = ((1.0) as f64).min((((((((array.clone().len() as i32) - j))) as f64) / 2205.0)) as f64);
                    array[(j) as usize] += ((((1.0) as f64).min(((num2 * 400.0)) as f64) * num4) * (((((((-(5.0) * num2)) as f64).exp() * ((num3) as f64).sin()) + ((0.35 * (((-(9.0) * num2)) as f64).exp()) * (((2.76 * num3)) as f64).sin())) + ((0.12 * (((-(16.0) * num2)) as f64).exp()) * (((4.07 * num3)) as f64).sin()))));
                    { let _o = j; j += 1; _o };
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.32);
}
fn riff(low: f64, high: f64) -> Vec<f32> {
    let mut array: Vec<f64> = vec![0.0; (27562) as usize];
    let mut array2: Vec<f64> = vec![0.0, 0.13, 0.27];
    let mut array3: Vec<f64> = vec![low, low, high];
    let mut array4: Vec<f64> = vec![0.11, 0.11, 0.98];
    let mut random: Rng = Rng::new(5);
    {
        let mut i: i32 = 0;
        while (i < 3) {
            let mut array5: Vec<f64> = vec![1.0, 1.5, 2.0];
            let mut array6: Vec<f64> = array5.clone();
            for num in array6.clone().iter().cloned() {
                let mut array7: Vec<f64> = vec![0.0; ((((((22050.0 / ((array3.clone()[(i) as usize].clone() * num)))) as f64).round()) as i32)) as usize];
                {
                    let mut k: i32 = 0;
                    while (k < (array7.clone().len() as i32)) {
                        array7[(k) as usize] = ((random.next_double() * 2.0) - 1.0);
                        { let _o = k; k += 1; _o };
                    }
                }
                let mut num2: i32 = ((((array2.clone()[(i) as usize].clone() * 22050.0))) as i32);
                let mut num3: i32 = ((((array4.clone()[(i) as usize].clone() * 22050.0))) as i32);
                {
                    let mut l: i32 = 0;
                    while ((l < num3) && ((num2 + l) < (array.clone().len() as i32))) {
                        let mut num4: i32 = (l % (array7.clone().len() as i32));
                        array[((num2 + l)) as usize] += (array7.clone()[(num4) as usize].clone() * ((1.0) as f64).min(((((((num3 - l))) as f64) / ((0.25 * ((num3) as f64))))) as f64));
                        array7[(num4) as usize] = (((array7.clone()[(num4) as usize].clone() + array7.clone()[((((num4 + 1)) % (array7.clone().len() as i32))) as usize].clone())) * ((if ((i < 2)) { 0.485 } else { 0.499 })));
                        { let _o = l; l += 1; _o };
                    }
                }
            }
            { let _o = i; i += 1; _o };
        }
    }
    let mut num5: f64 = 0.0;
    {
        let mut m: i32 = 0;
        while (m < (array.clone().len() as i32)) {
            { let _av = (num5 + (0.45 * ((((array.clone()[(m) as usize].clone() * 3.5)).tanh() - num5)))); array[(m) as usize] = _av; num5 = _av };
            { let _o = m; m += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.32);
}
fn purr() -> Vec<f32> {
    let mut num: i32 = 35280;
    let mut array: Vec<f64> = vec![0.0; (num) as usize];
    let mut random: Rng = Rng::new(3);
    let mut num2: f64 = 0.0;
    {
        let mut i: i32 = 0;
        while (i < num) {
            let mut num3: f64 = (((i) as f64) / 22050.0);
            let mut num4: f64 = (((i) as f64) / ((num) as f64));
            num2 += (0.06 * ((((random.next_double() * 2.0) - 1.0) - num2)));
            let mut num5: f64 = (((0.5 + (0.5 * ((((std::f64::consts::PI * 50.0) * num3)) as f64).sin()))) as f64).powf((3.0) as f64);
            array[(i) as usize] = (((((num2 * 3.0) + (0.35 * ((((std::f64::consts::PI * 200.0) * num3)) as f64).sin()))) * num5) * (((std::f64::consts::PI * num4)) as f64).sin());
            { let _o = i; i += 1; _o };
        }
    }
    return wave(&(array.clone()), 0.35);
}
