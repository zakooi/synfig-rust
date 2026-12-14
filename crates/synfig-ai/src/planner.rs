//! Lập kế hoạch sinh cảnh: ưu tiên LLM (Ollama), fallback rule-based.

use crate::ollama::Ollama;
use crate::prompt::SYSTEM_PROMPT;
use crate::rules;
use synfig_core::scene::{parse as parse_scene, Scene};

#[derive(Debug, Clone)]
pub enum Backend {
    Ollama { model: String },
    Rules,
}

#[derive(Debug)]
pub struct AiResult {
    pub scene: Scene,
    pub backend: Backend,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub allow_llm: bool,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub duration: f64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            allow_llm: true,
            width: 1280,
            height: 720,
            fps: 30.0,
            duration: 5.0,
        }
    }
}

fn ollama_instance() -> Option<Ollama> {
    if let Ok(url) = std::env::var("SYNFI_LLM_URL") {
        if !url.trim().is_empty() {
            let model = std::env::var("SYNFI_LLM_MODEL").unwrap_or_else(|_| "llama3.2".into());
            return Some(Ollama {
                url,
                model,
                timeout: std::time::Duration::from_secs(240),
            });
        }
    }
    if Ollama::probe_local() {
        Some(Ollama::local("llama3.2"))
    } else {
        None
    }
}

/// Lấy khối DSL từ phản hồi của LLM (ưu tiên nội dung trong ``` ... ```).
fn extract_dsl(reply: &str) -> String {
    let blocks: Vec<&str> = reply.split("```").collect();
    if blocks.len() >= 3 {
        let mut b = blocks[1].trim().to_string();
        if let Some(nl) = b.find('\n') {
            let first = b[..nl].trim();
            if !first.is_empty() && first.len() <= 20 && first.chars().all(|c| c.is_ascii_alphanumeric()) {
                b = b[nl + 1..].to_string();
            }
        }
        if !b.trim().is_empty() {
            return b;
        }
    }
    reply.trim().to_string()
}

/// Sinh cảnh từ mô tả ngôn ngữ tự nhiên.
pub fn generate(prompt: &str, opts: &Options) -> AiResult {
    if opts.allow_llm {
        if let Some(ollama) = ollama_instance() {
            let full = format!("{}\n\nMô tả của người dùng: {}", SYSTEM_PROMPT, prompt);
            let attempt = |extra: &str| -> Result<Scene, String> {
                let p = if extra.is_empty() {
                    full.clone()
                } else {
                    format!("{}\n{}", full, extra)
                };
                let reply = ollama.generate(&p)?;
                let dsl = extract_dsl(&reply);
                match parse_scene(&dsl) {
                    Ok(s) => Ok(s),
                    Err(e) => Err(format!("{e}\n--- phản hồi LLM ---\n{reply}")),
                }
            };
            match attempt("") {
                Ok(scene) => {
                    return AiResult {
                        scene,
                        backend: Backend::Ollama { model: ollama.model.clone() },
                        notes: vec!["cảnh được sinh bởi LLM (Ollama)".into()],
                    };
                }
                Err(e1) => {
                    let retry = format!(
                        "DSL của bạn bị lỗi: {}\nHãy sửa lỗi và chỉ trả lại khối DSL hợp lệ, không thêm gì khác.",
                        e1
                    );
                    if let Ok(scene) = attempt(&retry) {
                        return AiResult {
                            scene,
                            backend: Backend::Ollama { model: ollama.model.clone() },
                            notes: vec!["LLM đã tự sửa DSL sau lần thử lại".into()],
                        };
                    }
                    // rơi xuống backend rule-based
                }
            }
        }
    }
    let spec = rules::Spec {
        width: opts.width,
        height: opts.height,
        fps: opts.fps,
        duration: opts.duration,
    };
    let (dsl, mut notes) = rules::generate(prompt, &spec);
    let scene = parse_scene(&dsl)
        .unwrap_or_else(|e| panic!("bug trong rules::generate: {e}\n{dsl}"));
    notes.push("backend rule-based (offline) — cài Ollama và để mặc định để dùng LLM thật".into());
    AiResult {
        scene,
        backend: Backend::Rules,
        notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_backend_works_offline() {
        let r = generate("đêm đầy sao với trăng và 5 ngôi sao", &Options { allow_llm: false, ..Default::default() });
        assert!(matches!(r.backend, Backend::Rules));
        assert!(!r.scene.canvas.layers.is_empty());
    }

    #[test]
    fn extract_dsl_from_code_block() {
        let reply = "Đây là cảnh:\n```\ncanvas 100 100\nbg gradient #000 #fff\n```\nHy vọng hợp lệ.";
        let dsl = extract_dsl(reply);
        assert!(dsl.contains("canvas 100 100"));
        assert!(!dsl.contains("```"));
    }
}
