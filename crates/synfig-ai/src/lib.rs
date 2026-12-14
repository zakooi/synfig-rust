//! synfig-ai — lớp AI của synfig-rs.
//!
//! Biến mô tả ngôn ngữ tự nhiên ("đêm đầy sao với 7 ngôi sao lấp lánh và
//! mặt trăng") thành cảnh hoạt hình `.synfi` rồi render SVG.
//!
//! Hai backend:
//! * **Ollama** — LLM chạy local (HTTP thuần std, không dependency), sinh DSL
//!   tự do theo ngữ nghĩa mô tả. Bật qua `SYNFI_LLM_URL` hoặc tự dò
//!   `127.0.0.1:11434`.
//! * **Rule-based** — phân tích từ khóa offline (chủ đề, màu, vật thể, số
//!   lượng, chuyển động), luôn hoạt động kể cả khi không có LLM.

pub mod ollama;
pub mod planner;
pub mod prompt;
pub mod rules;

pub use planner::{generate, AiResult, Backend, Options};
