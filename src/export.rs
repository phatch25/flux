//! Export functionality for PNG frames and GIF animations

use crate::color::ColorMap;
use crate::fluid::FluidGrid;
use gif::{Encoder, Frame, Repeat};
use image::{ImageBuffer, Rgb, RgbImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

/// Visualization mode
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VisMode {
    Density,
    Velocity,
    Vorticity,
}

impl VisMode {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "density" => Some(VisMode::Density),
            "velocity" => Some(VisMode::Velocity),
            "vorticity" => Some(VisMode::Vorticity),
            _ => None,
        }
    }
}

/// Render a fluid grid to an image
pub fn render_frame(
    grid: &FluidGrid,
    mode: VisMode,
    colormap: ColorMap,
    scale: usize,
) -> RgbImage {
    let width = grid.size * scale;
    let height = grid.size * scale;
    let gradient = colormap.to_gradient();

    let mut img: RgbImage = ImageBuffer::new(width as u32, height as u32);

    // Find min/max for normalization
    let (min_val, max_val) = match mode {
        VisMode::Density => {
            let max = grid.density.iter().cloned().fold(0.0f32, f32::max);
            (0.0, max.max(0.001))
        }
        VisMode::Velocity => {
            let max = (0..grid.size)
                .flat_map(|y| (0..grid.size).map(move |x| (x, y)))
                .map(|(x, y)| grid.velocity_magnitude(x, y))
                .fold(0.0f32, f32::max);
            (0.0, max.max(0.001))
        }
        VisMode::Vorticity => {
            let vals: Vec<f32> = (0..grid.size)
                .flat_map(|y| (0..grid.size).map(move |x| (x, y)))
                .map(|(x, y)| grid.vorticity(x, y))
                .collect();
            let max = vals.iter().cloned().fold(0.0f32, |a, b| a.max(b.abs()));
            (-max.max(0.001), max.max(0.001))
        }
    };

    for py in 0..height {
        for px in 0..width {
            let x = px / scale;
            let y = py / scale;

            let val = match mode {
                VisMode::Density => grid.density[grid.ix(x, y)],
                VisMode::Velocity => grid.velocity_magnitude(x, y),
                VisMode::Vorticity => grid.vorticity(x, y),
            };

            // Normalize to 0-1
            let t = match mode {
                VisMode::Vorticity => (val - min_val) / (max_val - min_val),
                _ => (val / max_val).clamp(0.0, 1.0),
            };

            let color = gradient.sample(t);
            img.put_pixel(px as u32, py as u32, Rgb([color.r, color.g, color.b]));
        }
    }

    img
}

/// Save a single frame as PNG
pub fn save_png(
    grid: &FluidGrid,
    path: &Path,
    mode: VisMode,
    colormap: ColorMap,
    scale: usize,
) -> Result<(), image::ImageError> {
    let img = render_frame(grid, mode, colormap, scale);
    img.save(path)
}

/// GIF export error
#[derive(Debug)]
pub enum ExportError {
    Io(std::io::Error),
    Gif(String),
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportError::Io(e) => write!(f, "IO error: {}", e),
            ExportError::Gif(s) => write!(f, "GIF error: {}", s),
        }
    }
}

impl std::error::Error for ExportError {}

impl From<std::io::Error> for ExportError {
    fn from(e: std::io::Error) -> Self {
        ExportError::Io(e)
    }
}

impl From<gif::EncodingError> for ExportError {
    fn from(e: gif::EncodingError) -> Self {
        ExportError::Gif(e.to_string())
    }
}

/// GIF encoder wrapper
pub struct GifExporter {
    encoder: Encoder<BufWriter<File>>,
    width: u16,
    height: u16,
    scale: usize,
    mode: VisMode,
    colormap: ColorMap,
    delay: u16,
}

impl GifExporter {
    /// Create a new GIF exporter
    pub fn new(
        path: &Path,
        grid_size: usize,
        scale: usize,
        mode: VisMode,
        colormap: ColorMap,
        fps: u16,
    ) -> Result<Self, ExportError> {
        let width = (grid_size * scale) as u16;
        let height = (grid_size * scale) as u16;

        let file = File::create(path)?;
        let writer = BufWriter::new(file);

        let mut encoder = Encoder::new(writer, width, height, &[])?;
        encoder.set_repeat(Repeat::Infinite)?;

        // Delay in centiseconds (100 = 1 second)
        let delay = (100 / fps).max(1);

        Ok(Self {
            encoder,
            width,
            height,
            scale,
            mode,
            colormap,
            delay,
        })
    }

    /// Add a frame to the GIF
    pub fn add_frame(&mut self, grid: &FluidGrid) -> Result<(), ExportError> {
        let img = render_frame(grid, self.mode, self.colormap, self.scale);

        // Convert to indexed color (GIF requirement)
        let mut pixels: Vec<u8> = Vec::with_capacity((self.width as usize) * (self.height as usize) * 3);
        for pixel in img.pixels() {
            pixels.push(pixel[0]);
            pixels.push(pixel[1]);
            pixels.push(pixel[2]);
        }

        let mut frame = Frame::from_rgb(self.width, self.height, &pixels);
        frame.delay = self.delay;

        self.encoder.write_frame(&frame)?;
        Ok(())
    }
}

/// Simple progress display
pub fn print_progress(current: usize, total: usize, msg: &str) {
    let pct = (current as f32 / total as f32 * 100.0) as usize;
    let bar_width = 30;
    let filled = (pct * bar_width / 100).min(bar_width);
    let empty = bar_width - filled;

    print!(
        "\r[{}{}] {:3}% - {}",
        "=".repeat(filled),
        " ".repeat(empty),
        pct,
        msg
    );

    if current >= total {
        println!();
    }

    use std::io::Write;
    std::io::stdout().flush().ok();
}
