//! Pure-Rust vector app icon rendered directly via `tiny-skia` (zero `.svg`, `.png`, or `.ico` files).

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

fn hex(rgb: u32, alpha: f32) -> Color {
    let r = ((rgb >> 16) & 0xFF) as f32 / 255.0;
    let g = ((rgb >> 8) & 0xFF) as f32 / 255.0;
    let b = (rgb & 0xFF) as f32 / 255.0;
    Color::from_rgba(r, g, b, alpha).unwrap_or(Color::TRANSPARENT)
}

fn fill_path(pm: &mut Pixmap, path: &tiny_skia::Path, rgb: u32, alpha: f32, tr: Transform) {
    let mut paint = Paint::default();
    paint.set_color(hex(rgb, alpha));
    paint.anti_alias = true;
    pm.fill_path(path, &paint, FillRule::Winding, tr, None);
}

fn stroke_path(
    pm: &mut Pixmap,
    path: &tiny_skia::Path,
    rgb: u32,
    alpha: f32,
    width: f32,
    cap: LineCap,
    join: LineJoin,
    tr: Transform,
) {
    let mut paint = Paint::default();
    paint.set_color(hex(rgb, alpha));
    paint.anti_alias = true;
    let stroke = Stroke {
        width,
        line_cap: cap,
        line_join: join,
        ..Default::default()
    };
    pm.stroke_path(path, &paint, &stroke, tr, None);
}

/// Renders the blue cursor + yellow star buddy icon at `size x size` premultiplied RGBA.
/// Matches `viewBox="-80 -90 960 1170"` with square aspect-preserving centering.
pub fn render_app_icon(size: u32) -> Pixmap {
    let sz = size.max(1);
    let mut pm = Pixmap::new(sz, sz).expect("icon pixmap");
    let vb_x = -80.0_f32;
    let vb_y = -90.0_f32;
    let vb_w = 960.0_f32;
    let vb_h = 1170.0_f32;
    let scale = (sz as f32) / vb_w.max(vb_h);
    let tx = (sz as f32 - vb_w * scale) * 0.5 - vb_x * scale;
    let ty = (sz as f32 - vb_h * scale) * 0.5 - vb_y * scale;
    let tr = Transform::from_row(scale, 0.0, 0.0, scale, tx, ty);

    // 1. Cursor outer border (#0B47B8, stroke-width=24, round join/cap)
    {
        let mut pb = PathBuilder::new();
        pb.move_to(65.0, 95.0);
        pb.line_to(155.0, 770.0);
        pb.quad_to(170.0, 855.0, 245.0, 815.0);
        pb.line_to(355.0, 750.0);
        pb.line_to(455.0, 925.0);
        pb.quad_to(495.0, 995.0, 570.0, 955.0);
        pb.line_to(650.0, 910.0);
        pb.quad_to(710.0, 875.0, 670.0, 805.0);
        pb.line_to(570.0, 630.0);
        pb.line_to(685.0, 565.0);
        pb.quad_to(755.0, 520.0, 690.0, 460.0);
        pb.line_to(145.0, 70.0);
        pb.quad_to(60.0, 15.0, 65.0, 95.0);
        pb.close();
        if let Some(path) = pb.finish() {
            fill_path(&mut pm, &path, 0x0B47B8, 1.0, tr);
            stroke_path(&mut pm, &path, 0x0B47B8, 1.0, 24.0, LineCap::Round, LineJoin::Round, tr);
        }
    }

    // 2. Cursor left half (#1585F6)
    {
        let mut pb = PathBuilder::new();
        pb.move_to(105.0, 110.0);
        pb.line_to(195.0, 755.0);
        pb.quad_to(200.0, 795.0, 235.0, 775.0);
        pb.line_to(365.0, 695.0);
        pb.line_to(485.0, 900.0);
        pb.quad_to(505.0, 935.0, 545.0, 915.0);
        pb.line_to(575.0, 898.0);
        pb.line_to(105.0, 110.0);
        pb.close();
        if let Some(path) = pb.finish() {
            fill_path(&mut pm, &path, 0x1585F6, 1.0, tr);
        }
    }

    // 3. Cursor right half (#14B8F1)
    {
        let mut pb = PathBuilder::new();
        pb.move_to(105.0, 110.0);
        pb.line_to(575.0, 898.0);
        pb.line_to(620.0, 872.0);
        pb.quad_to(655.0, 850.0, 635.0, 810.0);
        pb.line_to(515.0, 605.0);
        pb.line_to(650.0, 528.0);
        pb.quad_to(685.0, 505.0, 650.0, 475.0);
        pb.line_to(105.0, 110.0);
        pb.close();
        if let Some(path) = pb.finish() {
            fill_path(&mut pm, &path, 0x14B8F1, 1.0, tr);
        }
    }

    // 4. Center seam (#1585F6, width=4, opacity=0.25)
    {
        let mut pb = PathBuilder::new();
        pb.move_to(105.0, 110.0);
        pb.line_to(575.0, 898.0);
        if let Some(path) = pb.finish() {
            stroke_path(&mut pm, &path, 0x1585F6, 0.25, 4.0, LineCap::Round, LineJoin::Round, tr);
        }
    }

    // 5. Small yellow sparkle at (380, 78)
    {
        let mut pb = PathBuilder::new();
        pb.move_to(380.0, 28.0);
        pb.cubic_to(384.0, 62.0, 396.0, 74.0, 430.0, 78.0);
        pb.cubic_to(396.0, 82.0, 384.0, 94.0, 380.0, 128.0);
        pb.cubic_to(376.0, 94.0, 364.0, 82.0, 330.0, 78.0);
        pb.cubic_to(364.0, 74.0, 376.0, 62.0, 380.0, 28.0);
        pb.close();
        if let Some(path) = pb.finish() {
            fill_path(&mut pm, &path, 0xFFD43B, 1.0, tr);
            stroke_path(&mut pm, &path, 0xF6C21A, 1.0, 6.0, LineCap::Butt, LineJoin::Round, tr);
        }
    }

    // 6. Small orange sparkle at (712, 355)
    {
        let mut pb = PathBuilder::new();
        pb.move_to(712.0, 315.0);
        pb.cubic_to(715.0, 342.0, 725.0, 352.0, 752.0, 355.0);
        pb.cubic_to(725.0, 358.0, 715.0, 368.0, 712.0, 395.0);
        pb.cubic_to(709.0, 368.0, 699.0, 358.0, 672.0, 355.0);
        pb.cubic_to(699.0, 352.0, 709.0, 342.0, 712.0, 315.0);
        pb.close();
        if let Some(path) = pb.finish() {
            fill_path(&mut pm, &path, 0xF49A24, 1.0, tr);
            stroke_path(&mut pm, &path, 0xE88213, 1.0, 5.0, LineCap::Butt, LineJoin::Round, tr);
        }
    }

    // 7. Big star white outer halo
    {
        let mut pb = PathBuilder::new();
        pb.move_to(555.0, -2.0);
        pb.cubic_to(562.0, 95.0, 620.0, 158.0, 745.0, 182.0);
        pb.cubic_to(620.0, 206.0, 562.0, 269.0, 555.0, 370.0);
        pb.cubic_to(548.0, 269.0, 490.0, 206.0, 365.0, 182.0);
        pb.cubic_to(490.0, 158.0, 548.0, 95.0, 555.0, -2.0);
        pb.close();
        if let Some(path) = pb.finish() {
            stroke_path(&mut pm, &path, 0xFFFFFF, 1.0, 68.0, LineCap::Butt, LineJoin::Round, tr);
            fill_path(&mut pm, &path, 0xFFFFFF, 1.0, tr);
        }
    }

    // 8. Big star orange border + yellow body
    {
        let mut pb = PathBuilder::new();
        pb.move_to(555.0, 20.0);
        pb.cubic_to(565.0, 120.0, 620.0, 175.0, 725.0, 182.0);
        pb.cubic_to(620.0, 189.0, 565.0, 244.0, 555.0, 344.0);
        pb.cubic_to(545.0, 244.0, 490.0, 189.0, 385.0, 182.0);
        pb.cubic_to(490.0, 175.0, 545.0, 120.0, 555.0, 20.0);
        pb.close();
        if let Some(path) = pb.finish() {
            stroke_path(&mut pm, &path, 0xF4931E, 1.0, 28.0, LineCap::Butt, LineJoin::Round, tr);
            fill_path(&mut pm, &path, 0xFFD633, 1.0, tr);
        }
    }

    // 9. Big star inner bright yellow highlight (#FFDE59)
    {
        let mut pb = PathBuilder::new();
        pb.move_to(555.0, 58.0);
        pb.cubic_to(562.0, 128.0, 605.0, 172.0, 680.0, 182.0);
        pb.cubic_to(605.0, 192.0, 562.0, 236.0, 555.0, 306.0);
        pb.cubic_to(548.0, 236.0, 505.0, 192.0, 430.0, 182.0);
        pb.cubic_to(505.0, 172.0, 548.0, 128.0, 555.0, 58.0);
        pb.close();
        if let Some(path) = pb.finish() {
            fill_path(&mut pm, &path, 0xFFDE59, 1.0, tr);
        }
    }

    // 10. Eyes (#172B56)
    for cx in [512.0_f32, 598.0_f32] {
        let mut pb = PathBuilder::new();
        if let Some(rect) = Rect::from_xywh(cx - 14.0, 172.0 - 18.0, 28.0, 36.0) {
            pb.push_oval(rect);
        }
        if let Some(path) = pb.finish() {
            fill_path(&mut pm, &path, 0x172B56, 1.0, tr);
        }
    }

    // 11. Smile (#172B56, stroke-width=14, round cap)
    {
        let mut pb = PathBuilder::new();
        pb.move_to(526.0, 212.0);
        pb.quad_to(555.0, 242.0, 584.0, 212.0);
        if let Some(path) = pb.finish() {
            stroke_path(&mut pm, &path, 0x172B56, 1.0, 14.0, LineCap::Round, LineJoin::Round, tr);
        }
    }

    pm
}

/// Returns straight (unpremultiplied) RGBA bytes for `tray-icon` and `winit` window icons.
pub fn render_app_icon_rgba(size: u32) -> Vec<u8> {
    let pm = render_app_icon(size);
    let mut out = pm.data().to_vec();
    for px in out.chunks_exact_mut(4) {
        let a = px[3] as u16;
        if a > 0 && a < 255 {
            px[0] = ((px[0] as u16 * 255 + a / 2) / a).min(255) as u8;
            px[1] = ((px[1] as u16 * 255 + a / 2) / a).min(255) as u8;
            px[2] = ((px[2] as u16 * 255 + a / 2) / a).min(255) as u8;
        }
    }
    out
}
