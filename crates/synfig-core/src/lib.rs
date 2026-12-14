//! synfig-core — lõi hoạt hình 2D lấy cảm hứng từ [Synfig Studio](https://github.com/synfig/synfig).
//!
//! Mô hình bám sát các khái niệm cốt lõi của Synfig:
//! * `Canvas` — khung vẽ với kích thước, fps, khoảng thời gian và danh sách layer.
//! * `Layer` — các lớp đồ họa (gradient, circle, rect, star, polyline, text).
//! * `Animated<T>` — tương đương Valuenode: mọi tham số đều có thể gắn
//!   `Waypoint` để hoạt hình theo thời gian.
//! * `Interpolation` — các kiểu nội suy waypoint của Synfig:
//!   `Clamped`, `Constant`, `Linear`, `Ease { p, q }`.
//!
//! Renderer xuất SVG từng frame một cách tất định (không phụ thuộc thời gian
//! thực), nên kết quả có thể nối thành phim bằng FFmpeg hoặc xem qua index.html.

pub mod canvas;
pub mod layer;
pub mod scene;
pub mod svg;
pub mod value;

pub use canvas::Canvas;
pub use layer::{Layer, ParamValue};
pub use value::{Animated, Color, Interpolation, Point, Time, Waypoint};
