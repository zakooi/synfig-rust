# synfig-rs

**Bản Rust lấy cảm hứng từ [Synfig Studio](https://github.com/synfig/synfig), tích hợp AI.**
Mã nguồn mở, GPL-3.0, **0 dependency** — chỉ dùng thư viện chuẩn của Rust.

[![CI](https://github.com/OWNER/synfig-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/OWNER/synfig-rs/actions/workflows/ci.yml)
*(sau khi push, thay `OWNER` bằng tên tài khoản GitHub của bạn)*

## Tại sao dự án này?

Synfig Studio là phần mềm hoạt hình 2D mã nguồn mở (GPL-3.0) với hệ thống
**Valuenode + Waypoint** cực mạnh: mọi tham số đều có thể gắn keyframe với các
kiểu nội suy Clamped / Constant / Linear / Ease / TCB. Tuy nhiên lõi của nó
viết bằng C++ (`synfig-core` + `synfig-studio` + ETL), chưa có bản port Rust
nào trên GitHub.

`synfig-rs` tái hiện các khái niệm cốt lõi đó bằng Rust an toàn, kèm lớp AI:
mô tả cảnh bằng ngôn ngữ tự nhiên → sinh hoạt hình tự động.

## Tính năng

- **Core** (`synfig-core`): Canvas, Layer (gradient/circle/rect/star/polyline/text),
  `Animated<T>` (Valuenode) với waypoint và nội suy `clamped | constant | linear | ease p q`,
  renderer SVG tất định từng frame, xuất kèm `index.html` xem offline.
- **AI** (`synfig-ai`): sinh cảnh từ mô tả tự nhiên bằng 2 backend:
  - **Ollama** (LLM local, HTTP thuần std — không dependency, không cần API key);
  - **Rule-based** offline: hiểu từ khóa tiếng Việt/Anh (đêm, hoàng hôn, biển,
    đồi, sao, trăng, tuyết, nảy, rơi, xoay, lấp lánh, màu sắc, số lượng…).
- **CLI** (`synfig-cli`): `new`, `list`, `render`, `ai`, `version`.
- **CI trên GitHub** (giảm tải cho máy): GitHub Actions tự build, test và render
  demo trên cloud; khung hình SVG tải về qua tab *Actions → Artifacts*.

## Cấu trúc

```
synfig-rs/
├── crates/
│   ├── synfig-core/   # mô hình cảnh + waypoint + renderer SVG
│   ├── synfig-ai/     # Ollama client + rule-based generator + planner
│   └── synfig-cli/    # công cụ dòng lệnh
├── examples/          # starry-night.synfi, bouncing.synfi
└── .github/workflows/ # CI build/test/render trên cloud
```

## Chạy nhanh (nếu muốn build ở máy)

```bash
# cần Rust: winget install Rustlang.Rustup  (hoặc https://rustup.rs)
cargo build --release --workspace
./target/release/synfig-cli render examples/starry-night.synfi --out demo --html
./target/release/synfig-cli ai "đêm đầy sao với 7 ngôi sao lấp lánh và mặt trăng" --out out_ai
```

## DSL `.synfi`

```text
canvas 1280 720          # kích thước
fps 30                   # khung hình/giây
duration 5               # giây
bg gradient #0a1130 #2c5587 0        # nền (góc: 0 = trên→dưới)
layer circle sun cx=640 cy=200 r=60 fill=#ffd75e
layer star s1 cx=400 cy=300 outer=16 inner=0.5 points=5 fill=#ffe9a0
layer poly hills points="0,600 400,500 800,580 1280,520" stroke=#16294d width=4 fill=#16294d
layer text title x=640 y=80 size=34 fill=#fff "Xin chào"
wp sun.cx 0 640 linear          # wp <layer>.<tham số> <t> <giá trị> [kiểu nội suy]
wp sun.cx 2.5 900 ease 2 2
```

Tham số animatable: `cx cy rx ry x y w h rot outer size width opacity fill
stroke points from to`. Kiểu nội suy: `clamped | constant | linear | ease p q`.

## Tích hợp AI

Cài [Ollama](https://ollama.com), kéo một model rồi chạy lệnh:

```bash
ollama pull llama3.2          # hoặc qwen2.5:7b, llama3.1:8b ...
synfig-cli ai "hoàng hôn trên biển với sóng gợn và 5 ngôi sao lấp lánh" --save scene.synfi
```

Biến môi trường (tùy chọn):

| Biến | Ý nghĩa |
|---|---|
| `SYNFI_LLM_URL` | Endpoint `/api/generate` (mặc định tự dò `http://127.0.0.1:11434`) |
| `SYNFI_LLM_MODEL` | Tên model (mặc định `llama3.2`) |

Không có LLM → tự chuyển sang backend rule-based (luôn hoạt động, offline).
Buộc offline bằng `--no-llm`.

## Kết nối GitHub

```bash
# 1) tạo repo TRỐNG trên github.com (không kèm README), ví dụ: <user>/synfig-rs
git remote add origin https://github.com/<user>/synfig-rs.git
git branch -M main
git push -u origin main
```

Sau khi push, GitHub Actions sẽ tự build/test/render (tab Actions) — không cần
cài Rust ở máy.

## Giấy phép & ghi công

GPL-3.0-only — chọn tương thích với giấy phép của [synfig/synfig](https://github.com/synfig/synfig).
Lấy cảm hứng từ kiến trúc Canvas/Layer/Valuenode/Waypoint và các kiểu nội suy
của Synfig Studio. Trước khi phân phối rộng rãi, thay file `LICENSE` bằng toàn
văn GPL-3.0 từ <https://www.gnu.org/licenses/gpl-3.0.txt>.

## Lộ trình

- [ ] Đọc/ghi file `.sif` (XML) của Synfig để tương thích hai chiều
- [ ] GUI tối giản (egui) thay CLI
- [ ] Xuất MP4 trực tiếp (gọi FFmpeg)
- [ ] Thêm kiểu nội suy TCB và blend modes
- [ ] Animating text, bones/skeleton cơ bản
