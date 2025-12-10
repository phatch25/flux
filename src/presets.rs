//! Preset simulation scenarios

use crate::color::ColorMap;
use crate::fluid::FluidGrid;

/// A preset scenario configuration
pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub colormap: ColorMap,
    pub viscosity: f32,
    pub diffusion: f32,
    pub vorticity_strength: f32,
    pub decay: f32,
}

impl Preset {
    pub fn setup(&self, grid: &mut FluidGrid) {
        grid.viscosity = self.viscosity;
        grid.diffusion = self.diffusion;
    }
}

/// Ink drop blooming in water
pub fn ink_drop() -> Preset {
    Preset {
        name: "ink-drop",
        description: "Ink drop blooming in still water",
        colormap: ColorMap::Ink,
        viscosity: 0.0001,
        diffusion: 0.00002,
        vorticity_strength: 5.0,
        decay: 0.998,
    }
}

/// Rising smoke plume
pub fn smoke() -> Preset {
    Preset {
        name: "smoke",
        description: "Smoke rising with thermal turbulence",
        colormap: ColorMap::Smoke,
        viscosity: 0.00005,
        diffusion: 0.00001,
        vorticity_strength: 8.0,
        decay: 0.995,
    }
}

/// Dual vortex interaction
pub fn vortex() -> Preset {
    Preset {
        name: "vortex",
        description: "Two vortices orbiting and interacting",
        colormap: ColorMap::Plasma,
        viscosity: 0.0001,
        diffusion: 0.00001,
        vorticity_strength: 15.0,
        decay: 0.999,
    }
}

/// Fire simulation
pub fn fire() -> Preset {
    Preset {
        name: "fire",
        description: "Flickering fire with rising hot gas",
        colormap: ColorMap::Fire,
        viscosity: 0.00002,
        diffusion: 0.00003,
        vorticity_strength: 10.0,
        decay: 0.99,
    }
}

/// Ocean currents
pub fn ocean() -> Preset {
    Preset {
        name: "ocean",
        description: "Ocean-like swirling currents",
        colormap: ColorMap::Ocean,
        viscosity: 0.0002,
        diffusion: 0.00002,
        vorticity_strength: 3.0,
        decay: 0.9995,
    }
}

/// Get preset by name
pub fn get_preset(name: &str) -> Option<Preset> {
    match name.to_lowercase().as_str() {
        "ink-drop" | "ink" => Some(ink_drop()),
        "smoke" => Some(smoke()),
        "vortex" => Some(vortex()),
        "fire" => Some(fire()),
        "ocean" => Some(ocean()),
        _ => None,
    }
}

/// List all available presets
pub fn list_presets() -> Vec<Preset> {
    vec![ink_drop(), smoke(), vortex(), fire(), ocean()]
}

/// Apply per-frame preset behavior
pub fn apply_frame_behavior(
    grid: &mut FluidGrid,
    preset: &Preset,
    frame: usize,
    total_frames: usize,
) {
    let size = grid.size as f32;
    let center = size / 2.0;

    match preset.name {
        "ink-drop" | "ink" => {
            // Initial burst then occasional drips
            if frame == 0 {
                // Main drop
                grid.add_density_circle(center, center * 0.3, 8.0, 500.0);
                grid.add_velocity_circle(center, center * 0.3, 12.0, 0.0, 50.0);
            } else if frame % 60 == 30 && frame < total_frames / 2 {
                // Additional drips
                let offset = ((frame as f32 * 0.1).sin() * 20.0) as f32;
                grid.add_density_circle(center + offset, 5.0, 4.0, 200.0);
                grid.add_velocity_circle(center + offset, 5.0, 6.0, offset * 0.5, 30.0);
            }
        }

        "smoke" => {
            // Continuous smoke source at bottom with some randomness
            let wobble = ((frame as f32) * 0.15).sin() * 10.0;
            let intensity = 150.0 + ((frame as f32) * 0.3).sin() * 50.0;

            grid.add_density_circle(center + wobble, size - 10.0, 6.0, intensity);
            grid.add_velocity_circle(center + wobble, size - 10.0, 10.0, wobble * 2.0, -80.0);

            // Add some lateral disturbance
            if frame % 20 == 0 {
                let side = if frame % 40 == 0 { -1.0 } else { 1.0 };
                grid.add_velocity_circle(center + side * 30.0, size * 0.6, 15.0, side * 40.0, 0.0);
            }
        }

        "vortex" => {
            // Two counter-rotating vortices
            if frame == 0 {
                let offset = size * 0.2;

                // Left vortex (counter-clockwise)
                grid.add_density_circle(center - offset, center, 10.0, 300.0);
                grid.add_velocity_circle(center - offset, center - 15.0, 8.0, 60.0, 0.0);
                grid.add_velocity_circle(center - offset, center + 15.0, 8.0, -60.0, 0.0);

                // Right vortex (clockwise)
                grid.add_density_circle(center + offset, center, 10.0, 300.0);
                grid.add_velocity_circle(center + offset, center - 15.0, 8.0, -60.0, 0.0);
                grid.add_velocity_circle(center + offset, center + 15.0, 8.0, 60.0, 0.0);
            }

            // Occasional density injection to keep it visible
            if frame % 40 == 20 {
                grid.add_density_circle(center, center, 20.0, 50.0);
            }
        }

        "fire" => {
            // Fire source at bottom
            let base_y = size - 5.0;

            // Multiple flickering sources
            for i in 0..3 {
                let x_offset = (i as f32 - 1.0) * 15.0;
                let phase = frame as f32 * 0.2 + i as f32 * 2.0;
                let flicker = 0.7 + 0.3 * phase.sin();
                let wobble = (phase * 1.3).sin() * 5.0;

                grid.add_density_circle(
                    center + x_offset + wobble,
                    base_y,
                    4.0 + flicker * 2.0,
                    200.0 * flicker,
                );
                grid.add_velocity_circle(
                    center + x_offset + wobble,
                    base_y,
                    6.0,
                    wobble * 3.0,
                    -100.0 * flicker,
                );
            }
        }

        "ocean" => {
            // Gentle swirling currents
            if frame == 0 {
                // Initial pattern
                for i in 0..4 {
                    for j in 0..4 {
                        let x = size * (0.2 + i as f32 * 0.2);
                        let y = size * (0.2 + j as f32 * 0.2);
                        let angle = (i + j) as f32 * 1.5;
                        grid.add_density_circle(x, y, 8.0, 150.0);
                        grid.add_velocity_circle(
                            x, y, 12.0,
                            angle.cos() * 30.0,
                            angle.sin() * 30.0,
                        );
                    }
                }
            }

            // Gentle edge currents
            if frame % 30 == 0 {
                let phase = frame as f32 * 0.05;
                grid.add_velocity_circle(10.0, center, 15.0, 20.0, phase.sin() * 10.0);
                grid.add_velocity_circle(size - 10.0, center, 15.0, -20.0, phase.cos() * 10.0);
            }
        }

        _ => {}
    }

    // Apply vorticity confinement
    if preset.vorticity_strength > 0.0 {
        grid.apply_vorticity_confinement(preset.vorticity_strength);
    }

    // Apply decay
    if preset.decay < 1.0 {
        grid.decay_density(preset.decay);
    }
}
