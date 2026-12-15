//! Critically damped exponential easing springs and high-resolution QPC clock.

use windows::Win32::System::Performance::QueryPerformanceCounter;
use windows::Win32::System::Performance::QueryPerformanceFrequency;

/// High-resolution monotonic clock backed by Windows `QueryPerformanceCounter`.
#[derive(Clone, Copy, Debug)]
pub struct QpcClock {
    freq: f64,
    last: i64,
}

impl QpcClock {
    /// Initializes the clock at the current timestamp.
    #[must_use]
    pub fn new() -> Self {
        let mut freq: i64 = 1;
        let mut now: i64 = 0;
        // SAFETY: `QueryPerformanceFrequency` and `QueryPerformanceCounter` write to stack `i64`s.
        unsafe {
            let _ = QueryPerformanceFrequency(&mut freq);
            let _ = QueryPerformanceCounter(&mut now);
        }
        Self {
            freq: (freq.max(1)) as f64,
            last: now,
        }
    }

    /// Returns elapsed seconds since the previous call, clamped to `[0.001, 0.05]`.
    pub fn tick_dt(&mut self) -> f32 {
        let mut now: i64 = 0;
        // SAFETY: `QueryPerformanceCounter` writes to stack `i64`.
        unsafe {
            let _ = QueryPerformanceCounter(&mut now);
        }
        let dt = ((now - self.last) as f64 / self.freq) as f32;
        self.last = now;
        dt.clamp(0.001, 0.05)
    }
}

impl Default for QpcClock {
    fn default() -> Self {
        Self::new()
    }
}

/// Unconditionally stable exponential-damping spring for snappy Mac-style micro-interactions.
#[derive(Clone, Copy, Debug)]
pub struct SpringValue {
    pub value: f32,
    pub target: f32,
    pub speed: f32,
    pub epsilon: f32,
}

impl SpringValue {
    /// Creates a settled spring initialized at `initial`.
    #[must_use]
    pub const fn new(initial: f32, speed: f32, epsilon: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            speed,
            epsilon,
        }
    }

    /// Sets a new target value.
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Snaps immediately to `value`.
    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
    }

    /// Advances the spring by `dt` seconds. Returns `true` if still animating.
    pub fn step(&mut self, dt: f32) -> bool {
        let diff = self.target - self.value;
        if diff.abs() <= self.epsilon {
            self.value = self.target;
            return false;
        }
        let alpha = 1.0 - (-self.speed * dt).exp();
        self.value += diff * alpha;
        if (self.target - self.value).abs() <= self.epsilon {
            self.value = self.target;
            false
        } else {
            true
        }
    }

    /// Returns whether the spring has not yet settled at its target.
    #[must_use]
    pub fn is_active(self) -> bool {
        (self.target - self.value).abs() > self.epsilon
    }
}

/// Animated rectangle + corner radius for crisp, responsive window snapping.
#[derive(Clone, Copy, Debug)]
pub struct SpringRect {
    pub x: SpringValue,
    pub y: SpringValue,
    pub w: SpringValue,
    pub h: SpringValue,
    pub radius: SpringValue,
}

impl SpringRect {
    /// Creates a spring rectangle initialized at `(x, y, w, h, radius)`.
    #[must_use]
    pub const fn new(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Self {
        let speed = 32.0;
        let eps = 0.35;
        Self {
            x: SpringValue::new(x, speed, eps),
            y: SpringValue::new(y, speed, eps),
            w: SpringValue::new(w, speed, eps),
            h: SpringValue::new(h, speed, eps),
            radius: SpringValue::new(radius, speed, 0.25),
        }
    }

    /// Sets new target bounds and corner radius.
    pub fn set_target(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        self.x.set_target(x);
        self.y.set_target(y);
        self.w.set_target(w);
        self.h.set_target(h);
        self.radius.set_target(radius);
    }

    /// Snaps immediately to the given bounds and corner radius.
    pub fn snap(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        self.x.snap(x);
        self.y.snap(y);
        self.w.snap(w);
        self.h.snap(h);
        self.radius.snap(radius);
    }

    /// Advances all 5 springs by `dt`. Returns `true` if any component is still moving.
    pub fn step(&mut self, dt: f32) -> bool {
        let a = self.x.step(dt);
        let b = self.y.step(dt);
        let c = self.w.step(dt);
        let d = self.h.step(dt);
        let e = self.radius.step(dt);
        a || b || c || d || e
    }
}
