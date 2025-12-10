//! ASCII art visualization for terminal output

use crate::fluid::FluidGrid;

/// ASCII density characters from sparse to dense
const DENSITY_CHARS: &[char] = &[' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

/// Render fluid to ASCII art
pub fn render_ascii(grid: &FluidGrid, width: usize, height: usize) -> String {
    let mut output = String::with_capacity((width + 1) * height);

    // Find max density for normalization
    let max_density = grid.density.iter().cloned().fold(0.001f32, f32::max);

    // Sample grid and convert to ASCII
    for row in 0..height {
        for col in 0..width {
            // Map terminal coords to grid coords
            let gx = (col * grid.size / width).min(grid.size - 1);
            let gy = (row * grid.size / height).min(grid.size - 1);

            let idx = grid.ix(gx, gy);
            let density = grid.density[idx];

            // Normalize and map to character
            let normalized = (density / max_density).clamp(0.0, 1.0);
            let char_idx = (normalized * (DENSITY_CHARS.len() - 1) as f32) as usize;
            output.push(DENSITY_CHARS[char_idx]);
        }
        output.push('\n');
    }

    output
}

/// Render with ANSI color codes for enhanced terminal display
pub fn render_ascii_color(grid: &FluidGrid, width: usize, height: usize) -> String {
    let mut output = String::with_capacity((width + 20) * height);

    let max_density = grid.density.iter().cloned().fold(0.001f32, f32::max);

    for row in 0..height {
        for col in 0..width {
            let gx = (col * grid.size / width).min(grid.size - 1);
            let gy = (row * grid.size / height).min(grid.size - 1);

            let idx = grid.ix(gx, gy);
            let density = grid.density[idx];
            let normalized = (density / max_density).clamp(0.0, 1.0);

            // Map to blue-cyan-white gradient using ANSI 256 colors
            let color_code = if normalized < 0.01 {
                16 // Black background
            } else if normalized < 0.2 {
                17 // Dark blue
            } else if normalized < 0.4 {
                24 // Blue
            } else if normalized < 0.6 {
                31 // Cyan-blue
            } else if normalized < 0.8 {
                44 // Cyan
            } else {
                159 // Light cyan/white
            };

            let char_idx = (normalized * (DENSITY_CHARS.len() - 1) as f32) as usize;
            output.push_str(&format!(
                "\x1b[38;5;{}m{}",
                color_code,
                DENSITY_CHARS[char_idx]
            ));
        }
        output.push_str("\x1b[0m\n"); // Reset color at end of line
    }

    output
}

/// Render velocity field as arrows
pub fn render_velocity_ascii(grid: &FluidGrid, width: usize, height: usize) -> String {
    let mut output = String::with_capacity((width + 1) * height);

    // Arrow characters based on direction
    let arrows = ['→', '↗', '↑', '↖', '←', '↙', '↓', '↘'];

    for row in 0..height {
        for col in 0..width {
            let gx = (col * grid.size / width).min(grid.size - 1);
            let gy = (row * grid.size / height).min(grid.size - 1);

            let idx = grid.ix(gx, gy);
            let u = grid.u[idx];
            let v = grid.v[idx];

            let magnitude = (u * u + v * v).sqrt();

            if magnitude < 0.1 {
                output.push(' ');
            } else {
                // Calculate angle and map to arrow
                let angle = v.atan2(u);
                let arrow_idx = ((angle + std::f32::consts::PI) / (std::f32::consts::PI / 4.0)) as usize % 8;
                output.push(arrows[arrow_idx]);
            }
        }
        output.push('\n');
    }

    output
}

/// Print simulation statistics
pub fn print_stats(grid: &FluidGrid) {
    let total_density: f32 = grid.density.iter().sum();
    let max_density = grid.density.iter().cloned().fold(0.0f32, f32::max);

    let max_velocity = (0..grid.size)
        .flat_map(|y| (0..grid.size).map(move |x| (x, y)))
        .map(|(x, y)| grid.velocity_magnitude(x, y))
        .fold(0.0f32, f32::max);

    println!(
        "Density: total={:.1}, max={:.3} | Velocity: max={:.3}",
        total_density, max_density, max_velocity
    );
}
