//! Canvas — khung vẽ (tương đương Canvas của Synfig) và renderer SVG.

use crate::layer::Layer;
use crate::svg::SvgBuilder;
use crate::value::{Color, Point, Time};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub begin: Time,
    pub end: Time,
    pub layers: Vec<Layer>,
}

impl Canvas {
    pub fn new(width: u32, height: u32, fps: f64, duration: Time) -> Self {
        Canvas {
            width,
            height,
            fps,
            begin: 0.0,
            end: duration,
            layers: Vec::new(),
        }
    }

    pub fn layer(&self, name: &str) -> Option<&Layer> {
        self.layers.iter().find(|l| l.name() == name)
    }

    pub fn layer_mut(&mut self, name: &str) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|l| l.name() == name)
    }

    pub fn remove_layer(&mut self, name: &str) -> bool {
        let before = self.layers.len();
        self.layers.retain(|l| l.name() != name);
        self.layers.len() != before
    }

    /// Các mốc thời gian của từng frame trong [begin, end].
    pub fn frame_times(&self) -> Vec<Time> {
        let span = (self.end - self.begin).max(0.0);
        let n = ((span * self.fps).ceil() as i64).max(1);
        (0..n).map(|i| self.begin + i as f64 / self.fps).collect()
    }

    /// Render một frame tại thời điểm `t` thành chuỗi SVG.
    pub fn render_frame(&self, t: Time) -> String {
        let mut svg = SvgBuilder::new(self.width, self.height);
        for layer in &self.layers {
            render_layer(layer, t, self.width, self.height, &mut svg);
        }
        svg.build()
    }

    /// Render toàn bộ ra thư mục `dir`: frame_0000.svg, ... và index.html.
    pub fn render_dir(&self, dir: &Path, html: bool) -> Result<Vec<PathBuf>, String> {
        fs::create_dir_all(dir)
            .map_err(|e| format!("không tạo được thư mục {}: {e}", dir.display()))?;
        let mut files = Vec::new();
        for (i, t) in self.frame_times().iter().enumerate() {
            let svg = self.render_frame(*t);
            let p = dir.join(format!("frame_{:04}.svg", i));
            fs::write(&p, svg).map_err(|e| format!("ghi {} thất bại: {e}", p.display()))?;
            files.push(p);
        }
        if html {
            let p = dir.join("index.html");
            let names: Vec<String> = files
                .iter()
                .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
                .collect();
            fs::write(&p, index_html(&names, self.fps))
                .map_err(|e| format!("ghi {} thất bại: {e}", p.display()))?;
        }
        Ok(files)
    }
}

/// Định dạng số gọn (bỏ số 0 thừa) dùng chung cho SVG và DSL.
pub(crate) fn fmt_num(v: f64) -> String {
    if v.is_finite() && (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round())
    } else {
        let s = format!("{:.4}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn opacity_attr(op: f64) -> String {
    if op < 0.999 {
        format!(r#" opacity="{}""#, fmt_num(op.clamp(0.0, 1.0)))
    } else {
        String::new()
    }
}

fn star_polygon(cx: f64, cy: f64, outer: f64, inner_ratio: f64, points: u32, rot: f64) -> String {
    let n = points.max(2);
    let mut pts = Vec::with_capacity((n * 2) as usize);
    for i in 0..n {
        let a = rot + i as f64 * std::f64::consts::TAU / n as f64;
        pts.push((cx + outer * a.cos(), cy + outer * a.sin()));
        let b = a + std::f64::consts::TAU / (n as f64 * 2.0);
        pts.push((cx + outer * inner_ratio * b.cos(), cy + outer * inner_ratio * b.sin()));
    }
    pts.iter()
        .map(|(x, y)| format!("{},{}", fmt_num(*x), fmt_num(*y)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn render_layer(layer: &Layer, t: Time, w: u32, h: u32, svg: &mut SvgBuilder) {
    let op = layer.opacity_at(t);
    if op <= 0.0 {
        return;
    }
    let opa = opacity_attr(op);
    match layer {
        Layer::Gradient { name, from, to, angle, .. } => {
            let c1 = from.value_at(t);
            let c2 = to.value_at(t);
            svg.add_def(SvgBuilder::linear_gradient_def(
                &format!("g_{}", name),
                c1,
                c2,
                *angle,
            ));
            svg.push(format!(
                r#"<rect width="{}" height="{}" fill="url(#g_{})"{} />"#,
                w,
                h,
                name,
                opa
            ));
        }
        Layer::Circle { name, cx, cy, rx, ry, fill, .. } => {
            svg.push(format!(
                r#"<ellipse id="{}" cx="{}" cy="{}" rx="{}" ry="{}" fill="{}"{} />"#,
                name,
                fmt_num(cx.value_at(t)),
                fmt_num(cy.value_at(t)),
                fmt_num(rx.value_at(t)),
                fmt_num(ry.value_at(t)),
                fill.value_at(t).to_hex(),
                opa
            ));
        }
        Layer::Rect { name, x, y, w: wv, h: hv, rot, fill, .. } => {
            let (x, y) = (x.value_at(t), y.value_at(t));
            let (w, h) = (wv.value_at(t), hv.value_at(t));
            let r = rot.value_at(t);
            let transform = if r.abs() > 1e-9 {
                format!(
                    r#" transform="rotate({} {} {})""#,
                    fmt_num(r),
                    fmt_num(x + w / 2.0),
                    fmt_num(y + h / 2.0)
                )
            } else {
                String::new()
            };
            svg.push(format!(
                r#"<rect id="{}" x="{}" y="{}" width="{}" height="{}" fill="{}"{}{} />"#,
                name,
                fmt_num(x),
                fmt_num(y),
                fmt_num(w),
                fmt_num(h),
                fill.value_at(t).to_hex(),
                transform,
                opa
            ));
        }
        Layer::Star { name, cx, cy, outer, inner_ratio, points, rot, fill, .. } => {
            let pts = star_polygon(
                cx.value_at(t),
                cy.value_at(t),
                outer.value_at(t),
                *inner_ratio,
                *points,
                rot.value_at(t).to_radians(),
            );
            svg.push(format!(
                r#"<polygon id="{}" points="{}" fill="{}"{} />"#,
                name,
                pts,
                fill.value_at(t).to_hex(),
                opa
            ));
        }
        Layer::Polyline { name, points, stroke, width, fill, .. } => {
            let pts = points.value_at(t);
            if pts.is_empty() {
                return;
            }
            let pts_s = pts
                .iter()
                .map(|p| format!("{},{}", fmt_num(p.x), fmt_num(p.y)))
                .collect::<Vec<_>>()
                .join(" ");
            match fill {
                Some(f) => svg.push(format!(
                    r#"<polygon id="{}" points="{}" fill="{}"{} />"#,
                    name,
                    pts_s,
                    f.value_at(t).to_hex(),
                    opa
                )),
                None => svg.push(format!(
                    r#"<polyline id="{}" points="{}" fill="none" stroke="{}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"{} />"#,
                    name,
                    pts_s,
                    stroke.value_at(t).to_hex(),
                    fmt_num(width.value_at(t)),
                    opa
                )),
            }
        }
        Layer::Text { name, x, y, size, fill, content, .. } => {
            svg.push(format!(
                r#"<text id="{}" x="{}" y="{}" font-size="{}" fill="{}" font-family="Georgia, 'Times New Roman', serif" text-anchor="middle"{}>{}</text>"#,
                name,
                fmt_num(x.value_at(t)),
                fmt_num(y.value_at(t)),
                fmt_num(size.value_at(t)),
                fill.value_at(t).to_hex(),
                opa,
                SvgBuilder::esc(content)
            ));
        }
    }
}

/// Trang HTML xem nhanh chuỗi frame (chạy offline, không dependency).
fn index_html(names: &[String], fps: f64) -> String {
    let files_json = names
        .iter()
        .map(|n| format!("\"{}\"", n))
        .collect::<Vec<_>>()
        .join(",");
    let interval_ms = ((1000.0 / fps.max(1.0)).round() as u32).max(1);
    let mut out = String::new();
    let _ = writeln!(
        out,
        r#"<!DOCTYPE html>
<html lang="vi">
<head><meta charset="utf-8"><title>synfig-rs — render</title>
<style>
body{{margin:0;background:#0e1320;color:#cfd8ea;font-family:Georgia,serif;display:flex;flex-direction:column;align-items:center;min-height:100vh}}
h1{{font-size:16px;font-weight:normal;opacity:.7;margin:12px}}
img{{max-width:96vw;max-height:78vh;background:#fff;border-radius:4px}}
#bar{{margin:12px;display:flex;gap:8px;align-items:center;font-size:14px}}
button{{padding:6px 14px;cursor:pointer;background:#22304f;color:#dfe7f5;border:1px solid #3a4c74;border-radius:4px}}
button:hover{{background:#2d3f66}}
</style></head>
<body>
<h1>synfig-rs · {fps:.0} fps · {n} frame</h1>
<img id="frame" src="{first}" alt="frame">
<div id="bar">
<button id="play">▶ Play</button>
<button id="prev">◀ Prev</button>
<button id="next">Next ▶</button>
<span id="info"></span>
</div>
<script>
const files = [{files}];
let i = 0, timer = null;
function show() {{
  document.getElementById('frame').src = files[i];
  document.getElementById('info').textContent = (i + 1) + ' / ' + files.length;
}}
show();
document.getElementById('next').onclick = () => {{ i = (i + 1) % files.length; show(); }};
document.getElementById('prev').onclick = () => {{ i = (i - 1 + files.length) % files.length; show(); }};
document.getElementById('play').onclick = function () {{
  if (timer) {{ clearInterval(timer); timer = null; this.textContent = '▶ Play'; }}
  else {{ this.textContent = '⏸ Pause'; timer = setInterval(() => {{ i = (i + 1) % files.length; show(); }}, {ms}); }}
}};
</script>
</body></html>
"#,
        fps = fps,
        n = names.len(),
        first = names.first().map(|s| s.as_str()).unwrap_or("frame_0000.svg"),
        files = files_json,
        ms = interval_ms,
    );
    out
}

/// Điểm hỗ trợ: màu từ hex an toàn (dùng bởi CLI).
pub fn color_hex(hex: &str) -> Result<Color, String> {
    Color::parse(hex)
}

/// Điểm hỗ trợ: tạo polyline từ danh sách (x, y).
pub fn points_from_pairs(pairs: &[(f64, f64)]) -> Vec<Point> {
    pairs.iter().map(|(x, y)| Point::new(*x, *y)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_count_and_times() {
        let c = Canvas::new(100, 100, 10.0, 1.0);
        let times = c.frame_times();
        // 10 fps trong 1 giây = 10 frame: t = 0.0, 0.1, ..., 0.9
        assert_eq!(times.len(), 10);
        assert_eq!(times[0], 0.0);
        assert!((times[9] - 0.9).abs() < 1e-9);
    }

    #[test]
    fn svg_contains_layer() {
        let mut c = Canvas::new(320, 240, 30.0, 1.0);
        c.layers.push(Layer::circle("sun", 160.0, 120.0, 40.0, color_hex("#ffd75e").unwrap()));
        let svg = c.render_frame(0.0);
        assert!(svg.contains("<svg"));
        assert!(svg.contains(r#"id="sun""#));
        assert!(svg.contains("#ffd75e"));
    }
}
