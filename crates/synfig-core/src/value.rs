//! Giá trị động theo thời gian — tương đương Valuenode + Waypoint của Synfig.

/// Thời gian tính bằng giây (kiểu `Time` trong Synfig).
pub type Time = f64;

/// Kiểu nội suy của một waypoint (phía "trước"/"sau" waypoint như Synfig).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Interpolation {
    /// Giữ giá trị của waypoint trước cho tới sát thời điểm này rồi nhảy
    /// (Synfig: Clamped).
    Clamped,
    /// Giữ nguyên giá trị của waypoint này suốt đoạn từ waypoint trước
    /// (Synfig: Constant).
    Constant,
    /// Nội suy tuyến tính (Synfig: Linear).
    Linear,
    /// Ease in/out theo công thức của Synfig: s^p / (s^p + (1-s)^q).
    Ease { p: f64, q: f64 },
}

impl Default for Interpolation {
    fn default() -> Self {
        Interpolation::Linear
    }
}

impl Interpolation {
    /// Hệ số nội suy cho `s` trong đoạn [0, 1].
    pub fn factor(&self, s: f64) -> f64 {
        match *self {
            Interpolation::Clamped => {
                if s >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Interpolation::Constant => 1.0,
            Interpolation::Linear => s,
            Interpolation::Ease { p, q } => {
                if s <= 0.0 {
                    return 0.0;
                }
                if s >= 1.0 {
                    return 1.0;
                }
                let a = s.powf(p);
                let b = (1.0 - s).powf(q);
                a / (a + b)
            }
        }
    }
}

/// Một waypoint: giá trị tại thời điểm `time`, với kiểu nội suy trước/sau.
#[derive(Debug, Clone)]
pub struct Waypoint<T> {
    pub time: Time,
    pub value: T,
    pub before: Interpolation,
    pub after: Interpolation,
}

impl<T> Waypoint<T> {
    pub fn new(time: Time, value: T, before: Interpolation, after: Interpolation) -> Self {
        Waypoint {
            time,
            value,
            before,
            after,
        }
    }
}

/// Giá trị động theo thời gian (Valuenode đơn giản hóa).
#[derive(Debug, Clone)]
pub struct Animated<T> {
    waypoints: Vec<Waypoint<T>>,
}

impl<T: Clone + AnimValue> Animated<T> {
    /// Giá trị cố định (một waypoint duy nhất tại t = 0).
    pub fn constant(value: T) -> Self {
        Animated {
            waypoints: vec![Waypoint::new(
                0.0,
                value,
                Interpolation::Linear,
                Interpolation::Linear,
            )],
        }
    }

    /// Chưa có waypoint nào.
    pub fn empty() -> Self {
        Animated {
            waypoints: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.waypoints.is_empty()
    }

    pub fn len(&self) -> usize {
        self.waypoints.len()
    }

    pub fn clear(&mut self) {
        self.waypoints.clear();
    }

    pub fn waypoints(&self) -> &[Waypoint<T>] {
        &self.waypoints
    }

    pub fn add(&mut self, wp: Waypoint<T>) {
        self.waypoints.push(wp);
        self.waypoints.sort_by(|a, b| {
            a.time
                .partial_cmp(&b.time)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    /// Giá trị tại thời điểm `t`. Đoạn giữa hai waypoint A→B dùng kiểu
    /// nội suy `before` của B (đúng ngữ nghĩa Synfig).
    pub fn value_at(&self, t: Time) -> T {
        if self.waypoints.is_empty() {
            return T::default_value();
        }
        if t <= self.waypoints[0].time {
            return self.waypoints[0].value.clone();
        }
        let last = self.waypoints.len() - 1;
        if t >= self.waypoints[last].time {
            return self.waypoints[last].value.clone();
        }
        for i in 0..last {
            let a = &self.waypoints[i];
            let b = &self.waypoints[i + 1];
            if t >= a.time && t <= b.time {
                let span = b.time - a.time;
                let s = if span <= 0.0 { 1.0 } else { (t - a.time) / span };
                let f = b.before.factor(s);
                return T::lerp(&a.value, &b.value, f);
            }
        }
        self.waypoints[last].value.clone()
    }
}

/// Khả năng nội suy giữa hai giá trị (cần cho `Animated<T>`).
pub trait AnimValue: Sized {
    fn lerp(a: &Self, b: &Self, s: f64) -> Self;
    fn default_value() -> Self;
}

impl AnimValue for f64 {
    fn lerp(a: &f64, b: &f64, s: f64) -> f64 {
        a + (b - a) * s
    }
    fn default_value() -> f64 {
        0.0
    }
}

/// Điểm 2D (vị trí trong hệ tọa độ canvas).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
}

impl AnimValue for Point {
    fn lerp(a: &Point, b: &Point, s: f64) -> Point {
        Point::new(a.x + (b.x - a.x) * s, a.y + (b.y - a.y) * s)
    }
    fn default_value() -> Point {
        Point::new(0.0, 0.0)
    }
}

/// Màu RGB (như `Color` trong Synfig, dạng #rrggbb khi xuất).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b }
    }

    /// Phân tích "#rrggbb" hoặc "#rgb".
    pub fn parse(s: &str) -> Result<Color, String> {
        let s = s.trim();
        let hex = match s.strip_prefix('#') {
            Some(h) => h,
            None => return Err(format!("màu phải bắt đầu bằng '#': {s}")),
        };
        let hex = if hex.len() == 3 {
            let mut out = String::with_capacity(6);
            for c in hex.chars() {
                out.push(c);
                out.push(c);
            }
            out
        } else {
            hex.to_string()
        };
        if hex.len() != 6 || !hex.is_ascii() {
            return Err(format!("màu phải dạng #rrggbb hoặc #rgb: {s}"));
        }
        let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| format!("màu không hợp lệ: {s}"))?;
        let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| format!("màu không hợp lệ: {s}"))?;
        let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| format!("màu không hợp lệ: {s}"))?;
        Ok(Color::new(r, g, b))
    }

    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl AnimValue for Color {
    fn lerp(a: &Color, b: &Color, s: f64) -> Color {
        let mix = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * s).round().clamp(0.0, 255.0) as u8;
        Color::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
    }
    fn default_value() -> Color {
        Color::new(0, 0, 0)
    }
}

impl AnimValue for Vec<Point> {
    fn lerp(a: &Vec<Point>, b: &Vec<Point>, s: f64) -> Vec<Point> {
        if a.is_empty() || b.is_empty() {
            return a.clone();
        }
        let n = a.len().max(b.len());
        let at = |v: &Vec<Point>, i: usize| v[i.min(v.len() - 1)];
        (0..n)
            .map(|i| Point::lerp(&at(a, i), &at(b, i), s))
            .collect()
    }
    fn default_value() -> Vec<Point> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wp(t: Time, v: f64, interp: Interpolation) -> Waypoint<f64> {
        Waypoint::new(t, v, interp, interp)
    }

    #[test]
    fn linear_interpolation() {
        let mut a = Animated::constant(0.0);
        a.add(wp(2.0, 10.0, Interpolation::Linear));
        assert_eq!(a.value_at(1.0), 5.0);
        assert_eq!(a.value_at(0.0), 0.0);
        assert_eq!(a.value_at(3.0), 10.0);
    }

    #[test]
    fn clamped_holds_previous() {
        let mut a = Animated::constant(0.0);
        a.add(wp(2.0, 10.0, Interpolation::Clamped));
        assert_eq!(a.value_at(1.0), 0.0);
        assert_eq!(a.value_at(2.0), 10.0);
    }

    #[test]
    fn constant_holds_next() {
        let mut a = Animated::constant(0.0);
        a.add(wp(2.0, 10.0, Interpolation::Constant));
        assert_eq!(a.value_at(0.5), 10.0);
        assert_eq!(a.value_at(1.5), 10.0);
    }

    #[test]
    fn ease_endpoints() {
        let mut a = Animated::constant(0.0);
        a.add(wp(2.0, 10.0, Interpolation::Ease { p: 2.0, q: 2.0 }));
        let mid = a.value_at(1.0);
        assert!((mid - 5.0).abs() < 1e-9, "ease(2,2) tại giữa phải là trung điểm, được {mid}");
        assert_eq!(a.value_at(0.0), 0.0);
        assert_eq!(a.value_at(2.0), 10.0);
    }

    #[test]
    fn color_parse_and_lerp() {
        let c = Color::parse("#ff8000").unwrap();
        assert_eq!(c, Color::new(255, 128, 0));
        let half = Color::lerp(&Color::new(0, 0, 0), &Color::new(10, 20, 30), 0.5);
        assert_eq!(half, Color::new(5, 10, 15));
        assert_eq!(Color::parse("#abc").unwrap(), Color::new(0xaa, 0xbb, 0xcc));
        assert!(Color::parse("xyz").is_err());
    }
}
