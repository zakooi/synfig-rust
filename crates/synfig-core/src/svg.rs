//! Bộ dựng tài liệu SVG tối giản (không dependency).

use crate::value::Color;
use std::fmt::Write as _;

pub struct SvgBuilder {
    pub w: u32,
    pub h: u32,
    defs: Vec<String>,
    body: Vec<String>,
}

impl SvgBuilder {
    pub fn new(w: u32, h: u32) -> Self {
        SvgBuilder {
            w,
            h,
            defs: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn add_def(&mut self, d: String) {
        self.defs.push(d);
    }

    pub fn push(&mut self, s: String) {
        self.body.push(s);
    }

    /// Định nghĩa linear gradient theo góc (độ, 0 = từ trên xuống dưới).
    pub fn linear_gradient_def(id: &str, c1: Color, c2: Color, angle_deg: f64) -> String {
        let a = angle_deg.to_radians();
        let dx = a.sin();
        let dy = -a.cos();
        let x1 = 50.0 - dx * 50.0;
        let y1 = 50.0 - dy * 50.0;
        let x2 = 50.0 + dx * 50.0;
        let y2 = 50.0 + dy * 50.0;
        format!(
            r#"<linearGradient id="{}" x1="{:.2}%" y1="{:.2}%" x2="{:.2}%" y2="{:.2}%"><stop offset="0%" stop-color="{}"/><stop offset="100%" stop-color="{}"/></linearGradient>"#,
            Self::esc(id),
            x1,
            y1,
            x2,
            y2,
            c1.to_hex(),
            c2.to_hex()
        )
    }

    /// Escape ký tự XML trong nội dung văn bản / thuộc tính.
    pub fn esc(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    pub fn attr(name: &str, value: &str) -> String {
        format!(r#" {}="{}""#, name, Self::esc(value))
    }

    pub fn build(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}">"#,
            self.w, self.h, self.w, self.h
        );
        if !self.defs.is_empty() {
            out.push_str("<defs>");
            for d in &self.defs {
                out.push_str(d);
            }
            out.push_str("</defs>");
        }
        for b in &self.body {
            out.push_str(b);
        }
        out.push_str("</svg>\n");
        out
    }
}
