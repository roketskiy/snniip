//! Critically damped spring animations and high-resolution QPC clock.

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

/// Critically damped 1D spring for smooth, natural Mac-like micro-interactions.
#[derive(Clone, Copy, Debug)]
pub struct SpringValue {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl SpringValue {
    /// Creates a settled spring initialized at `initial`.
    #[must_use]
    pub const fn new(initial: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: initial,
            target: initial,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    /// Sets a new target value.
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Snaps immediately to `value` and clears velocity.
    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    /// Advances the spring by `dt` seconds. Returns `true` if still animating.
    pub fn step(&mut self, dt: f32) -> bool {
        let displacement = self.value - self.target;
        let force = -self.stiffness * displacement - self.damping * self.velocity;
        self.velocity += force * dt;
        self.value += self.velocity * dt;

        if (self.value - self.target).abs() < 0.02 && self.velocity.abs() < 0.05 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }

    /// Returns whether the spring has not yet settled at its target.
    #[must_use]
    pub fn is_active(self) -> bool {
        (self.value - self.target).abs() >= 0.02 || self.velocity.abs() >= 0.05
    }
}

/// Critically damped animated rectangle + corner radius for smooth window snapping.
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
        let k = 420.0;
        let c = 38.0;
        Self {
            x: SpringValue::new(x, k, c),
            y: SpringValue::new(y, k, c),
            w: SpringValue::new(w, k, c),
            h: SpringValue::new(h, k, c),
            radius: SpringValue::new(radius, k, c),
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
