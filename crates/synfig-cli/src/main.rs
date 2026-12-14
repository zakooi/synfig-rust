//! synfig-cli — công cụ dòng lệnh của synfig-rs.
//!
//! Các lệnh: new / list / render / ai / version.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

use synfig_ai::{generate as ai_generate, Backend, Options};
use synfig_core::layer::Layer;
use synfig_core::scene;
use synfig_core::value::{Animated, Color};

const TEMPLATE: &str = r#"# Cảnh mẫu synfig-rs — mặt trời trôi ngang bầu trời đêm
canvas 1280 720
fps 30
duration 4
bg gradient #0a1130 #2c5587 0
layer circle sun cx=640 cy=200 r=60 fill=#ffd75e
wp sun.cx 0 640 linear
wp sun.cx 2 900 ease 2 2
wp sun.cx 4 640 ease 2 2
layer star s1 cx=400 cy=300 outer=16 inner=0.5 points=5 fill=#ffe9a0
wp s1.outer 0 16 ease 2 2
wp s1.outer 2 24 ease 2 2
wp s1.outer 4 16 ease 2 2
layer text title x=640 y=620 size=28 fill=#ffffff "Xin chào synfig-rs"
"#;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return;
    }
    let result = match args[0].as_str() {
        "new" => cmd_new(&args[1..]),
        "list" => cmd_list(&args[1..]),
        "render" => cmd_render(&args[1..]),
        "ai" => cmd_ai(&args[1..]),
        "version" | "--version" | "-V" => {
            println!("synfig-cli {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        other => {
            eprintln!("lệnh không rõ: {other}\n");
            print_help();
            exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("lỗi: {e}");
        exit(1);
    }
}

fn cmd_new(args: &[String]) -> Result<(), String> {
    let path = args
        .first()
        .ok_or_else(|| "cách dùng: synfig-cli new <file.synfi>".to_string())?;
    if path == "-" {
        println!("{}", TEMPLATE);
    } else {
        fs::write(path, TEMPLATE).map_err(|e| format!("ghi {path} thất bại: {e}"))?;
        println!("đã tạo {path}");
    }
    Ok(())
}

fn cmd_list(args: &[String]) -> Result<(), String> {
    let file = args
        .first()
        .ok_or_else(|| "cách dùng: synfig-cli list <file.synfi>".to_string())?;
    let src = fs::read_to_string(file).map_err(|e| format!("đọc {file} thất bại: {e}"))?;
    let sc = scene::parse(&src)?;
    let c = &sc.canvas;
    println!(
        "canvas {}x{} @ {:.0} fps · {:.2}s · {} layer",
        c.width,
        c.height,
        c.fps,
        c.end - c.begin,
        c.layers.len()
    );
    for (i, l) in c.layers.iter().enumerate() {
        println!("  {:>2}. {:<9} {:<16} {} waypoint", i + 1, kind_name(l), l.name(), wp_count(l));
    }
    Ok(())
}

fn cmd_render(args: &[String]) -> Result<(), String> {
    let mut file: Option<String> = None;
    let mut out = PathBuf::from("out");
    let mut html = false;
    let mut fps: Option<f64> = None;
    let mut frames: Option<u32> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" | "-o" => {
                i += 1;
                out = PathBuf::from(args.get(i).ok_or_else(|| "thiếu giá trị --out".to_string())?);
            }
            "--html" => html = true,
            "--fps" => {
                i += 1;
                fps = Some(
                    args.get(i)
                        .ok_or_else(|| "thiếu giá trị --fps".to_string())?
                        .parse()
                        .map_err(|_| "--fps không hợp lệ".to_string())?,
                );
            }
            "--frames" => {
                i += 1;
                frames = Some(
                    args.get(i)
                        .ok_or_else(|| "thiếu giá trị --frames".to_string())?
                        .parse()
                        .map_err(|_| "--frames không hợp lệ".to_string())?,
                );
            }
            _ => file = Some(args[i].clone()),
        }
        i += 1;
    }
    let file = file.ok_or_else(|| {
        "thiếu file cảnh: synfig-cli render <file.synfi> [--out DIR] [--html] [--fps N] [--frames N]".to_string()
    })?;
    let src = fs::read_to_string(&file).map_err(|e| format!("đọc {file} thất bại: {e}"))?;
    let mut sc = scene::parse(&src)?;
    if let Some(f) = fps {
        sc.canvas.fps = f;
    }
    if let Some(n) = frames {
        sc.canvas.end = n as f64 / sc.canvas.fps;
    }
    let files = sc.canvas.render_dir(&out, html)?;
    println!(
        "đã render {} frame ({} giây) vào {}",
        files.len(),
        files.len() as f64 / sc.canvas.fps,
        out.display()
    );
    Ok(())
}

fn cmd_ai(args: &[String]) -> Result<(), String> {
    let mut prompt_parts: Vec<String> = Vec::new();
    let mut out = PathBuf::from("out_ai");
    let mut save: Option<String> = None;
    let mut opts = Options::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" | "-o" => {
                i += 1;
                out = PathBuf::from(args.get(i).ok_or_else(|| "thiếu giá trị --out".to_string())?);
            }
            "--save" => {
                i += 1;
                save = Some(args.get(i).ok_or_else(|| "thiếu giá trị --save".to_string())?.clone());
            }
            "--no-llm" => opts.allow_llm = false,
            "--width" => {
                i += 1;
                opts.width = args
                    .get(i)
                    .ok_or_else(|| "thiếu giá trị --width".to_string())?
                    .parse()
                    .map_err(|_| "--width không hợp lệ".to_string())?;
            }
            "--height" => {
                i += 1;
                opts.height = args
                    .get(i)
                    .ok_or_else(|| "thiếu giá trị --height".to_string())?
                    .parse()
                    .map_err(|_| "--height không hợp lệ".to_string())?;
            }
            "--fps" => {
                i += 1;
                opts.fps = args
                    .get(i)
                    .ok_or_else(|| "thiếu giá trị --fps".to_string())?
                    .parse()
                    .map_err(|_| "--fps không hợp lệ".to_string())?;
            }
            "--duration" => {
                i += 1;
                opts.duration = args
                    .get(i)
                    .ok_or_else(|| "thiếu giá trị --duration".to_string())?
                    .parse()
                    .map_err(|_| "--duration không hợp lệ".to_string())?;
            }
            other => prompt_parts.push(other.to_string()),
        }
        i += 1;
    }
    let prompt = prompt_parts.join(" ");
    if prompt.trim().is_empty() {
        return Err(
            "cần mô tả cảnh: synfig-cli ai \"đêm đầy sao với trăng và 7 ngôi sao lấp lánh\"".to_string(),
        );
    }
    let res = ai_generate(&prompt, &opts);
    match &res.backend {
        Backend::Ollama { model } => println!("backend: Ollama ({model})"),
        Backend::Rules => println!("backend: rule-based (offline)"),
    }
    for n in &res.notes {
        println!("  · {n}");
    }
    if let Some(path) = &save {
        fs::write(path, scene::emit(&res.scene)).map_err(|e| format!("ghi {path} thất bại: {e}"))?;
        println!("đã lưu cảnh: {path}");
    }
    let files = res.scene.canvas.render_dir(&out, true)?;
    println!(
        "đã render {} frame vào {} (mở index.html để xem)",
        files.len(),
        out.display()
    );
    Ok(())
}

fn kind_name(l: &Layer) -> &'static str {
    match l {
        Layer::Gradient { .. } => "gradient",
        Layer::Circle { .. } => "circle",
        Layer::Rect { .. } => "rect",
        Layer::Star { .. } => "star",
        Layer::Polyline { .. } => "polyline",
        Layer::Text { .. } => "text",
    }
}

fn wp_count(l: &Layer) -> usize {
    let sum = |a: &Animated<f64>| a.len();
    let sumc = |a: &Animated<Color>| a.len();
    match l {
        Layer::Gradient { from, to, opacity, .. } => from.len() + to.len() + sum(opacity),
        Layer::Circle { cx, cy, rx, ry, fill, opacity, .. } => {
            sum(cx) + sum(cy) + sum(rx) + sum(ry) + sumc(fill) + sum(opacity)
        }
        Layer::Rect { x, y, w, h, rot, fill, opacity, .. } => {
            sum(x) + sum(y) + sum(w) + sum(h) + sum(rot) + sumc(fill) + sum(opacity)
        }
        Layer::Star { cx, cy, outer, rot, fill, opacity, .. } => {
            sum(cx) + sum(cy) + sum(outer) + sum(rot) + sumc(fill) + sum(opacity)
        }
        Layer::Polyline { points, stroke, width, fill, opacity, .. } => {
            points.len()
                + sumc(stroke)
                + sum(width)
                + fill.as_ref().map(|f| f.len()).unwrap_or(0)
                + sum(opacity)
        }
        Layer::Text { x, y, size, fill, opacity, .. } => {
            sum(x) + sum(y) + sum(size) + sumc(fill) + sum(opacity)
        }
    }
}

fn print_help() {
    println!(
        r#"synfig-cli — công cụ hoạt hình 2D Rust lấy cảm hứng từ Synfig Studio, tích hợp AI

Cách dùng:
  synfig-cli new <file.synfi>                  tạo cảnh mẫu
  synfig-cli list <file.synfi>                 liệt kê canvas + layer + waypoint
  synfig-cli render <file.synfi> [--out DIR]   render SVG từng frame
                  [--html] [--fps N] [--frames N]
  synfig-cli ai "<mô tả cảnh>" [--out DIR]     sinh cảnh bằng AI rồi render
                  [--save file.synfi] [--no-llm]
                  [--width W] [--height H] [--fps N] [--duration S]
  synfig-cli version                           in phiên bản

Biến môi trường cho LLM:
  SYNFI_LLM_URL    ví dụ http://127.0.0.1:11434/api/generate
                   (mặc định: tự dò Ollama ở localhost:11434)
  SYNFI_LLM_MODEL  ví dụ llama3.2 (mặc định)
Không có LLM thì dùng backend rule-based offline (luôn hoạt động).
"#
    );
}
