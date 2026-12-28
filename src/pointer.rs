//! Pure-Rust vector port of CursorBuddy.exe `YarnPointer.cs` (all 38 character cursor charms).
//! Rendered directly with `tiny-skia` for use as a safe floating cursor companion on Windows & macOS.
//! Zero image/SVG files, zero `unsafe`, zero global OS cursor override (`SetSystemCursor`).

use std::f64::consts::{PI, TAU};

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Rect, Stroke,
    Transform,
};

#[inline]
fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

#[inline]
fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba8(r, g, b, 255)
}

#[derive(Clone, Copy)]
struct PenStyle {
    color: Color,
    width: f32,
    cap: LineCap,
    join: LineJoin,
}

impl PenStyle {
    fn new(color: Color, width: f32) -> Self {
        Self {
            color,
            width,
            cap: LineCap::Butt,
            join: LineJoin::Miter,
        }
    }
    fn round(mut self) -> Self {
        self.cap = LineCap::Round;
        self.join = LineJoin::Round;
        self
    }
    fn join_round(mut self) -> Self {
        self.join = LineJoin::Round;
        self
    }
    fn cap_round(mut self) -> Self {
        self.cap = LineCap::Round;
        self
    }
    fn to_stroke(self) -> Stroke {
        Stroke {
            width: self.width,
            line_cap: self.cap,
            line_join: self.join,
            ..Default::default()
        }
    }
}

struct Canvas<'a> {
    pm: &'a mut Pixmap,
    tr: Transform,
    stack: Vec<(Transform, Option<Mask>)>,
    mask: Option<Mask>,
}

impl<'a> Canvas<'a> {
    fn new(pm: &'a mut Pixmap, scale: f32) -> Self {
        Self {
            pm,
            tr: Transform::from_scale(scale, scale),
            stack: Vec::new(),
            mask: None,
        }
    }

    fn save(&mut self) {
        self.stack.push((self.tr, self.mask.clone()));
    }

    fn restore(&mut self) {
        if let Some((tr, m)) = self.stack.pop() {
            self.tr = tr;
            self.mask = m;
        }
    }

    fn translate(&mut self, dx: f32, dy: f32) {
        self.tr = self.tr.pre_translate(dx, dy);
    }

    fn rotate_deg(&mut self, deg: f32) {
        self.tr = self.tr.pre_rotate(deg);
    }

    fn scale(&mut self, sx: f32, sy: f32) {
        self.tr = self.tr.pre_scale(sx, sy);
    }

    fn set_clip(&mut self, path: &Path, rule: FillRule) {
        let mut m = Mask::new(self.pm.width(), self.pm.height()).expect("clip mask");
        m.fill_path(path, rule, true, self.tr);
        self.mask = Some(m);
    }

    fn reset_clip(&mut self) {
        self.mask = None;
    }

    fn fill(&mut self, path: &Path, color: Color, rule: FillRule) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        self.pm.fill_path(path, &paint, rule, self.tr, self.mask.as_ref());
    }

    fn stroke(&mut self, path: &Path, pen: PenStyle) {
        let mut paint = Paint::default();
        paint.set_color(pen.color);
        paint.anti_alias = true;
        self.pm.stroke_path(path, &paint, &pen.to_stroke(), self.tr, self.mask.as_ref());
    }

    fn solid(&mut self, path: &Path, edge: Color, fill: Color, rule: FillRule) {
        self.stroke(path, PenStyle::new(rgb(255, 255, 255), 4.4).join_round());
        self.stroke(path, PenStyle::new(edge, 1.8).join_round());
        self.fill(path, fill, rule);
    }

    fn fill_ellipse(&mut self, color: Color, x: f32, y: f32, w: f32, h: f32) {
        if let Some(p) = ellipse_path(x, y, w, h) {
            self.fill(&p, color, FillRule::Winding);
        }
    }

    fn stroke_ellipse(&mut self, pen: PenStyle, x: f32, y: f32, w: f32, h: f32) {
        if let Some(p) = ellipse_path(x, y, w, h) {
            self.stroke(&p, pen);
        }
    }

    fn fill_rect(&mut self, color: Color, x: f32, y: f32, w: f32, h: f32) {
        if let Some(r) = Rect::from_xywh(x, y, w, h) {
            let mut pb = PathBuilder::new();
            pb.push_rect(r);
            if let Some(p) = pb.finish() {
                self.fill(&p, color, FillRule::Winding);
            }
        }
    }

    fn draw_line(&mut self, pen: PenStyle, x1: f32, y1: f32, x2: f32, y2: f32) {
        let mut pb = PathBuilder::new();
        pb.move_to(x1, y1);
        pb.line_to(x2, y2);
        if let Some(p) = pb.finish() {
            self.stroke(&p, pen);
        }
    }

    fn draw_lines(&mut self, pen: PenStyle, pts: &[(f32, f32)]) {
        if pts.len() < 2 {
            return;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(pts[0].0, pts[0].1);
        for &(x, y) in &pts[1..] {
            pb.line_to(x, y);
        }
        if let Some(p) = pb.finish() {
            self.stroke(&p, pen);
        }
    }

    fn draw_polygon(&mut self, pen: PenStyle, pts: &[(f32, f32)]) {
        if let Some(p) = poly_path(pts, true) {
            self.stroke(&p, pen);
        }
    }

    fn fill_polygon(&mut self, color: Color, pts: &[(f32, f32)]) {
        if let Some(p) = poly_path(pts, true) {
            self.fill(&p, color, FillRule::Winding);
        }
    }

    fn draw_bezier(&mut self, pen: PenStyle, p0: (f32, f32), c1: (f32, f32), c2: (f32, f32), p1: (f32, f32)) {
        let mut pb = PathBuilder::new();
        pb.move_to(p0.0, p0.1);
        pb.cubic_to(c1.0, c1.1, c2.0, c2.1, p1.0, p1.1);
        if let Some(p) = pb.finish() {
            self.stroke(&p, pen);
        }
    }

    fn draw_arc(&mut self, pen: PenStyle, x: f32, y: f32, w: f32, h: f32, start_deg: f32, sweep_deg: f32) {
        let mut pb = PathBuilder::new();
        push_gdi_arc(&mut pb, x, y, w, h, start_deg, sweep_deg, true);
        if let Some(p) = pb.finish() {
            self.stroke(&p, pen);
        }
    }

    fn fill_pie(&mut self, color: Color, x: f32, y: f32, w: f32, h: f32, start_deg: f32, sweep_deg: f32) {
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let mut pb = PathBuilder::new();
        pb.move_to(cx, cy);
        push_gdi_arc(&mut pb, x, y, w, h, start_deg, sweep_deg, false);
        pb.close();
        if let Some(p) = pb.finish() {
            self.fill(&p, color, FillRule::Winding);
        }
    }

    fn draw_curve(&mut self, pen: PenStyle, pts: &[(f32, f32)], tension: f32) {
        let mut pb = PathBuilder::new();
        push_open_cardinal(&mut pb, pts, tension);
        if let Some(p) = pb.finish() {
            self.stroke(&p, pen);
        }
    }
}

fn ellipse_path(x: f32, y: f32, w: f32, h: f32) -> Option<Path> {
    let r = Rect::from_xywh(x, y, w, h)?;
    let mut pb = PathBuilder::new();
    pb.push_oval(r);
    pb.finish()
}

fn poly_path(pts: &[(f32, f32)], close: bool) -> Option<Path> {
    if pts.is_empty() {
        return None;
    }
    let mut pb = PathBuilder::new();
    pb.move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] {
        pb.line_to(x, y);
    }
    if close {
        pb.close();
    }
    pb.finish()
}

/// Converts GDI+ `AddArc` / `DrawArc` (clockwise degrees from +X) into cubic Beziers.
fn push_gdi_arc(
    pb: &mut PathBuilder,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    start_deg: f32,
    sweep_deg: f32,
    move_start: bool,
) {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let rx = w * 0.5;
    let ry = h * 0.5;
    let start = (start_deg as f64).to_radians();
    let sweep = (sweep_deg as f64).to_radians();
    let segs = ((sweep.abs() / (PI * 0.5)).ceil() as usize).max(1);
    let step = sweep / segs as f64;
    let k = (4.0 / 3.0) * (step / 4.0).tan();

    let sx = cx + rx * start.cos() as f32;
    let sy = cy + ry * start.sin() as f32;
    if move_start {
        pb.move_to(sx, sy);
    } else {
        pb.line_to(sx, sy);
    }
    for i in 0..segs {
        let a1 = start + step * i as f64;
        let a2 = a1 + step;
        let (s1, c1) = a1.sin_cos();
        let (s2, c2) = a2.sin_cos();
        let p1x = cx + rx * (c1 - k * s1) as f32;
        let p1y = cy + ry * (s1 + k * c1) as f32;
        let p2x = cx + rx * (c2 + k * s2) as f32;
        let p2y = cy + ry * (s2 - k * c2) as f32;
        let ex = cx + rx * c2 as f32;
        let ey = cy + ry * s2 as f32;
        pb.cubic_to(p1x, p1y, p2x, p2y, ex, ey);
    }
}

/// Exact GDI+ closed cardinal spline (`AddClosedCurve`) converted to cubic Beziers.
fn push_closed_cardinal(pb: &mut PathBuilder, pts: &[(f32, f32)], tension: f32) {
    let n = pts.len();
    if n < 3 {
        return;
    }
    let s = tension / 3.0;
    pb.move_to(pts[0].0, pts[0].1);
    for i in 0..n {
        let p0 = pts[(i + n - 1) % n];
        let p1 = pts[i];
        let p2 = pts[(i + 1) % n];
        let p3 = pts[(i + 2) % n];
        let c1x = p1.0 + (p2.0 - p0.0) * s;
        let c1y = p1.1 + (p2.1 - p0.1) * s;
        let c2x = p2.0 - (p3.0 - p1.0) * s;
        let c2y = p2.1 - (p3.1 - p1.1) * s;
        pb.cubic_to(c1x, c1y, c2x, c2y, p2.0, p2.1);
    }
    pb.close();
}

/// Exact GDI+ open cardinal spline (`DrawCurve`) converted to cubic Beziers.
fn push_open_cardinal(pb: &mut PathBuilder, pts: &[(f32, f32)], tension: f32) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let s = tension / 3.0;
    pb.move_to(pts[0].0, pts[0].1);
    for i in 0..(n - 1) {
        let p0 = pts[i.saturating_sub(1)];
        let p1 = pts[i];
        let p2 = pts[i + 1];
        let p3 = pts[(i + 2).min(n - 1)];
        let c1x = p1.0 + (p2.0 - p0.0) * s;
        let c1y = p1.1 + (p2.1 - p0.1) * s;
        let c2x = p2.0 - (p3.0 - p1.0) * s;
        let c2y = p2.1 - (p3.1 - p1.1) * s;
        pb.cubic_to(c1x, c1y, c2x, c2y, p2.0, p2.1);
    }
}

fn closed_path(tension: f32, xy: &[f32]) -> Option<Path> {
    let pts: Vec<(f32, f32)> = xy.chunks_exact(2).map(|c| (c[0], c[1])).collect();
    let mut pb = PathBuilder::new();
    push_closed_cardinal(&mut pb, &pts, tension);
    pb.finish()
}

fn outline_pts(star: bool, cx: f32, cy: f32, size: f32) -> Vec<(f32, f32)> {
    let n = if star { 10 } else { 30 };
    (0..n)
        .map(|i| {
            let a = (i as f64) * TAU / (n as f64);
            let (ux, uy) = if star {
                let r = if i % 2 == 0 { 1.0 } else { 0.5 };
                (r * a.sin(), -r * a.cos())
            } else {
                let x = a.sin().powi(3);
                let y = -(13.0 * a.cos() - 5.0 * (2.0 * a).cos() - 2.0 * (3.0 * a).cos() - (4.0 * a).cos()) / 16.0;
                (x, y)
            };
            (cx + ux as f32 * size, cy + uy as f32 * size)
        })
        .collect()
}

fn rays_pts(cx: f32, cy: f32, r: f32, inner: f32, points: usize, turn: f64) -> Vec<(f32, f32)> {
    let n = points * 2;
    (0..n)
        .map(|i| {
            let a = (i as f64) * PI / (points as f64) + turn;
            let rad = if i % 2 == 0 { r } else { r * inner };
            (cx + rad * a.sin() as f32, cy - rad * a.cos() as f32)
        })
        .collect()
}

fn draw_star_and_heart(c: &mut Canvas) {
    let shapes = [
        (outline_pts(false, 25.0, 25.0, 4.6), rgb(67, 160, 228)),
        (outline_pts(true, 16.0, 16.0, 9.5), rgb(255, 200, 20)),
    ];
    for (pts, fill) in shapes {
        if let Some(p) = poly_path(&pts, true) {
            c.solid(&p, rgb(35, 31, 32), fill, FillRule::Winding);
        }
    }
}

fn draw_flame(c: &mut Canvas) {
    let base: [f32; 20] = [
        16.5, 2.0, 20.0, 9.0, 23.5, 7.5, 25.5, 17.0, 22.0, 25.0,
        16.0, 28.0, 10.0, 25.0, 6.5, 18.0, 8.5, 11.0, 12.0, 13.5,
    ];
    let cols = [rgb(239, 36, 48), rgb(255, 154, 31), rgb(255, 226, 80)];
    for (i, col) in cols.into_iter().enumerate() {
        let s = 1.0 - (i as f32) * 0.32;
        let pts: Vec<(f32, f32)> = base
            .chunks_exact(2)
            .map(|p| (16.0 + (p[0] - 16.0) * s, 26.0 + (p[1] - 26.0) * s))
            .collect();
        let mut pb = PathBuilder::new();
        push_closed_cardinal(&mut pb, &pts, 0.35);
        if let Some(path) = pb.finish() {
            if i == 0 {
                c.stroke(&path, PenStyle::new(rgb(255, 255, 255), 4.4).join_round());
                c.stroke(&path, PenStyle::new(rgb(70, 10, 14), 1.8).join_round());
            }
            c.fill(&path, col, FillRule::Winding);
        }
    }
}

fn draw_butterfly(c: &mut Canvas) {
    let mut pb_out = PathBuilder::new();
    let mut pb_in = PathBuilder::new();
    for side in [-1.0_f32, 1.0] {
        push_closed_cardinal(&mut pb_out, &[
            (16.0, 16.0), (16.0 + 4.0 * side, 7.5), (16.0 + 10.5 * side, 5.0),
            (16.0 + 12.0 * side, 11.0), (16.0 + 7.5 * side, 17.0),
        ], 0.5);
        push_closed_cardinal(&mut pb_out, &[
            (16.0, 15.5), (16.0 + 8.0 * side, 17.0), (16.0 + 9.5 * side, 24.0), (16.0 + 3.5 * side, 24.0),
        ], 0.5);
        push_closed_cardinal(&mut pb_in, &[
            (16.0 + 1.5 * side, 14.5), (16.0 + 5.0 * side, 9.5), (16.0 + 9.0 * side, 9.0), (16.0 + 6.5 * side, 14.5),
        ], 0.5);
        push_closed_cardinal(&mut pb_in, &[
            (16.0 + 1.5 * side, 17.5), (16.0 + 6.5 * side, 19.0), (16.0 + 5.0 * side, 22.5),
        ], 0.5);
    }
    if let Some(p) = pb_out.finish() {
        c.solid(&p, rgb(150, 82, 125), rgb(160, 224, 240), FillRule::Winding);
    }
    if let Some(p) = pb_in.finish() {
        c.fill(&p, rgb(248, 178, 220), FillRule::Winding);
    }
    c.draw_line(PenStyle::new(rgb(224, 72, 156), 2.6).cap_round(), 16.0, 11.0, 16.0, 21.5);
}

fn draw_basketball(c: &mut Canvas) {
    let p2 = PenStyle::new(rgb(60, 24, 22), 1.3).cap_round();
    c.stroke_ellipse(PenStyle::new(rgb(255, 255, 255), 3.0), 6.5, 6.5, 19.0, 19.0);
    c.fill_ellipse(rgb(172, 48, 54), 6.5, 6.5, 19.0, 19.0);
    c.stroke_ellipse(p2, 6.5, 6.5, 19.0, 19.0);
    c.draw_line(p2, 11.0, 11.7, 22.0, 20.8);
    c.draw_line(p2, 9.6, 21.1, 21.8, 11.7);
    c.draw_curve(p2, &[(14.2, 7.8), (16.8, 13.0), (23.5, 15.0)], 0.5);
    c.draw_curve(p2, &[(7.8, 16.2), (14.2, 18.2), (16.7, 23.3)], 0.5);
}

fn draw_gem(c: &mut Canvas) {
    if let Some(p) = poly_path(&[(16.0, 4.0), (24.5, 14.0), (16.0, 28.0), (7.5, 14.0)], true) {
        c.solid(&p, rgb(60, 12, 14), rgb(190, 36, 32), FillRule::Winding);
    }
    let pen = PenStyle::new(rgb(240, 190, 185), 1.1);
    c.draw_lines(pen, &[(8.5, 14.0), (16.0, 15.5), (23.5, 14.0)]);
    c.draw_line(pen, 16.0, 5.5, 16.0, 26.0);
}

fn draw_bow(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    push_closed_cardinal(&mut pb, &[(16.0, 15.0), (6.0, 8.0), (3.5, 16.0), (6.0, 22.0)], 0.35);
    push_closed_cardinal(&mut pb, &[(16.0, 15.0), (26.0, 8.0), (28.5, 16.0), (26.0, 22.0)], 0.35);
    for poly in [
        &[(15.5, 15.0), (8.5, 27.0), (12.0, 26.0), (14.0, 28.0)],
        &[(16.5, 15.0), (23.5, 27.0), (20.0, 26.0), (18.0, 28.0)],
    ] {
        pb.move_to(poly[0].0, poly[0].1);
        for &(x, y) in &poly[1..] {
            pb.line_to(x, y);
        }
        pb.close();
    }
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(84, 12, 18), rgb(178, 34, 44), FillRule::Winding);
    }
    c.fill_ellipse(rgb(104, 16, 22), 12.5, 11.5, 7.0, 7.0);
}

fn draw_twinkle(c: &mut Canvas) {
    if let Some(p) = poly_path(&outline_pts(false, 25.0, 24.5, 4.8), true) {
        c.solid(&p, rgb(70, 69, 68), rgb(248, 170, 206), FillRule::Winding);
    }
    if let Some(p) = poly_path(&outline_pts(true, 15.0, 15.5, 10.0), true) {
        c.solid(&p, rgb(70, 69, 68), rgb(150, 218, 166), FillRule::Winding);
    }
}

fn draw_almond(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    pb.move_to(23.0, 4.0);
    pb.cubic_to(30.0, 14.0, 27.0, 27.0, 16.0, 28.0);
    pb.cubic_to(3.0, 28.0, 3.0, 8.0, 23.0, 4.0);
    pb.close();
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(74, 40, 22), rgb(150, 92, 58), FillRule::Winding);
    }
    let pen = PenStyle::new(rgb(196, 146, 106), 1.2);
    c.draw_bezier(pen, (21.5, 6.0), (12.0, 9.0), (8.0, 16.0), (10.0, 23.0));
    c.draw_bezier(pen, (22.0, 6.5), (17.0, 12.0), (14.5, 18.0), (15.0, 25.5));
    c.draw_bezier(pen, (22.8, 6.5), (24.0, 14.0), (23.0, 20.0), (20.0, 24.5));
}

fn draw_cheek_heart(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    pb.move_to(15.5, 28.0);
    pb.cubic_to(10.0, 21.0, 4.0, 14.0, 6.5, 8.0);
    pb.cubic_to(9.0, 3.0, 15.5, 4.5, 16.3, 11.5);
    pb.cubic_to(19.0, 6.0, 26.0, 6.0, 27.0, 11.5);
    pb.cubic_to(28.0, 17.5, 20.5, 23.0, 15.5, 28.0);
    pb.close();
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(214, 92, 140), rgb(247, 174, 203), FillRule::Winding);
    }
}

fn draw_head_star(c: &mut Canvas) {
    let pts: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let a = (i as f64) * PI / 5.0;
            let r = if i % 2 == 0 { 12.2 } else { 6.4 };
            (16.0 + (r * a.sin()) as f32, 17.0 - (r * a.cos()) as f32)
        })
        .collect();
    let mut pb = PathBuilder::new();
    push_closed_cardinal(&mut pb, &pts, 0.5);
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(120, 104, 20), rgb(240, 235, 114), FillRule::Winding);
    }
}

fn draw_bloom(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    for i in 0..5 {
        let a = (i as f64) * PI * 0.4;
        if let Some(r) = Rect::from_xywh(10.4 + (6.9 * a.sin()) as f32, 10.9 - (6.9 * a.cos()) as f32, 11.2, 11.2) {
            pb.push_oval(r);
        }
    }
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(14, 128, 142), rgb(63, 193, 207), FillRule::Winding);
    }
    let pen = PenStyle::new(rgb(19, 156, 171), 1.2).cap_round();
    for i in 0..5 {
        let a = (i as f64) * PI * 0.4;
        c.draw_line(pen, 16.0, 16.5, 16.0 + (7.4 * a.sin()) as f32, 16.5 - (7.4 * a.cos()) as f32);
    }
    c.fill_ellipse(rgb(255, 219, 77), 13.4, 13.9, 5.2, 5.2);
}

fn draw_bee(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    push_closed_cardinal(&mut pb, &[(15.0, 14.0), (8.0, 8.0), (10.5, 3.5), (16.0, 7.0)], 0.5);
    push_closed_cardinal(&mut pb, &[(16.0, 14.0), (16.5, 6.0), (21.5, 3.5), (22.5, 8.5)], 0.5);
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(80, 140, 165), rgb(176, 220, 234), FillRule::Winding);
    }
    c.draw_bezier(PenStyle::new(rgb(35, 31, 32), 1.5).cap_round(), (24.0, 14.0), (24.5, 11.0), (26.0, 10.0), (28.0, 10.0));
    if let Some(body) = ellipse_path(4.5, 11.5, 23.5, 15.0) {
        c.solid(&body, rgb(35, 31, 32), rgb(251, 226, 92), FillRule::Winding);
        c.set_clip(&body, FillRule::Winding);
        c.fill_rect(rgb(35, 31, 32), 9.0, 10.0, 3.6, 18.0);
        c.fill_rect(rgb(35, 31, 32), 15.4, 10.0, 3.6, 18.0);
        c.reset_clip();
    }
    c.fill_ellipse(rgb(35, 31, 32), 22.0, 15.5, 3.2, 3.8);
    c.fill_ellipse(rgb(255, 255, 255), 23.3, 16.2, 1.2, 1.2);
}

fn draw_milk(c: &mut Canvas) {
    let straw = [(18.0, 9.0), (18.0, 3.4), (23.0, 2.8)];
    c.draw_lines(PenStyle::new(rgb(168, 74, 88), 3.6).join_round(), &straw);
    if let Some(box_p) = poly_path(&[
        (10.0, 7.0), (22.0, 7.0), (24.5, 12.5), (24.5, 28.5), (7.5, 28.5), (7.5, 12.5),
    ], true) {
        c.solid(&box_p, rgb(168, 74, 88), rgb(253, 191, 195), FillRule::Winding);
        c.draw_lines(PenStyle::new(rgb(255, 255, 255), 1.6).join_round(), &straw);
        c.set_clip(&box_p, FillRule::Winding);
        if let Some(wave) = closed_path(0.4, &[5.0, 25.0, 11.0, 26.4, 15.0, 24.4, 19.0, 25.0, 27.0, 21.5, 27.0, 32.0, 5.0, 32.0]) {
            c.fill(&wave, rgb(191, 221, 175), FillRule::Winding);
        }
        c.reset_clip();
    }
    c.draw_line(PenStyle::new(rgb(232, 132, 146), 1.2), 8.4, 12.5, 23.6, 12.5);
    c.fill_polygon(rgb(255, 255, 255), &outline_pts(false, 16.0, 18.6, 4.6));
}

fn draw_lifebuoy(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    if let Some(r) = Rect::from_xywh(4.0, 4.0, 24.0, 24.0) { pb.push_oval(r); }
    if let Some(r) = Rect::from_xywh(11.0, 11.0, 10.0, 10.0) { pb.push_oval(r); }
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(92, 14, 20), rgb(255, 255, 255), FillRule::EvenOdd);
        c.set_clip(&p, FillRule::EvenOdd);
        for i in 0..4 {
            c.fill_pie(rgb(238, 28, 37), 2.0, 2.0, 28.0, 28.0, 90.0 * i as f32 + 25.0, 40.0);
        }
        c.reset_clip();
    }
}

fn draw_mandarin(c: &mut Canvas) {
    c.draw_line(PenStyle::new(rgb(150, 78, 10), 4.6).cap_round(), 14.6, 4.4, 15.6, 8.0);
    if let Some(p) = closed_path(0.5, &[
        16.0, 7.8, 24.6, 10.4, 28.0, 17.4, 24.4, 24.8, 16.0, 27.4, 7.6, 24.8, 4.0, 17.4, 7.4, 10.4,
    ]) {
        c.solid(&p, rgb(150, 78, 10), rgb(252, 169, 27), FillRule::Winding);
    }
    c.draw_line(PenStyle::new(rgb(155, 100, 50), 2.6).cap_round(), 14.6, 4.4, 15.6, 8.4);
    let mut pb = PathBuilder::new();
    pb.move_to(16.2, 8.2);
    pb.cubic_to(19.5, 7.4, 24.2, 8.6, 25.2, 13.0);
    pb.cubic_to(20.4, 14.6, 17.2, 12.6, 16.2, 8.2);
    pb.close();
    if let Some(leaf) = pb.finish() {
        c.fill(&leaf, rgb(35, 160, 80), FillRule::Winding);
    }
}

fn petal_pts(xy: &[f64]) -> Vec<(f32, f32)> {
    xy.chunks_exact(2)
        .map(|p| ((16.0 + (p[0] - 585.0) * 0.0255) as f32, (16.0 + (p[1] - 480.0) * 0.0255) as f32))
        .collect()
}

fn draw_rose(c: &mut Canvas) {
    let col = rgb(10, 30, 92);
    let outer = petal_pts(&[
        70.0, 400.0, 110.0, 280.0, 200.0, 150.0, 310.0, 100.0, 400.0, 50.0, 520.0, 45.0,
        620.0, 50.0, 700.0, 30.0, 790.0, 60.0, 870.0, 120.0, 960.0, 130.0, 1050.0, 210.0,
        1100.0, 330.0, 1090.0, 430.0, 1060.0, 520.0, 1060.0, 640.0, 1010.0, 760.0, 900.0, 855.0,
        840.0, 862.0, 740.0, 910.0, 600.0, 930.0, 450.0, 930.0, 310.0, 880.0, 220.0, 790.0,
        180.0, 690.0, 190.0, 640.0, 110.0, 540.0,
    ]);
    let mut pb = PathBuilder::new();
    push_closed_cardinal(&mut pb, &outer, 0.45);
    if let Some(p) = pb.finish() {
        c.solid(&p, col, rgb(16, 112, 204), FillRule::Winding);
    }
    let lines: &[&[f64]] = &[
        &[320.0, 100.0, 290.0, 200.0, 265.0, 380.0, 290.0, 490.0, 340.0, 570.0, 420.0, 640.0, 500.0, 700.0, 620.0, 745.0, 740.0, 740.0, 870.0, 690.0, 960.0, 600.0, 1055.0, 550.0],
        &[265.0, 380.0, 215.0, 440.0, 210.0, 560.0, 260.0, 680.0, 360.0, 760.0, 480.0, 800.0, 610.0, 790.0, 660.0, 750.0],
        &[190.0, 640.0, 260.0, 680.0],
        &[430.0, 800.0, 460.0, 860.0, 530.0, 925.0],
        &[870.0, 690.0, 850.0, 790.0, 838.0, 862.0],
        &[870.0, 120.0, 905.0, 200.0, 910.0, 300.0, 935.0, 370.0, 950.0, 460.0, 930.0, 570.0, 870.0, 690.0],
        &[590.0, 55.0, 660.0, 110.0, 740.0, 150.0, 820.0, 230.0, 850.0, 300.0, 860.0, 380.0, 830.0, 480.0, 770.0, 570.0, 690.0, 640.0, 580.0, 670.0, 480.0, 650.0, 400.0, 590.0, 365.0, 500.0, 370.0, 420.0, 410.0, 385.0],
        &[290.0, 225.0, 420.0, 190.0, 540.0, 180.0, 620.0, 145.0, 690.0, 125.0],
        &[410.0, 385.0, 420.0, 290.0, 480.0, 215.0, 560.0, 180.0],
        &[600.0, 210.0, 690.0, 235.0, 750.0, 310.0, 785.0, 420.0, 770.0, 500.0, 690.0, 545.0, 600.0, 560.0, 500.0, 545.0, 430.0, 480.0, 410.0, 385.0, 480.0, 310.0, 570.0, 280.0, 670.0, 285.0],
        &[670.0, 285.0, 700.0, 370.0, 680.0, 450.0, 620.0, 490.0, 550.0, 485.0, 500.0, 435.0, 520.0, 375.0, 580.0, 350.0, 640.0, 385.0, 640.0, 435.0, 590.0, 450.0, 560.0, 415.0],
        &[850.0, 300.0, 925.0, 350.0],
    ];
    let pen = PenStyle::new(col, 0.8).cap_round();
    for xy in lines {
        c.draw_curve(pen, &petal_pts(xy), 0.5);
    }
}

fn draw_carapace(c: &mut Canvas) {
    if let Some(p) = ellipse_path(5.0, 3.5, 22.0, 25.0) {
        c.solid(&p, rgb(70, 50, 36), rgb(132, 88, 58), FillRule::Winding);
        let pen = PenStyle::new(rgb(244, 224, 194), 1.4).join_round();
        c.set_clip(&p, FillRule::Winding);
        for i in 0..3 {
            let y = 7.4 + 5.8 * i as f32;
            c.draw_polygon(pen, &[
                (13.0, y), (19.0, y), (21.6, y + 2.9), (19.0, y + 5.8), (13.0, y + 5.8), (10.4, y + 2.9),
            ]);
            c.draw_line(pen, 21.6, y + 2.9, 30.0, y + 2.9);
            c.draw_line(pen, 10.4, y + 2.9, 2.0, y + 2.9);
        }
        c.reset_clip();
    }
}

fn draw_coronet(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    let pts = [(6.5, 26.0), (4.5, 11.0), (11.0, 17.5), (16.0, 7.5), (21.0, 17.5), (27.5, 11.0), (25.5, 26.0)];
    pb.move_to(pts[0].0, pts[0].1);
    for &(x, y) in &pts[1..] { pb.line_to(x, y); }
    pb.close();
    for (x, y) in [(2.4, 7.4), (13.5, 4.0), (24.6, 7.4)] {
        if let Some(r) = Rect::from_xywh(x, y, 5.0, 5.0) { pb.push_oval(r); }
    }
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(140, 92, 12), rgb(255, 211, 36), FillRule::Winding);
    }
    c.draw_line(PenStyle::new(rgb(214, 150, 20), 1.4), 7.0, 22.6, 25.0, 22.6);
    c.fill_polygon(rgb(249, 150, 192), &outline_pts(false, 16.0, 18.6, 2.8));
}

fn draw_handheld(c: &mut Canvas) {
    c.save();
    c.translate(16.0, 16.0);
    c.rotate_deg(12.0);
    c.scale(0.9, 0.9);
    let mut pb = PathBuilder::new();
    push_gdi_arc(&mut pb, -14.0, -8.5, 6.0, 6.0, 180.0, 90.0, true);
    push_gdi_arc(&mut pb, 8.0, -8.5, 6.0, 6.0, 270.0, 90.0, false);
    push_gdi_arc(&mut pb, 8.0, 2.5, 6.0, 6.0, 0.0, 90.0, false);
    push_gdi_arc(&mut pb, -14.0, 2.5, 6.0, 6.0, 90.0, 90.0, false);
    pb.close();
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(8, 58, 96), rgb(20, 112, 172), FillRule::Winding);
    }
    c.fill_rect(rgb(205, 207, 210), -7.6, -5.6, 15.2, 11.2);
    c.fill_rect(rgb(255, 62, 24), -12.8, -2.8, 4.4, 1.6);
    c.fill_rect(rgb(255, 62, 24), -11.4, -4.2, 1.6, 4.4);
    for i in 0..4 {
        let x = 10.7 + if i % 2 == 0 { 0.0 } else if i == 1 { 1.5 } else { -1.5 };
        let y = 1.4 + if i % 2 == 1 { 0.0 } else if i == 0 { -1.5 } else { 1.5 };
        c.fill_ellipse(rgb(24, 32, 44), x - 0.85, y - 0.85, 1.7, 1.7);
    }
    c.restore();
}

fn draw_fish(c: &mut Canvas) {
    // POLCASAN signature blue/silver orca fish charm
    c.save();
    c.translate(16.0, 16.0);
    c.rotate_deg(-27.0);
    c.scale(0.86, 0.86);
    let navy = rgb(24, 40, 92);
    let silver = rgb(205, 207, 212);
    if let Some(tail) = closed_path(0.25, &[-7.0, -1.6, -14.6, -6.0, -15.8, 0.0, -14.6, 6.0, -7.0, 1.6]) {
        c.solid(&tail, navy, silver, FillRule::Winding);
    }
    if let Some(body) = closed_path(0.5, &[
        -9.0, 0.0, -3.0, -5.0, 5.0, -7.2, 12.0, -5.4, 15.2, 0.0, 12.0, 5.4, 5.0, 7.2, -3.0, 5.0,
    ]) {
        c.solid(&body, navy, rgb(68, 104, 196), FillRule::Winding);
    }
    if let Some(spot) = closed_path(0.3, &[0.6, -3.0, 4.4, -2.2, 4.2, 3.4, 1.4, 3.0]) {
        c.fill(&spot, silver, FillRule::Winding);
    }
    let pen = PenStyle::new(navy, 1.2).cap_round();
    c.draw_bezier(pen, (6.4, -5.6), (4.4, -2.0), (4.4, 2.0), (6.4, 5.6));
    c.fill_ellipse(navy, 8.0, -3.8, 2.4, 2.4);
    c.fill_ellipse(navy, 11.2, -3.2, 2.4, 2.4);
    c.draw_line(pen, 8.4, 1.6, 13.0, 1.6);
    c.restore();
}

fn draw_tomato(c: &mut Canvas) {
    if let Some(body) = closed_path(0.5, &[
        16.0, 8.4, 24.0, 9.4, 28.0, 16.6, 25.4, 24.4, 16.0, 27.4, 6.6, 24.4, 4.0, 16.6, 8.0, 9.4,
    ]) {
        c.solid(&body, rgb(104, 16, 24), rgb(222, 48, 60), FillRule::Winding);
    }
    c.fill_ellipse(rgba(255, 255, 255, 150), 7.4, 14.0, 3.4, 4.8);
    let mut pb = PathBuilder::new();
    for i in 0..10 {
        let a = (i as f64) * PI / 5.0;
        let k = if i % 2 == 0 { 1.0 } else { 0.38 };
        let px = 16.0 + (8.6 * k * a.sin()) as f32;
        let py = 9.8 + (5.6 * k * a.cos()) as f32;
        if i == 0 { pb.move_to(px, py); } else { pb.line_to(px, py); }
    }
    pb.close();
    let stem = [(14.8, 10.0), (17.2, 10.0), (17.4, 3.4), (14.6, 4.0)];
    pb.move_to(stem[0].0, stem[0].1);
    for &(x, y) in &stem[1..] { pb.line_to(x, y); }
    pb.close();
    if let Some(leaf) = pb.finish() {
        c.stroke(&leaf, PenStyle::new(rgb(52, 104, 30), 1.6).join_round());
        c.fill(&leaf, rgb(105, 178, 68), FillRule::Winding);
    }
}

fn draw_stingray(c: &mut Canvas) {
    if let Some(p) = closed_path(0.4, &[
        16.0, 3.6, 21.0, 6.0, 25.0, 11.0, 29.0, 14.4, 24.6, 18.4, 19.0, 21.6, 17.4, 24.0, 17.0, 28.6,
        15.0, 28.6, 14.6, 24.0, 13.0, 21.6, 7.4, 18.4, 3.0, 14.4, 7.0, 11.0, 11.0, 6.0,
    ]) {
        c.solid(&p, rgb(150, 78, 116), rgb(247, 208, 226), FillRule::Winding);
    }
    let pen = PenStyle::new(rgb(190, 96, 146), 1.4).cap_round();
    c.draw_arc(pen, 10.6, 9.6, 3.6, 3.0, 200.0, 140.0);
    c.draw_arc(pen, 17.8, 9.6, 3.6, 3.0, 200.0, 140.0);
    c.draw_arc(pen, 13.4, 11.6, 2.6, 2.8, 10.0, 160.0);
    c.draw_arc(pen, 16.0, 11.6, 2.6, 2.8, 10.0, 160.0);
    c.fill_ellipse(rgb(240, 160, 196), 8.0, 12.6, 3.4, 2.2);
    c.fill_ellipse(rgb(240, 160, 196), 20.6, 12.6, 3.4, 2.2);
}

fn draw_bottle(c: &mut Canvas) {
    c.save();
    c.translate(16.0, 16.0);
    c.rotate_deg(14.0);
    let edge = rgb(96, 140, 82);
    let green = rgb(140, 198, 122);
    if let Some(nip) = closed_path(0.4, &[-4.0, -6.0, -2.6, -9.0, -1.4, -13.0, 1.4, -13.0, 2.6, -9.0, 4.0, -6.0]) {
        c.solid(&nip, edge, rgb(253, 214, 92), FillRule::Winding);
    }
    if let Some(body) = closed_path(0.25, &[-6.4, -5.0, 6.4, -5.0, 6.8, 3.0, 5.6, 12.4, -5.6, 12.4, -6.8, 3.0]) {
        c.solid(&body, edge, rgb(255, 255, 255), FillRule::Winding);
    }
    c.fill_rect(green, -6.6, -5.4, 13.2, 3.4);
    let pen = PenStyle::new(green, 2.0);
    c.stroke_ellipse(pen, -2.4, -0.2, 4.8, 4.6);
    c.stroke_ellipse(pen, -2.8, 4.6, 5.6, 5.2);
    c.restore();
}

fn draw_moon(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    pb.move_to(10.0, 3.6);
    pb.cubic_to(1.6, 10.4, 2.6, 22.6, 11.4, 26.8);
    pb.cubic_to(18.6, 30.2, 26.6, 27.2, 28.8, 20.4);
    pb.cubic_to(23.6, 22.6, 17.8, 21.0, 14.6, 16.4);
    pb.cubic_to(11.6, 12.0, 10.6, 8.0, 10.0, 3.6);
    pb.close();
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(12, 74, 128), rgb(251, 240, 146), FillRule::Winding);
    }
}

fn draw_cherry(c: &mut Canvas) {
    c.draw_bezier(PenStyle::new(rgb(255, 255, 255), 4.8).cap_round(), (15.0, 13.0), (15.0, 8.0), (18.0, 4.6), (23.4, 3.6));
    if let Some(p) = ellipse_path(5.6, 9.0, 19.6, 19.6) {
        c.solid(&p, rgb(112, 16, 18), rgb(210, 44, 42), FillRule::Winding);
    }
    c.fill_ellipse(rgba(255, 255, 255, 190), 8.8, 13.4, 4.0, 5.6);
    c.draw_bezier(PenStyle::new(rgb(120, 16, 18), 1.6).cap_round(), (11.8, 12.4), (13.2, 14.4), (17.0, 14.4), (18.6, 12.4));
    c.draw_bezier(PenStyle::new(rgb(40, 28, 24), 2.0).cap_round(), (15.0, 13.4), (15.0, 8.0), (18.0, 4.6), (23.4, 3.6));
}

fn draw_broccoli(c: &mut Canvas) {
    let edge = rgb(0, 58, 28);
    let top_pts: Vec<(f32, f32)> = (0..60)
        .map(|i| {
            let a = (i as f64) * PI / 30.0;
            let r = 11.0 + 1.5 * (a * 5.0).sin().abs();
            (16.0 + (r * a.cos()) as f32, 12.6 + (0.8 * r * a.sin()) as f32)
        })
        .collect();
    let stem = poly_path(&[
        (9.6, 13.0), (12.4, 11.6), (15.0, 17.0), (16.6, 17.0), (19.4, 11.6),
        (22.4, 13.0), (19.6, 21.0), (19.6, 28.4), (12.6, 28.4),
    ], true);
    if let Some(ref st) = stem {
        c.stroke(st, PenStyle::new(rgb(255, 255, 255), 4.4).join_round());
    }
    if let Some(top) = poly_path(&top_pts, true) {
        c.solid(&top, edge, rgb(0, 122, 62), FillRule::Winding);
    }
    if let Some(ref st) = stem {
        c.stroke(st, PenStyle::new(edge, 1.8).join_round());
        c.fill(st, rgb(52, 186, 122), FillRule::Winding);
    }
}

fn draw_leaf(c: &mut Canvas) {
    if let Some(p) = closed_path(0.35, &[
        3.4, 24.0, 5.6, 14.6, 12.4, 7.0, 20.4, 5.4, 28.6, 3.6, 27.4, 12.0, 23.6, 20.4, 15.0, 25.4,
    ]) {
        c.solid(&p, rgb(24, 58, 32), rgb(66, 128, 78), FillRule::Winding);
    }
    let pen = PenStyle::new(rgb(146, 208, 158), 1.6).cap_round();
    c.draw_bezier(pen, (5.6, 22.8), (11.0, 18.6), (17.0, 12.6), (25.4, 6.4));
    c.draw_line(pen, 11.4, 18.0, 11.4, 12.0);
    c.draw_line(pen, 17.0, 13.2, 17.6, 8.6);
    c.draw_line(pen, 12.4, 17.2, 18.8, 19.6);
    c.draw_line(pen, 18.0, 12.4, 23.4, 13.8);
}

fn draw_gold_coin(c: &mut Canvas) {
    let edge = rgb(150, 122, 24);
    if let Some(p) = ellipse_path(4.0, 4.0, 24.0, 24.0) {
        c.solid(&p, edge, rgb(255, 221, 75), FillRule::Winding);
    }
    c.stroke_ellipse(PenStyle::new(rgb(204, 172, 40), 1.2), 6.6, 6.6, 18.8, 18.8);
    let pen = PenStyle::new(edge, 2.2).cap_round();
    c.draw_curve(pen, &[
        (19.6, 12.6), (16.0, 11.0), (12.4, 13.0), (16.0, 16.0), (19.6, 19.0), (16.0, 21.0), (12.4, 19.4),
    ], 0.6);
    c.draw_line(pen, 16.0, 8.8, 16.0, 23.2);
}

fn draw_daisy(c: &mut Canvas) {
    let pts: Vec<(f32, f32)> = (0..96)
        .map(|i| {
            let a = (i as f64) * PI / 48.0;
            let r = 8.4 + 4.0 * (a * 4.0).cos().abs().powf(0.6);
            (16.0 + (r * a.sin()) as f32, 16.0 - (r * a.cos()) as f32)
        })
        .collect();
    if let Some(p) = poly_path(&pts, true) {
        c.solid(&p, rgb(122, 82, 134), rgb(255, 255, 255), FillRule::Winding);
    }
    c.fill_ellipse(rgb(255, 208, 40), 11.2, 11.2, 9.6, 9.6);
    c.stroke_ellipse(PenStyle::new(rgb(214, 158, 20), 1.4), 11.2, 11.2, 9.6, 9.6);
}

fn draw_little_sun(c: &mut Canvas) {
    if let Some(p) = poly_path(&rays_pts(16.0, 16.0, 13.0, 0.64, 9, 0.0), true) {
        c.solid(&p, rgb(206, 140, 20), rgb(250, 230, 80), FillRule::Winding);
    }
    c.fill_ellipse(rgb(249, 150, 63), 9.8, 9.8, 12.4, 12.4);
    c.fill_ellipse(rgb(35, 31, 32), 12.7, 13.2, 2.0, 2.0);
    c.fill_ellipse(rgb(35, 31, 32), 17.3, 13.2, 2.0, 2.0);
    c.draw_arc(PenStyle::new(rgb(35, 31, 32), 1.6).cap_round(), 12.6, 13.0, 6.8, 6.4, 25.0, 130.0);
}

fn draw_snowflake(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    let mut inner = Vec::with_capacity(6);
    for i in 0..6 {
        let a = (i as f64) * PI / 3.0;
        let dx = a.sin() as f32;
        let dy = -(a.cos() as f32);
        let f = |along: f32, side: f32| (16.0 + dx * along - dy * side, 16.0 + dy * along + dx * side);
        inner.push(f(4.2, 0.0));
        let (x0, y0) = f(4.2, 0.0);
        let (x1, y1) = f(13.0, 0.0);
        pb.move_to(x0, y0);
        pb.line_to(x1, y1);
        let (b0, b1, b2) = (f(12.2, -3.2), f(9.0, 0.0), f(12.2, 3.2));
        pb.move_to(b0.0, b0.1);
        pb.line_to(b1.0, b1.1);
        pb.line_to(b2.0, b2.1);
    }
    pb.move_to(inner[0].0, inner[0].1);
    for &(x, y) in &inner[1..] { pb.line_to(x, y); }
    pb.close();
    if let Some(p) = pb.finish() {
        for (col, w) in [
            (rgb(255, 255, 255), 5.6),
            (rgb(24, 128, 190), 3.4),
            (rgb(88, 200, 246), 2.0),
        ] {
            c.stroke(&p, PenStyle::new(col, w).round());
        }
    }
}

fn draw_bronze_star(c: &mut Canvas) {
    if let Some(p) = poly_path(&rays_pts(16.0, 16.8, 13.4, 0.5, 5, -0.17), true) {
        c.solid(&p, rgb(84, 54, 24), rgb(176, 128, 72), FillRule::Winding);
    }
    c.fill_ellipse(rgb(35, 31, 32), 12.2, 13.6, 2.4, 2.4);
    c.fill_ellipse(rgb(35, 31, 32), 17.0, 12.8, 2.4, 2.4);
    c.draw_bezier(PenStyle::new(rgb(35, 31, 32), 2.0).cap_round(), (12.8, 18.4), (15.0, 20.2), (18.6, 19.4), (19.8, 16.8));
}

fn draw_heart_bag(c: &mut Canvas) {
    let beads = [(5.4, 13.0), (7.0, 8.2), (25.0, 8.2), (26.6, 13.0)];
    let top_beads = [(10.6, 5.2), (16.0, 4.2), (21.4, 5.2)];
    for (col, w) in [(rgb(255, 255, 255), 4.0), (rgb(70, 66, 72), 2.4), (rgb(214, 218, 222), 1.1)] {
        let pen = PenStyle::new(col, w);
        for (x, y) in beads { c.stroke_ellipse(pen, x - 1.7, y - 1.7, 3.4, 3.4); }
        for (x, y) in top_beads { c.stroke_ellipse(pen, x - 2.4, y - 1.3, 4.8, 2.6); }
    }
    if let Some(p) = poly_path(&outline_pts(false, 16.0, 18.0, 10.4), true) {
        c.solid(&p, rgb(30, 22, 26), rgb(249, 172, 200), FillRule::Winding);
    }
    c.draw_lines(PenStyle::new(rgb(20, 16, 18), 1.7).round(), &[
        (12.0, 21.0), (13.6, 14.0), (17.6, 20.6), (19.6, 13.4),
    ]);
}

fn draw_rainbow(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    push_gdi_arc(&mut pb, 4.0, 5.0, 25.0, 25.0, 180.0, 180.0, true);
    pb.line_to(29.0, 23.0);
    pb.line_to(21.0, 23.0);
    push_gdi_arc(&mut pb, 12.0, 13.0, 9.0, 9.0, 0.0, -180.0, false);
    pb.line_to(4.0, 23.0);
    pb.close();
    if let Some(p) = pb.finish() {
        c.solid(&p, rgb(24, 74, 112), rgb(233, 101, 165), FillRule::Winding);
    }
    for (i, col) in [rgb(34, 178, 108), rgb(251, 232, 92)].into_iter().enumerate() {
        let r = 9.75 - 2.65 * i as f32;
        let pen = PenStyle::new(col, 2.7);
        c.draw_arc(pen, 16.5 - r, 17.5 - r, r * 2.0, r * 2.0, 180.0, 180.0);
        c.draw_line(pen, 16.5 + r, 17.4, 16.5 + r, 23.0);
        c.draw_line(pen, 16.5 - r, 17.4, 16.5 - r, 23.0);
    }
    let mut cb = PathBuilder::new();
    for (x, y, w, h) in [(2.0, 19.4, 8.0, 7.6), (5.6, 16.4, 8.6, 9.0), (10.0, 19.6, 8.0, 7.4)] {
        if let Some(r) = Rect::from_xywh(x, y, w, h) { cb.push_oval(r); }
    }
    if let Some(r) = Rect::from_xywh(6.0, 21.0, 8.0, 6.0) { cb.push_rect(r); }
    if let Some(cloud) = cb.finish() {
        c.solid(&cloud, rgb(24, 74, 112), rgb(240, 248, 254), FillRule::Winding);
    }
}

fn draw_plasters(c: &mut Canvas) {
    let mut pb = PathBuilder::new();
    push_gdi_arc(&mut pb, 2.0, 11.0, 10.0, 10.0, 90.0, 180.0, true);
    push_gdi_arc(&mut pb, 20.0, 11.0, 10.0, 10.0, 270.0, 180.0, false);
    pb.close();
    if let Some(band) = pb.finish() {
        for deg in [45.0_f32, -45.0] {
            c.save();
            c.translate(16.0, 16.0);
            c.rotate_deg(deg);
            c.translate(-16.0, -16.0);
            c.solid(&band, rgb(110, 26, 30), rgb(176, 174, 176), FillRule::Winding);
            c.restore();
        }
    }
    c.fill_polygon(rgb(240, 238, 238), &[(11.4, 11.4), (20.6, 11.4), (20.6, 20.6), (11.4, 20.6)]);
}

fn draw_yarn(c: &mut Canvas) {
    c.stroke_ellipse(PenStyle::new(rgb(255, 255, 255), 3.0), 8.0, 8.0, 16.0, 16.0);
    c.fill_ellipse(rgb(235, 178, 52), 8.0, 8.0, 16.0, 16.0);
    if let Some(ball) = ellipse_path(8.0, 8.0, 16.0, 16.0) {
        let pen = PenStyle::new(rgb(184, 130, 24), 1.2);
        c.set_clip(&ball, FillRule::Winding);
        for i in 0..3 {
            let fi = i as f32;
            c.stroke_ellipse(pen, -fi * 3.5, 8.0 - fi * 3.5, 12.0 + fi * 7.0, 16.0 + fi * 7.0);
        }
        c.stroke_ellipse(pen, 15.0, 0.0, 14.0, 12.0);
        c.stroke_ellipse(pen, 12.0, -3.0, 20.0, 18.0);
        c.reset_clip();
    }
}

/// Renders the exact themed cursor charm for `name` (all 38 characters) at `size x size` premultiplied RGBA.
pub fn render_pointer(name: &str, size: u32) -> Pixmap {
    let n = size.max(8);
    let mut pm = Pixmap::new(n, n).expect("pointer pixmap");
    let mut c = Canvas::new(&mut pm, n as f32 / 32.0);
    match name {
        "LYKYOU" => draw_star_and_heart(&mut c),
        "DOMIIA" => draw_flame(&mut c),
        "ANY" => draw_butterfly(&mut c),
        "GUINZLY" => draw_basketball(&mut c),
        "FLAREY" => draw_gem(&mut c),
        "JEWEL" => draw_bow(&mut c),
        "METAA" => draw_twinkle(&mut c),
        "PONPON" => draw_almond(&mut c),
        "PERMPOON" => draw_cheek_heart(&mut c),
        "REXXA" => draw_head_star(&mut c),
        "LUNAR" => draw_bloom(&mut c),
        "VIMMY" => draw_bee(&mut c),
        "MUVMUV" => draw_milk(&mut c),
        "AVOCEAN" => draw_lifebuoy(&mut c),
        "YUZU MUMU" => draw_mandarin(&mut c),
        "WESLEY" => draw_rose(&mut c),
        "KING MAN" => draw_carapace(&mut c),
        "LOOK KHUNNOO" => draw_coronet(&mut c),
        "NONG NOOONG" => draw_handheld(&mut c),
        "POLCASAN" => draw_fish(&mut c),
        "TOMAFOX" => draw_tomato(&mut c),
        "TING TING" => draw_stingray(&mut c),
        "BABII" => draw_bottle(&mut c),
        "JUMMO" => draw_moon(&mut c),
        "NILKNHAKE" => draw_cherry(&mut c),
        "PAODY" => draw_broccoli(&mut c),
        "RENJIN" => draw_leaf(&mut c),
        "SAMRUAY" => draw_gold_coin(&mut c),
        "CERI" => draw_daisy(&mut c),
        "JAIDEE" => draw_little_sun(&mut c),
        "MOMO" => draw_snowflake(&mut c),
        "MR. SATURNWORLD" => draw_bronze_star(&mut c),
        "NEONA" => draw_heart_bag(&mut c),
        "SMYLE" => draw_rainbow(&mut c),
        "SMYLE-NEONA" => {
            c.save();
            c.scale(0.68, 0.68);
            draw_rainbow(&mut c);
            c.restore();
            c.translate(10.6, 10.6);
            c.scale(0.68, 0.68);
            draw_heart_bag(&mut c);
        }
        "LUME" => {
            c.translate(16.0, 16.0);
            c.scale(0.56, 0.56);
            c.translate(-16.0, -16.0);
            draw_plasters(&mut c);
        }
        _ => draw_yarn(&mut c),
    }
    pm
}
