//! Color mapping utilities for fluid visualization

/// RGB color
#[derive(Clone, Copy, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn black() -> Self {
        Self::new(0, 0, 0)
    }

    pub fn white() -> Self {
        Self::new(255, 255, 255)
    }

    /// Lerp between two colors
    pub fn lerp(a: Self, b: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: (a.r as f32 + (b.r as f32 - a.r as f32) * t) as u8,
            g: (a.g as f32 + (b.g as f32 - a.g as f32) * t) as u8,
            b: (a.b as f32 + (b.b as f32 - a.b as f32) * t) as u8,
        }
    }
}

/// Color gradient for mapping scalar values to colors
pub struct Gradient {
    stops: Vec<(f32, Color)>,
}

impl Gradient {
    pub fn new(stops: Vec<(f32, Color)>) -> Self {
        Self { stops }
    }

    /// Sample the gradient at position t (0.0 to 1.0)
    pub fn sample(&self, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);

        if self.stops.is_empty() {
            return Color::black();
        }

        if self.stops.len() == 1 {
            return self.stops[0].1;
        }

        // Find the two stops to interpolate between
        for i in 0..self.stops.len() - 1 {
            let (t0, c0) = self.stops[i];
            let (t1, c1) = self.stops[i + 1];

            if t >= t0 && t <= t1 {
                let local_t = (t - t0) / (t1 - t0);
                return Color::lerp(c0, c1, local_t);
            }
        }

        // Return last color if past the end
        self.stops.last().unwrap().1
    }

    /// Ink-in-water gradient (dark blue to cyan to white)
    pub fn ink() -> Self {
        Self::new(vec![
            (0.0, Color::new(5, 5, 15)),       // Almost black
            (0.2, Color::new(20, 40, 80)),     // Deep blue
            (0.4, Color::new(40, 80, 140)),    // Blue
            (0.6, Color::new(60, 140, 180)),   // Cyan-blue
            (0.8, Color::new(120, 200, 220)),  // Light cyan
            (1.0, Color::new(220, 245, 255)),  // Almost white
        ])
    }

    /// Smoke gradient (black to gray to white)
    pub fn smoke() -> Self {
        Self::new(vec![
            (0.0, Color::new(10, 10, 12)),
            (0.3, Color::new(50, 50, 55)),
            (0.6, Color::new(120, 120, 125)),
            (0.8, Color::new(180, 180, 185)),
            (1.0, Color::new(240, 240, 245)),
        ])
    }

    /// Fire gradient (black to red to yellow to white)
    pub fn fire() -> Self {
        Self::new(vec![
            (0.0, Color::new(10, 5, 5)),
            (0.2, Color::new(80, 20, 10)),
            (0.4, Color::new(180, 50, 20)),
            (0.6, Color::new(255, 120, 30)),
            (0.8, Color::new(255, 200, 80)),
            (1.0, Color::new(255, 255, 200)),
        ])
    }

    /// Plasma gradient (purple to pink to cyan)
    pub fn plasma() -> Self {
        Self::new(vec![
            (0.0, Color::new(15, 5, 25)),
            (0.25, Color::new(100, 20, 120)),
            (0.5, Color::new(200, 50, 150)),
            (0.75, Color::new(255, 130, 180)),
            (1.0, Color::new(200, 220, 255)),
        ])
    }

    /// Rainbow gradient for velocity visualization
    pub fn rainbow() -> Self {
        Self::new(vec![
            (0.0, Color::new(0, 0, 128)),      // Blue
            (0.2, Color::new(0, 128, 255)),    // Cyan
            (0.4, Color::new(0, 255, 128)),    // Green
            (0.6, Color::new(255, 255, 0)),    // Yellow
            (0.8, Color::new(255, 128, 0)),    // Orange
            (1.0, Color::new(255, 0, 0)),      // Red
        ])
    }

    /// Ocean gradient
    pub fn ocean() -> Self {
        Self::new(vec![
            (0.0, Color::new(5, 10, 30)),
            (0.3, Color::new(20, 50, 100)),
            (0.5, Color::new(30, 100, 150)),
            (0.7, Color::new(60, 160, 180)),
            (0.9, Color::new(150, 220, 230)),
            (1.0, Color::new(230, 250, 255)),
        ])
    }

    /// Vorticity gradient (blue for negative, white for zero, red for positive)
    pub fn vorticity() -> Self {
        Self::new(vec![
            (0.0, Color::new(0, 50, 200)),     // Strong negative (blue)
            (0.3, Color::new(50, 100, 180)),
            (0.5, Color::new(30, 30, 35)),     // Zero (dark)
            (0.7, Color::new(180, 100, 50)),
            (1.0, Color::new(200, 50, 0)),     // Strong positive (red)
        ])
    }
}

/// Colormap presets
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorMap {
    Ink,
    Smoke,
    Fire,
    Plasma,
    Rainbow,
    Ocean,
    Vorticity,
}

impl ColorMap {
    pub fn to_gradient(self) -> Gradient {
        match self {
            ColorMap::Ink => Gradient::ink(),
            ColorMap::Smoke => Gradient::smoke(),
            ColorMap::Fire => Gradient::fire(),
            ColorMap::Plasma => Gradient::plasma(),
            ColorMap::Rainbow => Gradient::rainbow(),
            ColorMap::Ocean => Gradient::ocean(),
            ColorMap::Vorticity => Gradient::vorticity(),
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "ink" => Some(ColorMap::Ink),
            "smoke" => Some(ColorMap::Smoke),
            "fire" => Some(ColorMap::Fire),
            "plasma" => Some(ColorMap::Plasma),
            "rainbow" => Some(ColorMap::Rainbow),
            "ocean" => Some(ColorMap::Ocean),
            "vorticity" => Some(ColorMap::Vorticity),
            _ => None,
        }
    }
}
