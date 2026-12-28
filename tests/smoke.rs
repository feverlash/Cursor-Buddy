use buddy_pet_rs::art::{Act, Art, ALL_NAMES};
use buddy_pet_rs::pointer::render_pointer;
use buddy_pet_rs::sounds;
use buddy_pet_rs::wpf::{DrawingContext, Transform};
use tiny_skia::{Pixmap, Transform as SkTransform};

fn render_once(art: &mut Art, size: u32) -> Pixmap {
    let mut pm = Pixmap::new(size, size).expect("pixmap");
    let zoom = size as f64 / 210.0;
    let mut pm_mut = pm.as_mut();
    let mut dc = DrawingContext::new(&mut pm_mut, SkTransform::identity());
    dc.push_transform(&Transform::Scale(zoom, zoom, 0.0, 0.0));
    dc.push_transform(&Transform::Translate(105.0, 170.0));
    art.v_draw(&mut dc, zoom, true);
    dc.pop();
    dc.pop();
    pm
}

#[test]
fn all_38_characters_render_all_acts_without_panic_or_nan() {
    assert_eq!(ALL_NAMES.len(), 38);
    let acts = [
        Act::None,
        Act::LeftPaw,
        Act::RightPaw,
        Act::BothPaws,
        Act::Roll,
        Act::Purr,
        Act::Dizzy,
        Act::Stretch,
        Act::Meow,
        Act::Play,
        Act::Loading,
        Act::Jump,
    ];
    for &name in ALL_NAMES {
        let mut art = Art::make(name);
        let mut now = 0.0;
        // Standing portrait must contain visible pixels
        for _ in 0..20 {
            art.v_step(Act::None, now, false, false, 0.0, 0, false, 0.45, now, 1.0 / 60.0);
            now += 1.0 / 60.0;
        }
        let pm = render_once(&mut art, 210);
        let opaque = pm.data().chunks_exact(4).filter(|px| px[3] > 20).count();
        assert!(opaque > 200, "{name}: too few visible pixels ({opaque})");

        // Exercise walk, run, sit, lie, sleep, and all 12 Act states
        for (i, &act) in acts.iter().enumerate() {
            let moving = act == Act::None && i == 0;
            let run = false;
            art.v_step(act, 0.4, moving, run, 1.2, 0, false, 0.6, now + 0.4, 0.016);
            art.spin = if act == Act::Roll { 120.0 } else { 0.0 };
            for &v in &art.pose {
                assert!(v.is_finite(), "{name} ({act:?}): NaN/Inf in pose");
            }
            let _ = render_once(&mut art, 105);
            now += 0.05;
        }
        // Walk & run & sleep check
        for (moving, run, rest) in [(true, false, 0), (true, true, 0), (false, false, 1), (false, false, 2), (false, false, 3)] {
            art.v_step(Act::None, 2.0, moving, run, 2.5, rest, false, 0.45, now, 0.016);
            art.spin = 0.0;
            let _ = render_once(&mut art, 105);
            now += 0.05;
        }
    }
}

#[test]
fn all_38_voices_and_purr_synthesize_clean_pcm() {
    for &name in ALL_NAMES {
        let samples = sounds::voice_samples(name);
        assert!(samples.len() > 1000, "{name}: empty voice ({})", samples.len());
        let peak = samples.iter().fold(0.0_f32, |m, &s| {
            assert!(s.is_finite(), "{name}: non-finite sample");
            m.max(s.abs())
        });
        assert!(peak > 0.05 && peak <= 1.0, "{name}: bad peak {peak}");
    }
    let purr = sounds::purr_samples();
    assert!(purr.len() > 1000, "empty purr");
    assert!(purr.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
}

#[test]
fn all_38_pointer_charms_render_visible_pixels() {
    for &name in ALL_NAMES {
        let pm = render_pointer(name, 32);
        let opaque = pm.data().chunks_exact(4).filter(|px| px[3] > 20).count();
        assert!(opaque > 20, "{name}: pointer charm too sparse ({opaque})");
    }
}
