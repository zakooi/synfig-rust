//! Các lớp đồ họa (tương đương Layer trong Synfig, phiên bản tối giản).
//!
//! Mọi tham số số học / màu sắc đều là `Animated<T>` nên có thể gắn
//! waypoint để hoạt hình. Thứ tự layer trong `Canvas.layers` chính là thứ
//! tự vẽ từ dưới lên trên (giống Synfig).

use crate::value::{Animated, Color, Interpolation, Point, Time, Waypoint};

/// Giá trị tham số đã phân tích, dùng khi gắn waypoint từ DSL.
#[derive(Debug, Clone, PartialEq)]
pub enum ParamValue {
    Num(f64),
    Color(Color),
    Points(Vec<Point>),
}

#[derive(Debug, Clone)]
pub enum Layer {
    Gradient {
        name: String,
        from: Animated<Color>,
        to: Animated<Color>,
        angle: f64,
        opacity: Animated<f64>,
    },
    Circle {
        name: String,
        cx: Animated<f64>,
        cy: Animated<f64>,
        rx: Animated<f64>,
        ry: Animated<f64>,
        fill: Animated<Color>,
        opacity: Animated<f64>,
    },
    Rect {
        name: String,
        x: Animated<f64>,
        y: Animated<f64>,
        w: Animated<f64>,
        h: Animated<f64>,
        rot: Animated<f64>,
        fill: Animated<Color>,
        opacity: Animated<f64>,
    },
    Star {
        name: String,
        cx: Animated<f64>,
        cy: Animated<f64>,
        outer: Animated<f64>,
        inner_ratio: f64,
        points: u32,
        rot: Animated<f64>,
        fill: Animated<Color>,
        opacity: Animated<f64>,
    },
    Polyline {
        name: String,
        points: Animated<Vec<Point>>,
        stroke: Animated<Color>,
        width: Animated<f64>,
        fill: Option<Animated<Color>>,
        opacity: Animated<f64>,
    },
    Text {
        name: String,
        x: Animated<f64>,
        y: Animated<f64>,
        size: Animated<f64>,
        fill: Animated<Color>,
        content: String,
        opacity: Animated<f64>,
    },
}

fn expect_num(p: &str, v: ParamValue) -> Result<f64, String> {
    match v {
        ParamValue::Num(n) => Ok(n),
        _ => Err(format!("tham số '{p}' cần giá trị số")),
    }
}

fn expect_color(p: &str, v: ParamValue) -> Result<Color, String> {
    match v {
        ParamValue::Color(c) => Ok(c),
        _ => Err(format!("tham số '{p}' cần màu #rrggbb")),
    }
}

fn expect_points(p: &str, v: ParamValue) -> Result<Vec<Point>, String> {
    match v {
        ParamValue::Points(pts) => Ok(pts),
        _ => Err(format!("tham số '{p}' cần danh sách điểm \"x,y x,y ...\"")),
    }
}

impl Layer {
    pub fn gradient(name: &str, from: Color, to: Color, angle: f64) -> Self {
        Layer::Gradient {
            name: name.into(),
            from: Animated::constant(from),
            to: Animated::constant(to),
            angle,
            opacity: Animated::constant(1.0),
        }
    }

    pub fn circle(name: &str, cx: f64, cy: f64, r: f64, fill: Color) -> Self {
        Layer::Circle {
            name: name.into(),
            cx: Animated::constant(cx),
            cy: Animated::constant(cy),
            rx: Animated::constant(r),
            ry: Animated::constant(r),
            fill: Animated::constant(fill),
            opacity: Animated::constant(1.0),
        }
    }

    pub fn rect(name: &str, x: f64, y: f64, w: f64, h: f64, fill: Color) -> Self {
        Layer::Rect {
            name: name.into(),
            x: Animated::constant(x),
            y: Animated::constant(y),
            w: Animated::constant(w),
            h: Animated::constant(h),
            rot: Animated::constant(0.0),
            fill: Animated::constant(fill),
            opacity: Animated::constant(1.0),
        }
    }

    pub fn star(name: &str, cx: f64, cy: f64, outer: f64, inner_ratio: f64, points: u32, fill: Color) -> Self {
        Layer::Star {
            name: name.into(),
            cx: Animated::constant(cx),
            cy: Animated::constant(cy),
            outer: Animated::constant(outer),
            inner_ratio,
            points,
            rot: Animated::constant(0.0),
            fill: Animated::constant(fill),
            opacity: Animated::constant(1.0),
        }
    }

    pub fn polyline(name: &str, pts: Vec<Point>, stroke: Color, width: f64) -> Self {
        Layer::Polyline {
            name: name.into(),
            points: Animated::constant(pts),
            stroke: Animated::constant(stroke),
            width: Animated::constant(width),
            fill: None,
            opacity: Animated::constant(1.0),
        }
    }

    pub fn text(name: &str, x: f64, y: f64, size: f64, fill: Color, content: &str) -> Self {
        Layer::Text {
            name: name.into(),
            x: Animated::constant(x),
            y: Animated::constant(y),
            size: Animated::constant(size),
            fill: Animated::constant(fill),
            content: content.into(),
            opacity: Animated::constant(1.0),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Layer::Gradient { name, .. }
            | Layer::Circle { name, .. }
            | Layer::Rect { name, .. }
            | Layer::Star { name, .. }
            | Layer::Polyline { name, .. }
            | Layer::Text { name, .. } => name,
        }
    }

    pub fn opacity_at(&self, t: Time) -> f64 {
        match self {
            Layer::Gradient { opacity, .. }
            | Layer::Circle { opacity, .. }
            | Layer::Rect { opacity, .. }
            | Layer::Star { opacity, .. }
            | Layer::Polyline { opacity, .. }
            | Layer::Text { opacity, .. } => opacity.value_at(t),
        }
    }

    /// Gắn một waypoint vào tham số `param` của layer (dùng bởi DSL `wp`).
    pub fn apply(
        &mut self,
        param: &str,
        t: Time,
        v: ParamValue,
        before: Interpolation,
        after: Interpolation,
    ) -> Result<(), String> {
        match self {
            Layer::Gradient { from, to, opacity, .. } => match param {
                "from" => from.add(Waypoint::new(t, expect_color(param, v)?, before, after)),
                "to" => to.add(Waypoint::new(t, expect_color(param, v)?, before, after)),
                "opacity" => opacity.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                _ => return Err(format!("layer '{}' không có tham số '{param}'", self.name())),
            },
            Layer::Circle { cx, cy, rx, ry, fill, opacity, .. } => match param {
                "cx" => cx.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "cy" => cy.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "rx" => rx.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "ry" => ry.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "fill" => fill.add(Waypoint::new(t, expect_color(param, v)?, before, after)),
                "opacity" => opacity.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                _ => return Err(format!("layer '{}' không có tham số '{param}'", self.name())),
            },
            Layer::Rect { x, y, w, h, rot, fill, opacity, .. } => match param {
                "x" => x.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "y" => y.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "w" => w.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "h" => h.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "rot" => rot.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "fill" => fill.add(Waypoint::new(t, expect_color(param, v)?, before, after)),
                "opacity" => opacity.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                _ => return Err(format!("layer '{}' không có tham số '{param}'", self.name())),
            },
            Layer::Star { cx, cy, outer, rot, fill, opacity, .. } => match param {
                "cx" => cx.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "cy" => cy.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "outer" => outer.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "rot" => rot.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "fill" => fill.add(Waypoint::new(t, expect_color(param, v)?, before, after)),
                "opacity" => opacity.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "inner" | "points" => {
                    return Err(format!(
                        "tham số '{param}' của layer '{}' là tĩnh — đặt khi tạo layer",
                        self.name()
                    ))
                }
                _ => return Err(format!("layer '{}' không có tham số '{param}'", self.name())),
            },
            Layer::Polyline { points, stroke, width, fill, opacity, .. } => match param {
                "points" => points.add(Waypoint::new(t, expect_points(param, v)?, before, after)),
                "stroke" => stroke.add(Waypoint::new(t, expect_color(param, v)?, before, after)),
                "width" => width.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "fill" => {
                    let c = expect_color(param, v)?;
                    match fill {
                        Some(f) => f.add(Waypoint::new(t, c, before, after)),
                        None => *fill = Some(Animated::constant(c)),
                    }
                }
                "opacity" => opacity.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                _ => return Err(format!("layer '{}' không có tham số '{param}'", self.name())),
            },
            Layer::Text { x, y, size, fill, opacity, .. } => match param {
                "x" => x.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "y" => y.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "size" => size.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                "fill" => fill.add(Waypoint::new(t, expect_color(param, v)?, before, after)),
                "opacity" => opacity.add(Waypoint::new(t, expect_num(param, v)?, before, after)),
                _ => return Err(format!("layer '{}' không có tham số '{param}'", self.name())),
            },
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_waypoint_to_circle() {
        let mut c = Layer::circle("sun", 0.0, 0.0, 10.0, Color::new(255, 255, 0));
        c.apply(
            "cx",
            2.0,
            ParamValue::Num(100.0),
            Interpolation::Linear,
            Interpolation::Linear,
        )
        .unwrap();
        assert!(c.apply("nope", 0.0, ParamValue::Num(1.0), Interpolation::Linear, Interpolation::Linear).is_err());
        if let Layer::Circle { cx, .. } = &c {
            assert_eq!(cx.value_at(1.0), 50.0);
            assert_eq!(cx.value_at(0.0), 0.0);
        } else {
            panic!("sai kiểu layer");
        }
    }
}
