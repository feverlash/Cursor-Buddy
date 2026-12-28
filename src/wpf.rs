//! Pure-Rust WPF-equivalent 2D vector, gradient, clip-mask, bitmap, and stroke-glyph engine
//! built on `tiny-skia`. Zero image files, zero SVG files, zero `.ttf` font files, zero `unsafe`.

use std::ops::{Add, Div, Mul, Neg, Sub};
use std::rc::Rc;
use std::sync::Arc;
use tiny_skia::{
    Color as SkColor, FillRule as SkFillRule, GradientStop as SkStop, LineCap as SkCap,
    LineJoin as SkJoin, Mask, Paint, Path, PathBuilder, Pixmap, PixmapMut,
    Point as SkPoint, RadialGradient, Shader, SpreadMode, Stroke, StrokeDash,
    Transform as SkTransform,
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector {
    pub x: f64,
    pub y: f64,
}

impl Vector {
    pub fn length(self) -> f64 {
        self.x.hypot(self.y)
    }
    pub fn length_squared(self) -> f64 {
        self.x * self.x + self.y * self.y
    }
    pub fn cross(a: Vector, b: Vector) -> f64 {
        a.x * b.y - a.y * b.x
    }
    pub fn normalize(mut self) -> Vector {
        let len = self.length();
        if len > 1e-12 {
            self.x /= len;
            self.y /= len;
        } else {
            self.x = 0.0;
            self.y = 0.0;
        }
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }
    pub fn from_points(p1: Point, p2: Point) -> Self {
        Self {
            x: p1.x.min(p2.x),
            y: p1.y.min(p2.y),
            width: (p2.x - p1.x).abs(),
            height: (p2.y - p1.y).abs(),
        }
    }
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl Vector {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl Add<Vector> for Point {
    type Output = Point;
    fn add(self, rhs: Vector) -> Point {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub<Point> for Point {
    type Output = Vector;
    fn sub(self, rhs: Point) -> Vector {
        Vector::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Sub<Vector> for Point {
    type Output = Point;
    fn sub(self, rhs: Vector) -> Point {
        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Add<Vector> for Vector {
    type Output = Vector;
    fn add(self, rhs: Vector) -> Vector {
        Vector::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub<Vector> for Vector {
    type Output = Vector;
    fn sub(self, rhs: Vector) -> Vector {
        Vector::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f64> for Vector {
    type Output = Vector;
    fn mul(self, rhs: f64) -> Vector {
        Vector::new(self.x * rhs, self.y * rhs)
    }
}

impl Mul<Vector> for f64 {
    type Output = Vector;
    fn mul(self, rhs: Vector) -> Vector {
        Vector::new(self * rhs.x, self * rhs.y)
    }
}

impl Div<f64> for Vector {
    type Output = Vector;
    fn div(self, rhs: f64) -> Vector {
        Vector::new(self.x / rhs, self.y / rhs)
    }
}

impl std::ops::DivAssign<f64> for Vector {
    fn div_assign(&mut self, rhs: f64) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl Mul<Vector> for Vector {
    type Output = f64;
    fn mul(self, rhs: Vector) -> f64 {
        self.x * rhs.x + self.y * rhs.y
    }
}

impl Neg for Vector {
    type Output = Vector;
    fn neg(self) -> Vector {
        Vector::new(-self.x, -self.y)
    }
}

/// Exact IEEE 754 remainder (round-half-to-even), matching C# `Math.IEEERemainder`.
pub fn ieee_remainder(x: f64, y: f64) -> f64 {
    let q = x / y;
    let f = q.floor();
    let diff = q - f;
    let r = if diff < 0.5 {
        f
    } else if diff > 0.5 {
        f + 1.0
    } else if (f % 2.0).abs() == 0.0 {
        f
    } else {
        f + 1.0
    };
    x - y * r
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color {
    pub a: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn from_argb(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self { a, r, g, b }
    }
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self { a: 255, r, g, b }
    }
    pub fn from_hex(s: &str) -> Self {
        let h = s.trim().trim_start_matches('#');
        let parse_pair = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        match h.len() {
            3 => {
                let d = |i: usize| {
                    let v = u8::from_str_radix(&h[i..i + 1], 16).unwrap_or(0);
                    v * 17
                };
                Self::from_rgb(d(0), d(1), d(2))
            }
            6 => Self::from_rgb(parse_pair(0), parse_pair(2), parse_pair(4)),
            8 => Self::from_argb(parse_pair(0), parse_pair(2), parse_pair(4), parse_pair(6)),
            _ => Self::from_argb(0, 0, 0, 0),
        }
    }
    fn to_skia(self, opacity: f64) -> SkColor {
        let a = ((self.a as f64 / 255.0) * opacity).clamp(0.0, 1.0) as f32;
        SkColor::from_rgba(
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            a,
        )
        .unwrap_or(SkColor::TRANSPARENT)
    }
}

#[derive(Clone, Debug)]
pub enum Brush {
    Solid(Color, f64),
    Radial {
        center: Point,
        origin: Point,
        rx: f64,
        ry: f64,
        stops: Arc<Vec<(f64, Color)>>,
        opacity: f64,
    },
}

impl Brush {
    pub fn solid(hex: &str) -> Self {
        Self::Solid(Color::from_hex(hex), 1.0)
    }
    pub fn from_color(c: Color) -> Self {
        Self::Solid(c, 1.0)
    }
    pub fn radial(start: Color, end: Color, mid_stops: &[(f64, Color)]) -> Self {
        let mut stops = Vec::with_capacity(mid_stops.len() + 2);
        stops.push((0.0, start));
        stops.extend_from_slice(mid_stops);
        stops.push((1.0, end));
        stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        Self::Radial {
            center: Point::new(0.5, 0.5),
            origin: Point::new(0.5, 0.5),
            rx: 0.5,
            ry: 0.5,
            stops: Arc::new(stops),
            opacity: 1.0,
        }
    }
    pub fn color(&self) -> Color {
        match self {
            Brush::Solid(c, _) => *c,
            Brush::Radial { stops, .. } => stops.first().map(|s| s.1).unwrap_or_default(),
        }
    }
    pub fn white() -> Self {
        Self::from_color(Color::from_rgb(255, 255, 255))
    }
    pub fn black() -> Self {
        Self::from_color(Color::from_rgb(0, 0, 0))
    }
    pub fn transparent() -> Self {
        Self::from_color(Color::from_argb(0, 0, 0, 0))
    }
    pub fn hot_pink() -> Self {
        Self::from_color(Color::from_rgb(255, 105, 180))
    }
    pub fn indian_red() -> Self {
        Self::from_color(Color::from_rgb(205, 92, 92))
    }
    fn to_shader(&self, bounds: Rect, alpha_mul: f64) -> Option<Shader<'static>> {
        match self {
            Brush::Solid(c, op) => {
                let a = (c.a as f64 / 255.0) * op * alpha_mul;
                if a <= 0.001 {
                    return None;
                }
                Some(Shader::SolidColor(c.to_skia(op * alpha_mul)))
            }
            Brush::Radial {
                center,
                origin,
                rx,
                ry,
                stops,
                opacity,
            } => {
                let cx = bounds.x + center.x * bounds.width;
                let cy = bounds.y + center.y * bounds.height;
                let fx = bounds.x + origin.x * bounds.width;
                let fy = bounds.y + origin.y * bounds.height;
                let r = (bounds.width * rx).max(bounds.height * ry).max(1e-3);
                let sk_stops: Vec<SkStop> = stops
                    .iter()
                    .map(|(off, c)| SkStop::new(off.clamp(0.0, 1.0) as f32, c.to_skia(opacity * alpha_mul)))
                    .collect();
                let sy = if *rx > 1e-6 && (*ry - *rx).abs() > 1e-4 {
                    ((bounds.height * ry) / (bounds.width * rx).max(1e-3)) as f32
                } else {
                    1.0
                };
                let tr = if (sy - 1.0).abs() > 1e-4 {
                    SkTransform::from_translate(cx as f32, cy as f32)
                        .pre_scale(1.0, sy)
                        .pre_translate(-cx as f32, -cy as f32)
                } else {
                    SkTransform::identity()
                };
                RadialGradient::new(
                    SkPoint::from_xy(fx as f32, fy as f32),
                    SkPoint::from_xy(cx as f32, cy as f32),
                    r as f32,
                    sk_stops,
                    SpreadMode::Pad,
                    tr,
                )
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Pen {
    pub brush: Option<Brush>,
    pub thickness: f64,
    pub cap: SkCap,
    pub join: SkJoin,
    pub miter_limit: f64,
    pub dash: Option<(Vec<f64>, f64)>,
}

impl Pen {
    pub fn new(brush: Option<Brush>, thickness: f64) -> Self {
        Self {
            brush,
            thickness,
            cap: SkCap::Butt,
            join: SkJoin::Miter,
            miter_limit: 10.0,
            dash: None,
        }
    }
    pub fn round(brush: Brush, thickness: f64) -> Self {
        Self {
            brush: Some(brush),
            thickness,
            cap: SkCap::Round,
            join: SkJoin::Round,
            miter_limit: 10.0,
            dash: None,
        }
    }
    fn to_stroke(&self, width_override: Option<f64>) -> Stroke {
        let w = width_override.unwrap_or(self.thickness).max(0.01) as f32;
        let dash = self.dash.as_ref().and_then(|(d, off)| {
            let scaled: Vec<f32> = d.iter().map(|v| (v * self.thickness).max(0.01) as f32).collect();
            StrokeDash::new(scaled, (off * self.thickness) as f32)
        });
        Stroke {
            width: w,
            miter_limit: self.miter_limit as f32,
            line_cap: self.cap,
            line_join: self.join,
            dash,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillRule {
    EvenOdd,
    Nonzero,
}

impl FillRule {
    fn to_skia(self) -> SkFillRule {
        match self {
            FillRule::EvenOdd => SkFillRule::EvenOdd,
            FillRule::Nonzero => SkFillRule::Winding,
        }
    }
}

#[derive(Clone, Debug)]
pub enum PathCmd {
    MoveTo(Point, bool), // (point, is_closed)
    LineTo(Point),
    CubicTo(Point, Point, Point),
    QuadTo(Point, Point),
    ArcTo {
        end: Point,
        size: Size,
        rot_deg: f64,
        is_large: bool,
        clockwise: bool,
    },
}

#[derive(Clone, Debug)]
pub enum Geometry {
    Empty,
    Path {
        cmds: Vec<PathCmd>,
        fill_rule: FillRule,
    },
    Ellipse {
        center: Point,
        rx: f64,
        ry: f64,
    },
    Rect {
        rect: Rect,
        rx: f64,
        ry: f64,
    },
    Line {
        p1: Point,
        p2: Point,
    },
    Group {
        children: Vec<Geometry>,
        fill_rule: FillRule,
    },
    Widened {
        inner: Box<Geometry>,
        width: f64,
    },
    Transformed {
        inner: Box<Geometry>,
        transform: Transform,
    },
    Text {
        text: String,
        size: f64,
        origin: Point,
    },
}

impl Default for Geometry {
    fn default() -> Self {
        Geometry::Empty
    }
}

impl Geometry {
    pub fn stream(cmds: Vec<PathCmd>, fill_rule: FillRule) -> Self {
        Self::Path { cmds, fill_rule }
    }
    pub fn ellipse(center: Point, rx: f64, ry: f64) -> Self {
        Self::Ellipse { center, rx, ry }
    }
    pub fn rect(rect: Rect, rx: f64, ry: f64) -> Self {
        Self::Rect { rect, rx, ry }
    }
    pub fn line(p1: Point, p2: Point) -> Self {
        Self::Line { p1, p2 }
    }
    pub fn group(children: Vec<Geometry>, fill_rule: FillRule) -> Self {
        Self::Group { children, fill_rule }
    }
    pub fn widened(self, width: f64) -> Self {
        Self::Widened {
            inner: Box::new(self),
            width,
        }
    }
    pub fn with_transform(self, transform: Transform) -> Self {
        Self::Transformed {
            inner: Box::new(self),
            transform,
        }
    }
    pub fn outlined(self) -> Self {
        self
    }

    fn bounds(&self) -> Rect {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut add = |p: Point| {
            if p.x.is_finite() && p.y.is_finite() {
                min_x = min_x.min(p.x);
                min_y = min_y.min(p.y);
                max_x = max_x.max(p.x);
                max_y = max_y.max(p.y);
            }
        };
        match self {
            Geometry::Empty => {}
            Geometry::Path { cmds, .. } => {
                for c in cmds {
                    match *c {
                        PathCmd::MoveTo(p, _) | PathCmd::LineTo(p) => add(p),
                        PathCmd::CubicTo(a, b, p) => {
                            add(a);
                            add(b);
                            add(p);
                        }
                        PathCmd::QuadTo(a, p) => {
                            add(a);
                            add(p);
                        }
                        PathCmd::ArcTo { end, .. } => add(end),
                    }
                }
            }
            Geometry::Ellipse { center, rx, ry } => {
                add(Point::new(center.x - rx, center.y - ry));
                add(Point::new(center.x + rx, center.y + ry));
            }
            Geometry::Rect { rect, .. } => {
                add(Point::new(rect.x, rect.y));
                add(Point::new(rect.x + rect.width, rect.y + rect.height));
            }
            Geometry::Line { p1, p2 } => {
                add(*p1);
                add(*p2);
            }
            Geometry::Group { children, .. } => {
                for ch in children {
                    let b = ch.bounds();
                    if b.width > 0.0 || b.height > 0.0 {
                        add(Point::new(b.x, b.y));
                        add(Point::new(b.x + b.width, b.y + b.height));
                    }
                }
            }
            Geometry::Widened { inner, width } => {
                let b = inner.bounds();
                let pad = width * 0.5;
                add(Point::new(b.x - pad, b.y - pad));
                add(Point::new(b.x + b.width + pad, b.y + b.height + pad));
            }
            Geometry::Transformed { inner, .. } => {
                let b = inner.bounds();
                add(Point::new(b.x, b.y));
                add(Point::new(b.x + b.width, b.y + b.height));
            }
            Geometry::Text { text, size, origin } => {
                let w = measure_text(text, *size);
                add(*origin);
                add(Point::new(origin.x + w, origin.y + size));
            }
        }
        if min_x.is_finite() {
            Rect::new(min_x, min_y, (max_x - min_x).max(0.0), (max_y - min_y).max(0.0))
        } else {
            Rect::new(0.0, 0.0, 0.0, 0.0)
        }
    }

    fn build_path_into(&self, pb: &mut PathBuilder) {
        match self {
            Geometry::Empty | Geometry::Text { .. } => {}
            Geometry::Path { cmds, .. } => {
                let mut cur = Point::new(0.0, 0.0);
                let mut cur_closed = false;
                let mut started = false;
                for c in cmds {
                    match *c {
                        PathCmd::MoveTo(p, closed) => {
                            if started && cur_closed {
                                pb.close();
                            }
                            if p.x.is_finite() && p.y.is_finite() {
                                pb.move_to(p.x as f32, p.y as f32);
                                cur = p;
                                cur_closed = closed;
                                started = true;
                            }
                        }
                        PathCmd::LineTo(p) => {
                            if p.x.is_finite() && p.y.is_finite() {
                                pb.line_to(p.x as f32, p.y as f32);
                                cur = p;
                            }
                        }
                        PathCmd::CubicTo(a, b, p) => {
                            if a.x.is_finite() && b.x.is_finite() && p.x.is_finite() {
                                pb.cubic_to(
                                    a.x as f32, a.y as f32, b.x as f32, b.y as f32, p.x as f32, p.y as f32,
                                );
                                cur = p;
                            }
                        }
                        PathCmd::QuadTo(a, p) => {
                            if a.x.is_finite() && p.x.is_finite() {
                                pb.quad_to(a.x as f32, a.y as f32, p.x as f32, p.y as f32);
                                cur = p;
                            }
                        }
                        PathCmd::ArcTo {
                            end,
                            size,
                            rot_deg,
                            is_large,
                            clockwise,
                        } => {
                            append_arc_beziers(pb, cur, size.width, size.height, rot_deg, is_large, clockwise, end);
                            cur = end;
                        }
                    }
                }
                if started && cur_closed {
                    pb.close();
                }
            }
            Geometry::Ellipse { center, rx, ry } => {
                if *rx > 0.0 && *ry > 0.0 {
                    let r = tiny_skia::Rect::from_xywh(
                        (center.x - rx) as f32,
                        (center.y - ry) as f32,
                        (rx * 2.0) as f32,
                        (ry * 2.0) as f32,
                    );
                    if let Some(rect) = r {
                        pb.push_oval(rect);
                    }
                }
            }
            Geometry::Rect { rect, rx, ry } => {
                let rad = rx.min(*ry).min(rect.width * 0.5).min(rect.height * 0.5).max(0.0);
                if rad > 0.01 {
                    append_rounded_rect(pb, *rect, rad);
                } else if let Some(r) =
                    tiny_skia::Rect::from_xywh(rect.x as f32, rect.y as f32, rect.width as f32, rect.height as f32)
                {
                    pb.push_rect(r);
                }
            }
            Geometry::Line { p1, p2 } => {
                pb.move_to(p1.x as f32, p1.y as f32);
                pb.line_to(p2.x as f32, p2.y as f32);
            }
            Geometry::Group { children, .. } => {
                for ch in children {
                    ch.build_path_into(pb);
                }
            }
            Geometry::Widened { inner, .. } | Geometry::Transformed { inner, .. } => inner.build_path_into(pb),
        }
    }

    fn to_path(&self) -> Option<Path> {
        let mut pb = PathBuilder::new();
        self.build_path_into(&mut pb);
        pb.finish()
    }

    fn fill_rule(&self) -> FillRule {
        match self {
            Geometry::Path { fill_rule, .. } | Geometry::Group { fill_rule, .. } => *fill_rule,
            Geometry::Widened { inner, .. } | Geometry::Transformed { inner, .. } => inner.fill_rule(),
            _ => FillRule::EvenOdd,
        }
    }
}

fn append_rounded_rect(pb: &mut PathBuilder, r: Rect, rad: f64) {
    let k = 0.5522847498 * rad;
    let x0 = r.x;
    let y0 = r.y;
    let x1 = r.x + r.width;
    let y1 = r.y + r.height;
    pb.move_to((x0 + rad) as f32, y0 as f32);
    pb.line_to((x1 - rad) as f32, y0 as f32);
    pb.cubic_to((x1 - rad + k) as f32, y0 as f32, x1 as f32, (y0 + rad - k) as f32, x1 as f32, (y0 + rad) as f32);
    pb.line_to(x1 as f32, (y1 - rad) as f32);
    pb.cubic_to(x1 as f32, (y1 - rad + k) as f32, (x1 - rad + k) as f32, y1 as f32, (x1 - rad) as f32, y1 as f32);
    pb.line_to((x0 + rad) as f32, y1 as f32);
    pb.cubic_to((x0 + rad - k) as f32, y1 as f32, x0 as f32, (y1 - rad + k) as f32, x0 as f32, (y1 - rad) as f32);
    pb.line_to(x0 as f32, (y0 + rad) as f32);
    pb.cubic_to(x0 as f32, (y0 + rad - k) as f32, (x0 + rad - k) as f32, y0 as f32, (x0 + rad) as f32, y0 as f32);
    pb.close();
}

/// W3C SVG endpoint-to-center elliptical arc converted into smooth cubic Beziers.
fn append_arc_beziers(
    pb: &mut PathBuilder,
    p1: Point,
    mut rx: f64,
    mut ry: f64,
    rot_deg: f64,
    is_large: bool,
    clockwise: bool,
    p2: Point,
) {
    if (p1.x - p2.x).abs() < 1e-6 && (p1.y - p2.y).abs() < 1e-6 {
        return;
    }
    rx = rx.abs();
    ry = ry.abs();
    if rx < 1e-6 || ry < 1e-6 {
        pb.line_to(p2.x as f32, p2.y as f32);
        return;
    }
    let phi = rot_deg.to_radians();
    let (sin_phi, cos_phi) = phi.sin_cos();
    let dx2 = (p1.x - p2.x) * 0.5;
    let dy2 = (p1.y - p2.y) * 0.5;
    let x1p = cos_phi * dx2 + sin_phi * dy2;
    let y1p = -sin_phi * dx2 + cos_phi * dy2;

    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }
    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let x1p2 = x1p * x1p;
    let y1p2 = y1p * y1p;
    let num = (rx2 * ry2 - rx2 * y1p2 - ry2 * x1p2).max(0.0);
    let den = (rx2 * y1p2 + ry2 * x1p2).max(1e-12);
    let sign = if is_large == clockwise { -1.0 } else { 1.0 };
    let coef = sign * (num / den).sqrt();
    let cxp = coef * rx * y1p / ry;
    let cyp = coef * -ry * x1p / rx;
    let cx = cos_phi * cxp - sin_phi * cyp + (p1.x + p2.x) * 0.5;
    let cy = sin_phi * cxp + cos_phi * cyp + (p1.y + p2.y) * 0.5;

    let ang = |ux: f64, uy: f64, vx: f64, vy: f64| -> f64 {
        let n = ux.hypot(uy) * vx.hypot(vy);
        let c = ((ux * vx + uy * vy) / n.max(1e-12)).clamp(-1.0, 1.0);
        let s = if ux * vy - uy * vx < 0.0 { -1.0 } else { 1.0 };
        s * c.acos()
    };
    let theta1 = ang(1.0, 0.0, (x1p - cxp) / rx, (y1p - cyp) / ry);
    let mut dtheta = ang(
        (x1p - cxp) / rx,
        (y1p - cyp) / ry,
        (-x1p - cxp) / rx,
        (-y1p - cyp) / ry,
    );
    if !clockwise && dtheta > 0.0 {
        dtheta -= std::f64::consts::TAU;
    } else if clockwise && dtheta < 0.0 {
        dtheta += std::f64::consts::TAU;
    }

    let segs = ((dtheta.abs() / (std::f64::consts::FRAC_PI_2)).ceil() as usize).max(1);
    let step = dtheta / segs as f64;
    let t = (4.0 / 3.0) * (step / 4.0).tan();

    let map_pt = |a: f64, dx: f64, dy: f64| -> Point {
        let ex = rx * a.cos() + dx * (-rx * a.sin());
        let ey = ry * a.sin() + dy * (ry * a.cos());
        Point::new(cx + cos_phi * ex - sin_phi * ey, cy + sin_phi * ex + cos_phi * ey)
    };
    for i in 0..segs {
        let a1 = theta1 + step * i as f64;
        let a2 = a1 + step;
        let c1 = map_pt(a1, t, t);
        let c2 = map_pt(a2, -t, -t);
        let end = map_pt(a2, 0.0, 0.0);
        pb.cubic_to(c1.x as f32, c1.y as f32, c2.x as f32, c2.y as f32, end.x as f32, end.y as f32);
    }
}

#[derive(Clone, Debug)]
pub enum Transform {
    Identity,
    Translate(f64, f64),
    Scale(f64, f64, f64, f64),
    Rotate(f64, f64, f64),
    Matrix([f64; 6]),
    Group(Vec<Transform>),
}

impl Transform {
    fn to_skia(&self) -> SkTransform {
        match self {
            Transform::Identity => SkTransform::identity(),
            Transform::Translate(x, y) => SkTransform::from_translate(*x as f32, *y as f32),
            Transform::Scale(sx, sy, cx, cy) => {
                if *cx != 0.0 || *cy != 0.0 {
                    SkTransform::from_translate(*cx as f32, *cy as f32)
                        .pre_scale(*sx as f32, *sy as f32)
                        .pre_translate(-(*cx as f32), -(*cy as f32))
                } else {
                    SkTransform::from_scale(*sx as f32, *sy as f32)
                }
            }
            Transform::Rotate(deg, cx, cy) => {
                if *cx != 0.0 || *cy != 0.0 {
                    SkTransform::from_translate(*cx as f32, *cy as f32)
                        .pre_rotate(*deg as f32)
                        .pre_translate(-(*cx as f32), -(*cy as f32))
                } else {
                    SkTransform::from_rotate(*deg as f32)
                }
            }
            Transform::Matrix([a, b, c, d, e, f]) => {
                SkTransform::from_row(*a as f32, *b as f32, *c as f32, *d as f32, *e as f32, *f as f32)
            }
            Transform::Group(items) => {
                let mut t = SkTransform::identity();
                for item in items {
                    t = t.pre_concat(item.to_skia());
                }
                t
            }
        }
    }
}

/// Premultiplied RGBA pixel buffer used by CatArt's real-time 2D metaball SDF renderer.
pub struct WriteableBitmap {
    pub width: u32,
    pub height: u32,
    pub pixmap: Pixmap,
}

impl WriteableBitmap {
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        Self {
            width: w,
            height: h,
            pixmap: Pixmap::new(w, h).expect("pixmap allocation"),
        }
    }

    /// Accepts WPF `Pbgra32` premultiplied bytes `[B, G, R, A]` and copies into RGBA premultiplied.
    pub fn write_pbgra32(&mut self, pixels: &[u8]) {
        let dst = self.pixmap.data_mut();
        let len = dst.len().min(pixels.len());
        for i in (0..len).step_by(4) {
            dst[i] = pixels[i + 2];
            dst[i + 1] = pixels[i + 1];
            dst[i + 2] = pixels[i];
            dst[i + 3] = pixels[i + 3];
        }
    }
}

/// Pure-vector glyph width & outlines (ASCII + `♥` + `★` + `z`) - zero external font files.
pub fn measure_text(text: &str, size: f64) -> f64 {
    let mut w = 0.0;
    for ch in text.chars() {
        w += match ch {
            '♥' | '★' => size * 0.92,
            ' ' => size * 0.34,
            '.' | '!' | 'i' | 'I' | 'l' => size * 0.32,
            'M' | 'W' => size * 0.72,
            'z' => size * 0.56,
            _ => size * 0.56,
        };
    }
    w
}

fn glyph_strokes(ch: char) -> &'static [&'static [(f64, f64)]] {
    match ch.to_ascii_uppercase() {
        'A' => &[&[(0.0, 1.0), (0.5, 0.0), (1.0, 1.0)], &[(0.18, 0.65), (0.82, 0.65)]],
        'B' => &[&[(0.1, 1.0), (0.1, 0.0), (0.75, 0.0), (0.9, 0.2), (0.75, 0.45), (0.1, 0.45)], &[(0.75, 0.45), (0.95, 0.72), (0.75, 1.0), (0.1, 1.0)]],
        'C' => &[&[(0.9, 0.18), (0.65, 0.0), (0.3, 0.0), (0.1, 0.25), (0.1, 0.75), (0.3, 1.0), (0.65, 1.0), (0.9, 0.82)]],
        'D' => &[&[(0.1, 1.0), (0.1, 0.0), (0.65, 0.0), (0.92, 0.3), (0.92, 0.7), (0.65, 1.0), (0.1, 1.0)]],
        'E' => &[&[(0.88, 0.0), (0.12, 0.0), (0.12, 1.0), (0.88, 1.0)], &[(0.12, 0.48), (0.72, 0.48)]],
        'F' => &[&[(0.88, 0.0), (0.12, 0.0), (0.12, 1.0)], &[(0.12, 0.48), (0.72, 0.48)]],
        'G' => &[&[(0.9, 0.18), (0.65, 0.0), (0.28, 0.0), (0.1, 0.25), (0.1, 0.75), (0.28, 1.0), (0.75, 1.0), (0.92, 0.78), (0.92, 0.52), (0.55, 0.52)]],
        'H' => &[&[(0.12, 0.0), (0.12, 1.0)], &[(0.88, 0.0), (0.88, 1.0)], &[(0.12, 0.5), (0.88, 0.5)]],
        'I' => &[&[(0.5, 0.0), (0.5, 1.0)], &[(0.22, 0.0), (0.78, 0.0)], &[(0.22, 1.0), (0.78, 1.0)]],
        'J' => &[&[(0.82, 0.0), (0.82, 0.78), (0.62, 1.0), (0.3, 1.0), (0.12, 0.8)]],
        'K' => &[&[(0.14, 0.0), (0.14, 1.0)], &[(0.88, 0.0), (0.18, 0.52), (0.88, 1.0)]],
        'L' => &[&[(0.16, 0.0), (0.16, 1.0), (0.88, 1.0)]],
        'M' => &[&[(0.06, 1.0), (0.06, 0.0), (0.5, 0.62), (0.94, 0.0), (0.94, 1.0)]],
        'N' => &[&[(0.12, 1.0), (0.12, 0.0), (0.88, 1.0), (0.88, 0.0)]],
        'O' => &[&[(0.5, 0.0), (0.85, 0.16), (0.92, 0.5), (0.85, 0.84), (0.5, 1.0), (0.15, 0.84), (0.08, 0.5), (0.15, 0.16), (0.5, 0.0)]],
        'P' => &[&[(0.12, 1.0), (0.12, 0.0), (0.72, 0.0), (0.9, 0.2), (0.9, 0.36), (0.72, 0.54), (0.12, 0.54)]],
        'Q' => &[&[(0.5, 0.0), (0.85, 0.16), (0.92, 0.5), (0.85, 0.84), (0.5, 1.0), (0.15, 0.84), (0.08, 0.5), (0.15, 0.16), (0.5, 0.0)], &[(0.6, 0.7), (0.95, 1.05)]],
        'R' => &[&[(0.12, 1.0), (0.12, 0.0), (0.72, 0.0), (0.9, 0.2), (0.9, 0.36), (0.72, 0.54), (0.12, 0.54)], &[(0.5, 0.54), (0.9, 1.0)]],
        'S' => &[&[(0.88, 0.18), (0.68, 0.0), (0.3, 0.0), (0.12, 0.18), (0.12, 0.36), (0.3, 0.48), (0.7, 0.54), (0.88, 0.7), (0.88, 0.85), (0.68, 1.0), (0.28, 1.0), (0.1, 0.82)]],
        'T' => &[&[(0.06, 0.0), (0.94, 0.0)], &[(0.5, 0.0), (0.5, 1.0)]],
        'U' => &[&[(0.12, 0.0), (0.12, 0.75), (0.32, 1.0), (0.68, 1.0), (0.88, 0.75), (0.88, 0.0)]],
        'V' => &[&[(0.08, 0.0), (0.5, 1.0), (0.92, 0.0)]],
        'W' => &[&[(0.04, 0.0), (0.26, 1.0), (0.5, 0.38), (0.74, 1.0), (0.96, 0.0)]],
        'X' => &[&[(0.1, 0.0), (0.9, 1.0)], &[(0.9, 0.0), (0.1, 1.0)]],
        'Y' => &[&[(0.1, 0.0), (0.5, 0.5), (0.9, 0.0)], &[(0.5, 0.5), (0.5, 1.0)]],
        'Z' => &[&[(0.1, 0.0), (0.9, 0.0), (0.1, 1.0), (0.9, 1.0)]],
        '0' => &[&[(0.5, 0.0), (0.86, 0.2), (0.86, 0.8), (0.5, 1.0), (0.14, 0.8), (0.14, 0.2), (0.5, 0.0)]],
        '1' => &[&[(0.3, 0.2), (0.55, 0.0), (0.55, 1.0)], &[(0.25, 1.0), (0.82, 1.0)]],
        '2' => &[&[(0.14, 0.22), (0.4, 0.0), (0.72, 0.0), (0.88, 0.22), (0.88, 0.4), (0.12, 1.0), (0.9, 1.0)]],
        '3' => &[&[(0.14, 0.16), (0.42, 0.0), (0.74, 0.0), (0.88, 0.2), (0.72, 0.48), (0.45, 0.48)], &[(0.72, 0.48), (0.9, 0.72), (0.74, 1.0), (0.36, 1.0), (0.12, 0.84)]],
        '4' => &[&[(0.74, 1.0), (0.74, 0.0), (0.1, 0.68), (0.94, 0.68)]],
        '5' => &[&[(0.86, 0.0), (0.18, 0.0), (0.14, 0.46), (0.68, 0.44), (0.9, 0.64), (0.9, 0.82), (0.68, 1.0), (0.28, 1.0), (0.12, 0.84)]],
        '6' => &[&[(0.8, 0.08), (0.48, 0.0), (0.2, 0.22), (0.12, 0.68), (0.3, 1.0), (0.72, 1.0), (0.88, 0.74), (0.72, 0.48), (0.2, 0.48)]],
        '7' => &[&[(0.12, 0.0), (0.9, 0.0), (0.36, 1.0)]],
        '8' => &[&[(0.5, 0.48), (0.2, 0.36), (0.2, 0.14), (0.5, 0.0), (0.8, 0.14), (0.8, 0.36), (0.5, 0.48), (0.14, 0.66), (0.14, 0.86), (0.5, 1.0), (0.86, 0.86), (0.86, 0.66), (0.5, 0.48)]],
        '9' => &[&[(0.2, 0.92), (0.52, 1.0), (0.8, 0.78), (0.88, 0.32), (0.7, 0.0), (0.28, 0.0), (0.12, 0.26), (0.28, 0.52), (0.8, 0.52)]],
        '!' => &[&[(0.5, 0.0), (0.5, 0.66)], &[(0.5, 0.92), (0.5, 1.0)]],
        '.' => &[&[(0.5, 0.9), (0.5, 1.0)]],
        '-' => &[&[(0.18, 0.52), (0.82, 0.52)]],
        '~' => &[&[(0.08, 0.55), (0.32, 0.38), (0.68, 0.64), (0.92, 0.45)]],
        '/' => &[&[(0.15, 1.0), (0.85, 0.0)]],
        ':' => &[&[(0.5, 0.28), (0.5, 0.34)], &[(0.5, 0.78), (0.5, 0.84)]],
        '(' => &[&[(0.7, 0.0), (0.35, 0.3), (0.35, 0.7), (0.7, 1.0)]],
        ')' => &[&[(0.3, 0.0), (0.65, 0.3), (0.65, 0.7), (0.3, 1.0)]],
        '?' => &[&[(0.18, 0.22), (0.4, 0.0), (0.72, 0.0), (0.88, 0.2), (0.78, 0.42), (0.5, 0.54), (0.5, 0.7)], &[(0.5, 0.92), (0.5, 1.0)]],
        '&' => &[&[(0.9, 1.0), (0.2, 0.32), (0.36, 0.04), (0.68, 0.04), (0.76, 0.28), (0.14, 0.72), (0.28, 1.0), (0.62, 1.0), (0.88, 0.6)]],
        ',' => &[&[(0.55, 0.85), (0.4, 1.08)]],
        _ => &[],
    }
}

fn build_heart_path(x: f64, y: f64, sz: f64) -> Option<Path> {
    let mut pb = PathBuilder::new();
    let cx = x + sz * 0.46;
    let top = y + sz * 0.28;
    let bot = y + sz * 0.86;
    pb.move_to(cx as f32, bot as f32);
    pb.cubic_to(
        (x - sz * 0.05) as f32, (y + sz * 0.52) as f32,
        (x + sz * 0.06) as f32, (y + sz * 0.04) as f32,
        cx as f32, top as f32,
    );
    pb.cubic_to(
        (x + sz * 0.86) as f32, (y + sz * 0.04) as f32,
        (x + sz * 0.97) as f32, (y + sz * 0.52) as f32,
        cx as f32, bot as f32,
    );
    pb.close();
    pb.finish()
}

fn build_star_path(x: f64, y: f64, sz: f64) -> Option<Path> {
    let mut pb = PathBuilder::new();
    let cx = x + sz * 0.46;
    let cy = y + sz * 0.48;
    let r_out = sz * 0.44;
    let r_in = sz * 0.19;
    for i in 0..10 {
        let a = -std::f64::consts::FRAC_PI_2 + (i as f64) * std::f64::consts::PI / 5.0;
        let r = if i % 2 == 0 { r_out } else { r_in };
        let px = (cx + r * a.cos()) as f32;
        let py = (cy + r * a.sin()) as f32;
        if i == 0 {
            pb.move_to(px, py);
        } else {
            pb.line_to(px, py);
        }
    }
    pb.close();
    pb.finish()
}

pub fn draw_vector_text(
    pixmap: &mut PixmapMut,
    text: &str,
    size: f64,
    origin: Point,
    fill: Option<&Brush>,
    pen: Option<&Pen>,
    transform: SkTransform,
    alpha: f64,
    mask: Option<&Mask>,
) {
    let mut cur_x = origin.x;
    for ch in text.chars() {
        let path_opt = match ch {
            '♥' => build_heart_path(cur_x, origin.y, size),
            '★' => build_star_path(cur_x, origin.y, size),
            _ => None,
        };
        if let Some(path) = path_opt {
            if let Some(p) = pen {
                if let Some(ref b) = p.brush {
                    if let Some(sh) = b.to_shader(Rect::new(cur_x, origin.y, size, size), alpha) {
                        let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                        pixmap.stroke_path(&path, &paint, &p.to_stroke(None), transform, mask);
                    }
                }
            }
            if let Some(b) = fill {
                if let Some(sh) = b.to_shader(Rect::new(cur_x, origin.y, size, size), alpha) {
                    let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                    pixmap.fill_path(&path, &paint, SkFillRule::Winding, transform, mask);
                }
            }
            cur_x += size * 0.92;
            continue;
        }

        let adv = match ch {
            ' ' => size * 0.34,
            '.' | '!' | 'i' | 'I' | 'l' => size * 0.32,
            'M' | 'W' => size * 0.72,
            _ => size * 0.56,
        };
        let strokes = glyph_strokes(ch);
        if !strokes.is_empty() {
            let mut pb = PathBuilder::new();
            let h = size * 0.74;
            let y0 = origin.y + size * 0.14;
            let gw = (adv - size * 0.08).max(size * 0.22);
            let x0 = cur_x + size * 0.04;
            for poly in strokes {
                for (i, &(ux, uy)) in poly.iter().enumerate() {
                    let px = (x0 + ux * gw) as f32;
                    let py = (y0 + uy * h) as f32;
                    if i == 0 {
                        pb.move_to(px, py);
                    } else {
                        pb.line_to(px, py);
                    }
                }
            }
            if let Some(path) = pb.finish() {
                let bounds = Rect::new(x0, y0, gw, h);
                if let Some(p) = pen {
                    if let Some(ref b) = p.brush {
                        if let Some(sh) = b.to_shader(bounds, alpha) {
                            let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                            pixmap.stroke_path(&path, &paint, &p.to_stroke(None), transform, mask);
                        }
                    }
                }
                if let Some(b) = fill {
                    if let Some(sh) = b.to_shader(bounds, alpha) {
                        let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                        let st = Stroke {
                            width: (size * 0.15).max(1.2) as f32,
                            line_cap: SkCap::Round,
                            line_join: SkJoin::Round,
                            ..Default::default()
                        };
                        pixmap.stroke_path(&path, &paint, &st, transform, mask);
                    }
                }
            }
        }
        cur_x += adv;
    }
}

#[derive(Clone)]
struct DrawState {
    transform: SkTransform,
    opacity: f64,
    mask: Option<Mask>,
}

/// Drop-in pure-Rust equivalent of WPF `DrawingContext` rendering directly onto `tiny_skia::PixmapMut`.
pub struct DrawingContext<'a> {
    pub pixmap: &'a mut PixmapMut<'a>,
    stack: Vec<DrawState>,
    cur: DrawState,
}

impl<'a> DrawingContext<'a> {
    pub fn new(pixmap: &'a mut PixmapMut<'a>, base_transform: SkTransform) -> Self {
        Self {
            pixmap,
            stack: Vec::with_capacity(16),
            cur: DrawState {
                transform: base_transform,
                opacity: 1.0,
                mask: None,
            },
        }
    }

    pub fn push_transform(&mut self, t: &Transform) {
        self.stack.push(self.cur.clone());
        self.cur.transform = self.cur.transform.pre_concat(t.to_skia());
    }

    pub fn push_opacity(&mut self, op: f64) {
        self.stack.push(self.cur.clone());
        self.cur.opacity *= op.clamp(0.0, 1.0);
    }

    pub fn push_clip(&mut self, geom: &Geometry) {
        self.stack.push(self.cur.clone());
        let (target, extra_tr) = match geom {
            Geometry::Widened { inner, .. } => (inner.as_ref(), None),
            Geometry::Transformed { inner, transform } => (inner.as_ref(), Some(transform.to_skia())),
            other => (other, None),
        };
        if let Some(path) = target.to_path() {
            let tr = match extra_tr {
                Some(et) => self.cur.transform.pre_concat(et),
                None => self.cur.transform,
            };
            let w = self.pixmap.width();
            let h = self.pixmap.height();
            let mut next_mask = self.cur.mask.clone();
            if let Some(ref mut m) = next_mask {
                m.intersect_path(&path, target.fill_rule().to_skia(), true, tr);
            } else if let Some(mut m) = Mask::new(w, h) {
                m.fill_path(&path, target.fill_rule().to_skia(), true, tr);
                next_mask = Some(m);
            }
            self.cur.mask = next_mask;
        }
    }

    pub fn pop(&mut self) {
        if let Some(prev) = self.stack.pop() {
            self.cur = prev;
        }
    }

    pub fn draw_ellipse(&mut self, brush: Option<&Brush>, pen: Option<&Pen>, center: Point, rx: f64, ry: f64) {
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let g = Geometry::ellipse(center, rx, ry);
        self.draw_geometry(brush, pen, &g);
    }

    pub fn draw_rectangle(&mut self, brush: Option<&Brush>, pen: Option<&Pen>, r: Rect) {
        let g = Geometry::rect(r, 0.0, 0.0);
        self.draw_geometry(brush, pen, &g);
    }

    pub fn draw_rounded_rectangle(&mut self, brush: Option<&Brush>, pen: Option<&Pen>, r: Rect, rx: f64, ry: f64) {
        let g = Geometry::rect(r, rx, ry);
        self.draw_geometry(brush, pen, &g);
    }

    pub fn draw_line(&mut self, pen: &Pen, p1: Point, p2: Point) {
        let g = Geometry::line(p1, p2);
        self.draw_geometry(None, Some(pen), &g);
    }

    pub fn draw_geometry(&mut self, brush: Option<&Brush>, pen: Option<&Pen>, geom: &Geometry) {
        match geom {
            Geometry::Empty => {}
            Geometry::Transformed { inner, transform } => {
                self.push_transform(transform);
                self.draw_geometry(brush, pen, inner);
                self.pop();
            }
            Geometry::Text { text, size, origin } => {
                draw_vector_text(
                    self.pixmap,
                    text,
                    *size,
                    *origin,
                    brush,
                    pen,
                    self.cur.transform,
                    self.cur.opacity,
                    self.cur.mask.as_ref(),
                );
            }
            Geometry::Widened { inner, width } => {
                if let Some(path) = inner.to_path() {
                    let b = inner.bounds();
                    if let Some(p) = pen {
                        if let Some(ref pb) = p.brush {
                            if let Some(sh) = pb.to_shader(b, self.cur.opacity) {
                                let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                                let st = Stroke {
                                    width: (width + p.thickness * 2.0) as f32,
                                    line_cap: SkCap::Round,
                                    line_join: SkJoin::Round,
                                    ..Default::default()
                                };
                                self.pixmap.stroke_path(&path, &paint, &st, self.cur.transform, self.cur.mask.as_ref());
                            }
                        }
                    }
                    if let Some(fb) = brush {
                        if let Some(sh) = fb.to_shader(b, self.cur.opacity) {
                            let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                            let st = Stroke {
                                width: (*width).max(0.1) as f32,
                                line_cap: SkCap::Round,
                                line_join: SkJoin::Round,
                                ..Default::default()
                            };
                            self.pixmap.stroke_path(&path, &paint, &st, self.cur.transform, self.cur.mask.as_ref());
                        }
                    }
                }
            }
            // Union-friendly group draw: stroke ALL children first, fill ALL children on top (zero seams).
            Geometry::Group { children, fill_rule } if brush.is_some() && pen.is_some() => {
                let b = geom.bounds();
                if let Some(p) = pen {
                    if let Some(ref pb) = p.brush {
                        if p.thickness > 0.0 {
                            if let Some(sh) = pb.to_shader(b, self.cur.opacity) {
                                let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                                let st = p.to_stroke(None);
                                for ch in children {
                                    if let Some(path) = ch.to_path() {
                                        self.pixmap.stroke_path(&path, &paint, &st, self.cur.transform, self.cur.mask.as_ref());
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(fb) = brush {
                    if let Some(sh) = fb.to_shader(b, self.cur.opacity) {
                        let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                        for ch in children {
                            if let Some(path) = ch.to_path() {
                                self.pixmap.fill_path(&path, &paint, fill_rule.to_skia(), self.cur.transform, self.cur.mask.as_ref());
                            }
                        }
                    }
                }
            }
            other => {
                if let Some(path) = other.to_path() {
                    let b = other.bounds();
                    if let Some(fb) = brush {
                        if let Some(sh) = fb.to_shader(b, self.cur.opacity) {
                            let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                            self.pixmap.fill_path(&path, &paint, other.fill_rule().to_skia(), self.cur.transform, self.cur.mask.as_ref());
                        }
                    }
                    if let Some(p) = pen {
                        if p.thickness > 0.0 {
                            if let Some(ref pb) = p.brush {
                                if let Some(sh) = pb.to_shader(b, self.cur.opacity) {
                                    let paint = Paint { shader: sh, anti_alias: true, ..Default::default() };
                                    self.pixmap.stroke_path(&path, &paint, &p.to_stroke(None), self.cur.transform, self.cur.mask.as_ref());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn draw_image(&mut self, bmp: &WriteableBitmap, dst: Rect) {
        let sx = (dst.width / bmp.width as f64) as f32;
        let sy = (dst.height / bmp.height as f64) as f32;
        let t = self.cur.transform
            .pre_translate(dst.x as f32, dst.y as f32)
            .pre_scale(sx, sy);
        let paint = tiny_skia::PixmapPaint {
            opacity: self.cur.opacity as f32,
            quality: tiny_skia::FilterQuality::Bilinear,
            ..Default::default()
        };
        self.pixmap.draw_pixmap(0, 0, bmp.pixmap.as_ref(), &paint, t, self.cur.mask.as_ref());
    }

    pub fn draw_text(&mut self, text: &str, size: f64, brush: &Brush, origin: Point) {
        draw_vector_text(
            self.pixmap,
            text,
            size,
            origin,
            Some(brush),
            None,
            self.cur.transform,
            self.cur.opacity,
            self.cur.mask.as_ref(),
        );
    }
}

/// Shared function-alias type for 2D coordinate projection callbacks (`Side`, `Front`, `Back`, etc.).
pub type ProjFn = Rc<dyn Fn(f64, f64) -> Point>;
