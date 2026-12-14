//! Định dạng cảnh `.synfi` — DSL văn bản dùng chung cho CLI và lớp AI.
//!
//! Cú pháp (mỗi dòng một lệnh; `#` ở đầu dòng là chú thích):
//!
//! ```text
//! canvas 1280 720
//! fps 30
//! duration 5
//! bg gradient #0a1130 #2c5587 0
//! layer circle sun cx=640 cy=200 r=60 fill=#ffd75e
//! layer star s1 cx=300 cy=150 outer=14 inner=0.5 points=5 fill=#ffe9a0
//! layer poly hills points="0,600 400,500 800,580 1280,520" stroke=#16294d width=4
//! layer text title x=640 y=80 size=40 fill=#fff "Hello"
//! wp sun.cx 0 640 linear
//! wp sun.cx 2.5 900 ease 2 2
//! ```
//!
//! Kiểu nội suy: `clamped | constant | linear | ease [p q]`.

use crate::canvas::{fmt_num, Canvas};
use crate::layer::{Layer, ParamValue};
use crate::value::{Animated, Color, Interpolation, Point, Time};
use std::fmt::Write as _;

#[derive(Debug, Clone)]
pub struct Scene {
    pub canvas: Canvas,
}

const DEFAULT_W: u32 = 1280;
const DEFAULT_H: u32 = 720;
const DEFAULT_FPS: f64 = 30.0;
const DEFAULT_DUR: Time = 5.0;

/// Tách dòng thành token, hỗ trợ chuỗi trong dấu ngoặc kép.
pub fn tokenize(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    for c in line.chars() {
        if in_q {
            if c == '"' {
                in_q = false;
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_q = true;
        } else if c.is_whitespace() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn arg<'a>(tok: &'a [String], i: usize, what: &str) -> Result<&'a String, String> {
    tok.get(i).ok_or_else(|| format!("thiếu {what}"))
}

fn num(tok: &[String], i: usize, what: &str) -> Result<f64, String> {
    let s = arg(tok, i, what)?;
    s.parse::<f64>().map_err(|_| format!("'{s}' không phải số ({what})"))
}

fn parse_points(s: &str) -> Result<Vec<Point>, String> {
    let mut pts = Vec::new();
    for chunk in s.split_whitespace() {
        let (x, y) = chunk
            .split_once(',')
            .ok_or_else(|| format!("điểm phải dạng x,y: '{chunk}'"))?;
        let x: f64 = x.parse().map_err(|_| format!("tọa độ không hợp lệ: '{chunk}'"))?;
        let y: f64 = y.parse().map_err(|_| format!("tọa độ không hợp lệ: '{chunk}'"))?;
        pts.push(Point::new(x, y));
    }
    if pts.is_empty() {
        return Err("cần ít nhất 1 điểm".into());
    }
    Ok(pts)
}

pub fn parse(src: &str) -> Result<Scene, String> {
    let mut width = DEFAULT_W;
    let mut height = DEFAULT_H;
    let mut fps = DEFAULT_FPS;
    let mut duration = DEFAULT_DUR;
    let mut layers: Vec<Layer> = Vec::new();

    for (idx, raw) in src.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let tok = tokenize(line);
        if tok.is_empty() {
            continue;
        }
        let err = |m: String| format!("dòng {}: {}", idx + 1, m);
        let cmd = tok[0].as_str();
        match cmd {
            "canvas" => {
                width = arg(&tok, 1, "chiều rộng")
                    .map_err(|e| err(e))?
                    .parse::<u32>()
                    .map_err(|_| err("chiều rộng không hợp lệ".into()))?;
                height = arg(&tok, 2, "chiều cao")
                    .map_err(|e| err(e))?
                    .parse::<u32>()
                    .map_err(|_| err("chiều cao không hợp lệ".into()))?;
            }
            "fps" => fps = num(&tok, 1, "fps").map_err(err)?,
            "duration" => duration = num(&tok, 1, "thời lượng").map_err(err)?,
            "bg" => {
                if tok.get(1).map(|s| s.as_str()) != Some("gradient") {
                    return Err(err("cú pháp: bg gradient <màu1> <màu2> [góc]".into()));
                }
                let c1 = Color::parse(arg(&tok, 2, "màu 1").map_err(|e| err(e))?).map_err(|e| err(e))?;
                let c2 = Color::parse(arg(&tok, 3, "màu 2").map_err(|e| err(e))?).map_err(|e| err(e))?;
                let angle = match tok.get(4) {
                    Some(s) => s.parse::<f64>().map_err(|_| err("góc không hợp lệ".into()))?,
                    None => 0.0,
                };
                layers.retain(|l| l.name() != "bg");
                layers.insert(
                    0,
                    Layer::Gradient {
                        name: "bg".into(),
                        from: Animated::constant(c1),
                        to: Animated::constant(c2),
                        angle,
                        opacity: Animated::constant(1.0),
                    },
                );
            }
            "layer" => {
                let kind = arg(&tok, 1, "loại layer").map_err(|e| err(e))?.clone();
                let name = arg(&tok, 2, "tên layer").map_err(|e| err(e))?.clone();
                let mut attrs: Vec<(String, String)> = Vec::new();
                let mut positional: Vec<String> = Vec::new();
                for t in &tok[3..] {
                    match t.find('=') {
                        Some(eq) => attrs.push((t[..eq].to_string(), t[eq + 1..].to_string())),
                        None => positional.push(t.clone()),
                    }
                }
                let get = |k: &str| attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
                let fattr = |k: &str, d: f64| -> Result<f64, String> {
                    match get(k) {
                        Some(v) => v
                            .parse::<f64>()
                            .map_err(|_| err(format!("'{v}' không phải số (thuộc tính {k})"))),
                        None => Ok(d),
                    }
                };
                let color_attr = |k: &str, d: Color| -> Result<Color, String> {
                    match get(k) {
                        Some(v) => Color::parse(&v).map_err(err),
                        None => Ok(d),
                    }
                };
                let white = Color::new(255, 255, 255);
                let layer = match kind.as_str() {
                    "circle" => Layer::Circle {
                        name: name.clone(),
                        cx: Animated::constant(fattr("cx", 0.0)?),
                        cy: Animated::constant(fattr("cy", 0.0)?),
                        rx: Animated::constant(fattr("rx", fattr("r", 32.0)?)?),
                        ry: Animated::constant(fattr("ry", fattr("r", 32.0)?)?),
                        fill: Animated::constant(color_attr("fill", white)?),
                        opacity: Animated::constant(fattr("opacity", 1.0)?),
                    },
                    "rect" => Layer::Rect {
                        name: name.clone(),
                        x: Animated::constant(fattr("x", 0.0)?),
                        y: Animated::constant(fattr("y", 0.0)?),
                        w: Animated::constant(fattr("w", 64.0)?),
                        h: Animated::constant(fattr("h", 64.0)?),
                        rot: Animated::constant(fattr("rot", 0.0)?),
                        fill: Animated::constant(color_attr("fill", white)?),
                        opacity: Animated::constant(fattr("opacity", 1.0)?),
                    },
                    "star" => Layer::Star {
                        name: name.clone(),
                        cx: Animated::constant(fattr("cx", 0.0)?),
                        cy: Animated::constant(fattr("cy", 0.0)?),
                        outer: Animated::constant(fattr("outer", 40.0)?),
                        inner_ratio: fattr("inner", 0.5)?,
                        points: match get("points") {
                            Some(v) => v
                                .parse::<u32>()
                                .map_err(|_| err(format!("'{v}' không phải số cánh sao")))?,
                            None => 5,
                        },
                        rot: Animated::constant(fattr("rot", 0.0)?),
                        fill: Animated::constant(color_attr("fill", white)?),
                        opacity: Animated::constant(fattr("opacity", 1.0)?),
                    },
                    "poly" => Layer::Polyline {
                        name: name.clone(),
                        points: Animated::constant(parse_points(
                            &get("points").ok_or_else(|| err("layer poly cần points=\"x,y x,y ...\"".into()))?,
                        )?),
                        stroke: Animated::constant(color_attr("stroke", white)?),
                        width: Animated::constant(fattr("width", 2.0)?),
                        fill: match get("fill") {
                            Some(v) => Some(Animated::constant(Color::parse(&v).map_err(err)?)),
                            None => None,
                        },
                        opacity: Animated::constant(fattr("opacity", 1.0)?),
                    },
                    "text" => Layer::Text {
                        name: name.clone(),
                        x: Animated::constant(fattr("x", 0.0)?),
                        y: Animated::constant(fattr("y", 0.0)?),
                        size: Animated::constant(fattr("size", 24.0)?),
                        fill: Animated::constant(color_attr("fill", white)?),
                        content: if positional.is_empty() {
                            get("text").unwrap_or_default()
                        } else {
                            positional.join(" ")
                        },
                        opacity: Animated::constant(fattr("opacity", 1.0)?),
                    },
                    other => {
                        return Err(err(format!(
                            "loại layer không rõ: '{other}' (circle|rect|star|poly|text)"
                        )))
                    }
                };
                layers.push(layer);
            }
            "wp" | "param" => {
                let target = arg(&tok, 1, "đích layer.param").map_err(|e| err(e))?;
                let (lname, pname) = target
                    .split_once('.')
                    .ok_or_else(|| err(format!("đích phải dạng layer.param: '{target}'")))?;
                let t = num(&tok, 2, "thời điểm").map_err(|e| err(e))?;
                let vtok = arg(&tok, 3, "giá trị").map_err(|e| err(e))?;
                let interp = match tok.get(4).map(|s| s.as_str()) {
                    Some("clamped") => Interpolation::Clamped,
                    Some("constant") => Interpolation::Constant,
                    Some("linear") | None => Interpolation::Linear,
                    Some("ease") => {
                        let p = match tok.get(5) {
                            Some(s) => s.parse::<f64>().map_err(|_| err("ease p không hợp lệ".into()))?,
                            None => 2.0,
                        };
                        let q = match tok.get(6) {
                            Some(s) => s.parse::<f64>().map_err(|_| err("ease q không hợp lệ".into()))?,
                            None => 2.0,
                        };
                        Interpolation::Ease { p, q }
                    }
                    Some(other) => {
                        return Err(err(format!(
                            "kiểu nội suy không rõ: '{other}' (clamped|constant|linear|ease)"
                        )))
                    }
                };
                let value = match pname {
                    "fill" | "stroke" | "from" | "to" => {
                        ParamValue::Color(Color::parse(vtok).map_err(|e| err(e))?)
                    }
                    "points" => ParamValue::Points(parse_points(vtok).map_err(|e| err(e))?),
                    _ => ParamValue::Num(
                        vtok.parse::<f64>().map_err(|_| err(format!("'{vtok}' không phải số")))?,
                    ),
                };
                let layer = layers
                    .iter_mut()
                    .find(|l| l.name() == lname)
                    .ok_or_else(|| err(format!("không thấy layer '{lname}'")))?;
                layer
                    .apply(pname, t, value, interp, interp)
                    .map_err(|e| err(e))?;
            }
            other => {
                return Err(err(format!(
                    "lệnh không rõ: '{other}' (canvas|fps|duration|bg|layer|wp)"
                )))
            }
        }
    }

    let mut canvas = Canvas::new(width, height, fps, duration);
    canvas.layers = layers;
    Ok(Scene { canvas })
}

/// Xuất lại cảnh thành DSL (round-trip, dùng để lưu kết quả từ AI).
pub fn emit(scene: &Scene) -> String {
    emit_canvas(&scene.canvas)
}

pub fn emit_canvas(canvas: &Canvas) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# scene được sinh bởi synfig-rs");
    let _ = writeln!(out, "canvas {} {}", canvas.width, canvas.height);
    let _ = writeln!(out, "fps {}", fmt_num(canvas.fps));
    let _ = writeln!(out, "duration {}", fmt_num(canvas.end - canvas.begin));
    for layer in &canvas.layers {
        emit_layer(layer, &mut out);
    }
    out
}

fn interp_name(i: &Interpolation) -> String {
    match i {
        Interpolation::Clamped => "clamped".into(),
        Interpolation::Constant => "constant".into(),
        Interpolation::Linear => "linear".into(),
        Interpolation::Ease { p, q } => format!("ease {} {}", fmt_num(*p), fmt_num(*q)),
    }
}

fn emit_wps(out: &mut String, lname: &str, pname: &str, a: &Animated<f64>) {
    for w in a.waypoints() {
        if w.time > 1e-9 {
            let _ = writeln!(
                out,
                "wp {}.{} {} {} {}",
                lname,
                pname,
                fmt_num(w.time),
                fmt_num(w.value),
                interp_name(&w.before)
            );
        }
    }
}

fn emit_wpc(out: &mut String, lname: &str, pname: &str, a: &Animated<Color>) {
    for w in a.waypoints() {
        if w.time > 1e-9 {
            let _ = writeln!(
                out,
                "wp {}.{} {} {} {}",
                lname,
                pname,
                fmt_num(w.time),
                w.value.to_hex(),
                interp_name(&w.before)
            );
        }
    }
}

fn emit_wpp(out: &mut String, lname: &str, pname: &str, a: &Animated<Vec<Point>>) {
    for w in a.waypoints() {
        if w.time > 1e-9 {
            let pts = w
                .value
                .iter()
                .map(|p| format!("{},{}", fmt_num(p.x), fmt_num(p.y)))
                .collect::<Vec<_>>()
                .join(" ");
            let _ = writeln!(
                out,
                "wp {}.{} {} \"{}\" {}",
                lname,
                pname,
                fmt_num(w.time),
                pts,
                interp_name(&w.before)
            );
        }
    }
}

fn base_num(a: &Animated<f64>, d: f64) -> f64 {
    if a.is_empty() {
        d
    } else {
        a.value_at(0.0)
    }
}

fn base_color(a: &Animated<Color>, d: Color) -> Color {
    if a.is_empty() {
        d
    } else {
        a.value_at(0.0)
    }
}

fn emit_layer(layer: &Layer, out: &mut String) {
    let name = layer.name();
    match layer {
        Layer::Gradient { from, to, angle, .. } => {
            let _ = writeln!(
                out,
                "bg gradient {} {} {}",
                base_color(from, Color::new(0, 0, 0)).to_hex(),
                base_color(to, Color::new(0, 0, 0)).to_hex(),
                fmt_num(*angle)
            );
            emit_wpc(out, name, "from", from);
            emit_wpc(out, name, "to", to);
        }
        Layer::Circle { cx, cy, rx, ry, fill, .. } => {
            let _ = writeln!(
                out,
                "layer circle {} cx={} cy={} rx={} ry={} fill={}",
                name,
                fmt_num(base_num(cx, 0.0)),
                fmt_num(base_num(cy, 0.0)),
                fmt_num(base_num(rx, 32.0)),
                fmt_num(base_num(ry, 32.0)),
                base_color(fill, Color::new(255, 255, 255)).to_hex()
            );
            for (p, a) in [("cx", cx), ("cy", cy), ("rx", rx), ("ry", ry)] {
                emit_wps(out, name, p, a);
            }
            emit_wpc(out, name, "fill", fill);
        }
        Layer::Rect { x, y, w, h, rot, fill, .. } => {
            let _ = writeln!(
                out,
                "layer rect {} x={} y={} w={} h={} rot={} fill={}",
                name,
                fmt_num(base_num(x, 0.0)),
                fmt_num(base_num(y, 0.0)),
                fmt_num(base_num(w, 64.0)),
                fmt_num(base_num(h, 64.0)),
                fmt_num(base_num(rot, 0.0)),
                base_color(fill, Color::new(255, 255, 255)).to_hex()
            );
            for (p, a) in [("x", x), ("y", y), ("w", w), ("h", h), ("rot", rot)] {
                emit_wps(out, name, p, a);
            }
            emit_wpc(out, name, "fill", fill);
        }
        Layer::Star { cx, cy, outer, inner_ratio, points, rot, fill, .. } => {
            let _ = writeln!(
                out,
                "layer star {} cx={} cy={} outer={} inner={} points={} rot={} fill={}",
                name,
                fmt_num(base_num(cx, 0.0)),
                fmt_num(base_num(cy, 0.0)),
                fmt_num(base_num(outer, 40.0)),
                fmt_num(*inner_ratio),
                points,
                fmt_num(base_num(rot, 0.0)),
                base_color(fill, Color::new(255, 255, 255)).to_hex()
            );
            for (p, a) in [("cx", cx), ("cy", cy), ("outer", outer), ("rot", rot)] {
                emit_wps(out, name, p, a);
            }
            emit_wpc(out, name, "fill", fill);
        }
        Layer::Polyline { points, stroke, width, fill, .. } => {
            let pts = if points.is_empty() {
                String::new()
            } else {
                points
                    .value_at(0.0)
                    .iter()
                    .map(|p| format!("{},{}", fmt_num(p.x), fmt_num(p.y)))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let fill_part = match fill {
                Some(f) => format!(" fill={}", f.value_at(0.0).to_hex()),
                None => String::new(),
            };
            let _ = writeln!(
                out,
                "layer poly {} points=\"{}\" stroke={} width={}{}",
                name,
                pts,
                base_color(stroke, Color::new(255, 255, 255)).to_hex(),
                fmt_num(base_num(width, 2.0)),
                fill_part
            );
            emit_wpp(out, name, "points", points);
            emit_wpc(out, name, "stroke", stroke);
            emit_wps(out, name, "width", width);
        }
        Layer::Text { x, y, size, fill, content, .. } => {
            let _ = writeln!(
                out,
                "layer text {} x={} y={} size={} fill={} \"{}\"",
                name,
                fmt_num(base_num(x, 0.0)),
                fmt_num(base_num(y, 0.0)),
                fmt_num(base_num(size, 24.0)),
                base_color(fill, Color::new(255, 255, 255)).to_hex(),
                content
            );
            for (p, a) in [("x", x), ("y", y), ("size", size)] {
                emit_wps(out, name, p, a);
            }
            emit_wpc(out, name, "fill", fill);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_roundtrip() {
        let src = r#"
# demo
canvas 320 240
fps 30
duration 2
bg gradient #0a1130 #2c5587
layer circle sun cx=160 cy=120 r=40 fill=#ffd75e
wp sun.cx 1 260 ease 2 2
"#;
        let scene = parse(src).unwrap();
        assert_eq!(scene.canvas.width, 320);
        assert_eq!(scene.canvas.layers.len(), 2);
        let sun = scene.canvas.layer("sun").unwrap();
        assert_eq!(sun.name(), "sun");
        let emitted = emit(&scene);
        let re = parse(&emitted).unwrap();
        assert_eq!(re.canvas.width, 320);
        assert_eq!(re.canvas.layers.len(), 2);
        // giá trị hoạt hình giữ nguyên sau round-trip
        let cx = match re.canvas.layer("sun").unwrap() {
            Layer::Circle { cx, .. } => cx.value_at(0.5),
            _ => panic!(),
        };
        assert!((cx - 210.0).abs() < 1e-9, "giữa chặng ease(2,2) phải là 210, được {cx}");
    }

    #[test]
    fn errors_have_line_numbers() {
        let e = parse("layer circle\n").unwrap_err();
        assert!(e.contains("dòng 1"), "{e}");
        let e2 = parse("wp nope.cx 0 5\n").unwrap_err();
        assert!(e2.contains("không thấy layer"), "{e2}");
    }
}
