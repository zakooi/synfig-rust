//! Bộ sinh cảnh dựa trên luật — backend offline khi không có LLM.
//! Phân tích từ khóa tiếng Việt / tiếng Anh: chủ đề, màu sắc, vật thể,
//! số lượng, chuyển động. Kết quả tất định theo nội dung mô tả (hash).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub struct Spec {
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration: f64,
}

fn f(v: f64) -> String {
    if (v - v.round()).abs() < 0.5 {
        format!("{}", v.round())
    } else {
        format!("{:.1}", v)
    }
}

fn first_number(s: &str) -> Option<u32> {
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            cur.push(c);
        } else if !cur.is_empty() {
            break;
        }
    }
    cur.parse().ok()
}

fn named_color(low: &str) -> Option<&'static str> {
    const TABLE: &[(&str, &str)] = &[
        ("đỏ", "#e74c3c"), ("red", "#e74c3c"),
        ("cam", "#f39c12"), ("orange", "#f39c12"),
        ("vàng", "#ffd75e"), ("gold", "#ffd75e"), ("yellow", "#ffd75e"),
        ("xanh lá", "#2ecc71"), ("green", "#2ecc71"),
        ("xanh dương", "#2c6fb0"), ("blue", "#2c6fb0"), ("xanh", "#2c6fb0"),
        ("tím", "#8e6fc0"), ("purple", "#8e6fc0"), ("violet", "#8e6fc0"),
        ("hồng", "#ff9ecb"), ("pink", "#ff9ecb"),
        ("trắng", "#ffffff"), ("white", "#ffffff"),
        ("đen", "#151515"), ("black", "#151515"),
        ("nâu", "#8b5a2b"), ("brown", "#8b5a2b"),
        ("xám", "#9aa5b1"), ("gray", "#9aa5b1"), ("grey", "#9aa5b1"),
        ("ngọc", "#4aa3b0"), ("teal", "#4aa3b0"),
    ];
    TABLE.iter().find(|(k, _)| low.contains(k)).map(|(_, v)| *v)
}

fn quoted_text(prompt: &str) -> Option<&str> {
    let start = prompt.find('"')?;
    let end = prompt[start + 1..].find('"')?;
    Some(&prompt[start + 1..start + 1 + end])
}

/// Sinh DSL `.synfi` + ghi chú những gì đã "hiểu".
pub fn generate(prompt: &str, spec: &Spec) -> (String, Vec<String>) {
    let low = prompt.to_lowercase();
    let mut notes: Vec<String> = Vec::new();
    let mut dsl = String::new();
    let (w, h) = (spec.width as f64, spec.height as f64);
    let d = spec.duration.max(0.5);

    let mut seed = {
        let mut hasher = DefaultHasher::new();
        low.hash(&mut hasher);
        hasher.finish()
    };
    let mut rng = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as f64 / (1u64 << 31) as f64
    };

    let night = low.contains("đêm") || low.contains("night") || low.contains("sao") || low.contains("star")
        || low.contains("trăng") || low.contains("moon");
    let sunset = low.contains("hoàng hôn") || low.contains("sunset") || low.contains("bình minh")
        || low.contains("sunrise");
    let sea = low.contains("biển") || low.contains("sea") || low.contains("ocean")
        || low.contains("sóng") || low.contains("wave");
    let hills = low.contains("đồi") || low.contains("hill") || low.contains("núi")
        || low.contains("mountain");
    let has_snow = low.contains("tuyết") || low.contains("snow");
    let has_sun = low.contains("mặt trời") || low.contains("sun");
    let has_moon = low.contains("trăng") || low.contains("moon");
    let has_stars = low.contains("sao") || low.contains("star");
    let rotates = low.contains("xoay") || low.contains("quay") || low.contains("rotate")
        || low.contains("spin");
    let pulses = low.contains("lấp lánh") || low.contains("nhấp nháy") || low.contains("twinkle")
        || low.contains("pulse") || low.contains("lung linh");
    let bounces = low.contains("nảy") || low.contains("bounce");
    let falls = low.contains("rơi") || low.contains("fall") || low.contains("mưa") || low.contains("rain");
    let wants_text = low.contains("chữ") || low.contains("text") || low.contains("title")
        || low.contains("tiêu đề");

    // ---- nền theo chủ đề ----
    let (c1, c2) = if night {
        notes.push("chủ đề: đêm".into());
        ("#0a1130", "#2c5587")
    } else if sunset {
        notes.push("chủ đề: hoàng hôn / bình minh".into());
        ("#2b1055", "#ff7e5f")
    } else {
        notes.push("chủ đề: ban ngày".into());
        ("#87b5e0", "#dff1ff")
    };
    dsl.push_str(&format!("canvas {} {}\n", spec.width, spec.height));
    dsl.push_str(&format!("fps {}\n", f(spec.fps)));
    dsl.push_str(&format!("duration {}\n", f(d)));
    dsl.push_str(&format!("bg gradient {} {} 0\n", c1, c2));

    let mut object_count = 0usize;

    // ---- đồi núi / mặt đất ----
    if hills || night {
        notes.push("thêm đồi núi".into());
        let ridge = |y0: f64, amp: f64, color: &str, pts: usize| -> String {
            let mut s = format!("0,{}", f(y0 + amp));
            let step = w / pts as f64;
            for i in 1..=pts {
                let x = step * i as f64;
                let y = y0 + (x * 0.012).sin() * amp + (x * 0.031 + 2.0).sin() * amp * 0.4;
                s.push_str(&format!(" {},{}", f(x), f(y)));
            }
            let _ = color;
            s
        };
        let far = ridge(h * 0.78, h * 0.05, "#223c66", 10);
        let near = ridge(h * 0.84, h * 0.06, "#16294d", 10);
        dsl.push_str(&format!("layer poly hills_far points=\"{}\" stroke=#223c66 width=6 fill=#223c66\n", far));
        dsl.push_str(&format!("layer poly hills_near points=\"{}\" stroke=#16294d width=8 fill=#16294d\n", near));
        object_count += 2;
    }
    if sea {
        notes.push("thêm sóng biển (animate points)".into());
        let waves = |y0: f64, color: &str| -> String {
            let mut s = String::new();
            for i in 0..=16 {
                let x = w * i as f64 / 16.0;
                let y = y0 + (x * 0.02).sin() * 6.0;
                if i > 0 {
                    s.push(' ');
                }
                s.push_str(&format!("{},{}", f(x), f(y)));
            }
            let _ = color;
            s
        };
        for (i, y0) in [(0.72, h * 0.62), (1.0, h * 0.68), (2.0, h * 0.74)].iter().enumerate() {
            let name = format!("wave{}", i + 1);
            dsl.push_str(&format!(
                "layer poly {} points=\"{}\" stroke=#4aa3b0 width=3\n",
                name,
                waves(*y0, "#4aa3b0")
            ));
            // gợn sóng: đổi pha theo thời gian
            for (t, phase) in [(d / 2.0, 1.5), (d, 3.0)] {
                let mut s = String::new();
                for k in 0..=16 {
                    let x = w * k as f64 / 16.0;
                    let y = y0 + ((x * 0.02) + phase).sin() * 6.0;
                    if k > 0 {
                        s.push(' ');
                    }
                    s.push_str(&format!("{},{}", f(x), f(y)));
                }
                dsl.push_str(&format!("wp {}.points {} \"{}\" linear\n", name, f(t), s));
            }
            object_count += 1;
        }
    }

    // ---- mặt trăng / mặt trời ----
    if has_moon {
        notes.push("thêm mặt trăng".into());
        let mx = w * 0.82;
        let my = h * 0.18;
        let mr = h * 0.07;
        dsl.push_str(&format!(
            "layer circle moon_halo cx={} cy={} r={} fill=#ffd75e opacity=0.15\n",
            f(mx), f(my), f(mr * 1.8)
        ));
        dsl.push_str(&format!(
            "layer circle moon cx={} cy={} r={} fill=#ffd75e\n",
            f(mx), f(my), f(mr)
        ));
        dsl.push_str(&format!("wp moon.cy 0 {} ease 2 2\n", f(my)));
        dsl.push_str(&format!("wp moon.cy {} {} ease 2 2\n", f(d / 2.0), f(my - mr * 0.15)));
        dsl.push_str(&format!("wp moon.cy {} {} ease 2 2\n", f(d), f(my)));
        object_count += 2;
    }
    if has_sun {
        notes.push("thêm mặt trời".into());
        let sx = w * 0.18;
        let sy = h * 0.22;
        let sr = h * 0.09;
        dsl.push_str(&format!(
            "layer circle sun cx={} cy={} r={} fill=#f7a81b\n",
            f(sx), f(sy), f(sr)
        ));
        object_count += 1;
    }

    // ---- các vì sao ----
    if has_stars || night {
        let n = first_number(&low).unwrap_or(6).clamp(1, 40) as usize;
        notes.push(format!("thêm {n} ngôi sao"));
        const GOLDS: &[&str] = &["#ffe9a0", "#fff6d5", "#f9d76e", "#ffd166"];
        for i in 0..n {
            let name = format!("s{}", i + 1);
            let cx = w * (0.08 + rng() * 0.84);
            let cy = h * (0.06 + rng() * 0.42);
            let outer = h * (0.012 + rng() * 0.022);
            let points = 4 + (rng() * 3.0) as u32;
            let fill = GOLDS[(rng() * GOLDS.len() as f64) as usize % GOLDS.len()];
            dsl.push_str(&format!(
                "layer star {} cx={} cy={} outer={} inner=0.5 points={} fill={}\n",
                name, f(cx), f(cy), f(outer), points, fill
            ));
            if rotates && i % 2 == 0 {
                dsl.push_str(&format!("wp {}.rot 0 0 linear\n", name));
                dsl.push_str(&format!("wp {}.rot {} {} linear\n", name, f(d), if i % 4 == 0 { "360" } else { "-360" }));
            }
            if pulses || (has_stars && n <= 8) {
                dsl.push_str(&format!("wp {}.outer 0 {} ease 2 2\n", name, f(outer)));
                dsl.push_str(&format!("wp {}.outer {} {} ease 2 2\n", name, f(d / 2.0), f(outer * 1.6)));
                dsl.push_str(&format!("wp {}.outer {} {} ease 2 2\n", name, f(d), f(outer)));
            }
            object_count += 1;
        }
    }

    // ---- tuyết / mưa ----
    if has_snow {
        let n = 36;
        notes.push(format!("thêm {n} bông tuyết rơi"));
        for i in 0..n {
            let name = format!("snow{}", i + 1);
            let x = rng() * w;
            let r = 2.0 + rng() * 4.0;
            let start = -(rng() * d);
            let end_t = start + d * (0.8 + rng() * 0.4);
            dsl.push_str(&format!(
                "layer circle {} cx={} cy=-20 r={} fill=#ffffff opacity=0.9\n",
                name, f(x), f(r)
            ));
            dsl.push_str(&format!("wp {}.cy {} -20 linear\n", name, f(start.max(0.0))));
            dsl.push_str(&format!("wp {}.cy {} {} linear\n", name, f(end_t), f(h + 40.0)));
            object_count += 1;
        }
    }

    // ---- hình khối tự do (vuông/tròn) ----
    let wants_shapes = low.contains("vuông") || low.contains("square") || low.contains("box")
        || low.contains("tròn") || low.contains("circle");
    if wants_shapes && !has_sun && !has_moon {
        let n = first_number(&low).unwrap_or(3).clamp(1, 12) as usize;
        notes.push(format!("thêm {n} hình khối"));
        let color = named_color(&low).unwrap_or("#e74c3c");
        for i in 0..n {
            let name = format!("shape{}", i + 1);
            let x = w * (0.1 + rng() * 0.8);
            let y = h * (0.15 + rng() * 0.4);
            let size = h * (0.03 + rng() * 0.06);
            let is_circle = rng() < 0.5;
            if is_circle {
                dsl.push_str(&format!(
                    "layer circle {} cx={} cy={} r={} fill={}\n",
                    name, f(x), f(y), f(size), color
                ));
            } else {
                dsl.push_str(&format!(
                    "layer rect {} x={} y={} w={} h={} rot={} fill={}\n",
                    name, f(x), f(y), f(size), f(size), f(rng() * 45.0), color
                ));
            }
            let y_param = if is_circle { "cy" } else { "y" };
            if falls {
                dsl.push_str(&format!("wp {}.{} 0 {} linear\n", name, y_param, f(y)));
                dsl.push_str(&format!("wp {}.{} {} {} linear\n", name, y_param, f(d), f(h + size)));
            } else if bounces {
                for (k, t) in [(0.0, 0.0), (d / 3.0, 1.0), (2.0 * d / 3.0, 2.0), (d, 3.0)] {
                    let bounce_y = y - (h * 0.3) * (k * std::f64::consts::FRAC_PI_2).sin().abs();
                    dsl.push_str(&format!(
                        "wp {}.{} {} {} {}\n",
                        name,
                        y_param,
                        f(t),
                        f(bounce_y),
                        if k == 0.0 { "linear" } else { "ease 1 2" }
                    ));
                }
            }
            object_count += 1;
        }
    }

    // ---- chữ ----
    if wants_text {
        if let Some(txt) = quoted_text(prompt) {
            if !txt.is_empty() {
                notes.push(format!("thêm dòng chữ: \"{txt}\""));
                dsl.push_str(&format!(
                    "layer text title x={} y={} size={} fill=#ffffff \"{}\"\n",
                    f(w / 2.0),
                    f(h * 0.08),
                    f(h * 0.05),
                    txt
                ));
                object_count += 1;
            }
        }
    }

    // luôn có gì đó để xem
    if object_count == 0 {
        notes.push("không nhận diện được vật thể — thêm 3 ngôi sao mặc định".into());
        for i in 0..3 {
            dsl.push_str(&format!(
                "layer star s{} cx={} cy={} outer={} inner=0.5 points=5 fill=#ffe9a0\n",
                i + 1,
                f(w * (0.3 + 0.2 * i as f64)),
                f(h * (0.2 + 0.15 * (i % 2) as f64)),
                f(h * 0.02)
            ));
            dsl.push_str(&format!("wp s{}.outer 0 {} ease 2 2\n", i + 1, f(h * 0.02)));
            dsl.push_str(&format!("wp s{}.outer {} {} ease 2 2\n", i + 1, f(d / 2.0), f(h * 0.034)));
            dsl.push_str(&format!("wp s{}.outer {} {} ease 2 2\n", i + 1, f(d), f(h * 0.02)));
        }
    }

    (dsl, notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use synfig_core::scene;

    fn spec() -> Spec {
        Spec { width: 1280, height: 720, fps: 30.0, duration: 5.0 }
    }

    #[test]
    fn dsl_always_parses() {
        for prompt in [
            "đêm đầy sao với 7 ngôi sao lấp lánh và mặt trăng",
            "sunset over the sea with waves",
            "vuông đỏ nảy lên nảy xuống",
            "một thứ gì đó hoàn toàn lạ",
            "tuyết rơi trong đêm",
        ] {
            let (dsl, _notes) = generate(prompt, &spec());
            let scene = scene::parse(&dsl).unwrap_or_else(|e| panic!("prompt '{prompt}' sinh DSL lỗi: {e}\n{dsl}"));
            assert!(!scene.canvas.layers.is_empty());
        }
    }

    #[test]
    fn deterministic() {
        let (a, _) = generate("đêm với sao", &spec());
        let (b, _) = generate("đêm với sao", &spec());
        assert_eq!(a, b);
    }

    #[test]
    fn color_and_number_detection() {
        assert_eq!(named_color("bầu trời xanh dương"), Some("#2c6fb0"));
        assert_eq!(first_number("7 ngôi sao"), Some(7));
        assert_eq!(first_number("không có số"), None);
    }
}
