//! Sonification of fluid dynamics - hear what turbulence sounds like

use crate::fluid::FluidGrid;
use hound::{WavSpec, WavWriter};
use std::f32::consts::PI;
use std::path::Path;

const SAMPLE_RATE: u32 = 44100;

/// Audio parameters extracted from a fluid frame
#[derive(Clone, Debug)]
pub struct FluidSound {
    /// Total vorticity (absolute) - maps to pitch
    pub vorticity: f32,
    /// Total kinetic energy - maps to amplitude
    pub energy: f32,
    /// Vorticity variance - maps to harmonic richness
    pub turbulence: f32,
    /// Density center of mass X (0-1) - maps to stereo pan
    pub density_x: f32,
    /// Density center of mass Y (0-1) - maps to... something
    pub density_y: f32,
    /// Total density
    pub density_total: f32,
}

impl FluidSound {
    /// Extract audio parameters from a fluid grid
    pub fn from_grid(grid: &FluidGrid) -> Self {
        let n = grid.size;
        let mut total_vort = 0.0f32;
        let mut vort_sq_sum = 0.0f32;
        let mut total_energy = 0.0f32;
        let mut density_total = 0.0f32;
        let mut density_x_sum = 0.0f32;
        let mut density_y_sum = 0.0f32;

        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let vort = grid.vorticity(x, y);
                total_vort += vort.abs();
                vort_sq_sum += vort * vort;

                let vel_mag = grid.velocity_magnitude(x, y);
                total_energy += vel_mag * vel_mag;

                let idx = grid.ix(x, y);
                let d = grid.density[idx];
                density_total += d;
                density_x_sum += d * x as f32;
                density_y_sum += d * y as f32;
            }
        }

        let cell_count = ((n - 2) * (n - 2)) as f32;
        let avg_vort = total_vort / cell_count;
        let avg_vort_sq = vort_sq_sum / cell_count;
        let turbulence = (avg_vort_sq - avg_vort * avg_vort).sqrt();

        let density_x = if density_total > 0.001 {
            density_x_sum / density_total / n as f32
        } else {
            0.5
        };
        let density_y = if density_total > 0.001 {
            density_y_sum / density_total / n as f32
        } else {
            0.5
        };

        Self {
            vorticity: total_vort,
            energy: total_energy,
            turbulence,
            density_x,
            density_y,
            density_total,
        }
    }
}

/// Sonification parameters
pub struct SonifyParams {
    /// Base frequency range (Hz)
    pub freq_min: f32,
    pub freq_max: f32,
    /// Duration per simulation frame (seconds)
    pub frame_duration: f32,
    /// Master volume
    pub volume: f32,
    /// Add harmonics based on turbulence
    pub harmonics: bool,
    /// Add noise based on turbulence
    pub noise: bool,
}

impl Default for SonifyParams {
    fn default() -> Self {
        Self {
            freq_min: 80.0,
            freq_max: 800.0,
            frame_duration: 0.05,  // 20 fps = 50ms per frame
            volume: 0.7,
            harmonics: true,
            noise: true,
        }
    }
}

/// Sonify a sequence of fluid sounds to WAV
pub fn sonify_to_wav(
    sounds: &[FluidSound],
    path: &Path,
    params: &SonifyParams,
) -> Result<(), hound::Error> {
    let spec = WavSpec {
        channels: 2,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = WavWriter::create(path, spec)?;
    let samples_per_frame = (SAMPLE_RATE as f32 * params.frame_duration) as usize;

    // Find max values for normalization
    let max_vort = sounds.iter().map(|s| s.vorticity).fold(0.0f32, f32::max).max(0.001);
    let max_energy = sounds.iter().map(|s| s.energy).fold(0.0f32, f32::max).max(0.001);
    let max_turb = sounds.iter().map(|s| s.turbulence).fold(0.0f32, f32::max).max(0.001);
    let max_density = sounds.iter().map(|s| s.density_total).fold(0.0f32, f32::max).max(0.001);

    let mut phase = 0.0f32;
    let mut phase2 = 0.0f32;
    let mut phase3 = 0.0f32;
    let mut noise_state = 12345u32;

    for (frame_idx, sound) in sounds.iter().enumerate() {
        // Map fluid properties to audio
        let vort_norm = (sound.vorticity / max_vort).clamp(0.0, 1.0);
        let energy_norm = (sound.energy / max_energy).sqrt().clamp(0.0, 1.0);
        let turb_norm = (sound.turbulence / max_turb).clamp(0.0, 1.0);
        let density_norm = (sound.density_total / max_density).clamp(0.0, 1.0);

        // Frequency based on vorticity
        let freq = params.freq_min + vort_norm * (params.freq_max - params.freq_min);

        // Amplitude based on energy and density
        let amp = energy_norm * 0.5 + density_norm * 0.5;

        // Stereo pan based on density position
        let pan = sound.density_x; // 0 = left, 1 = right

        for sample_idx in 0..samples_per_frame {
            // Smooth transitions between frames
            let t = sample_idx as f32 / samples_per_frame as f32;

            // Base waveform (saw-ish for richness)
            let base = (phase * 2.0 - 1.0) * 0.5 + (phase * 2.0 * PI).sin() * 0.5;

            // Harmonics based on turbulence
            let harmonic = if params.harmonics {
                let h2 = (phase2 * 2.0 * PI).sin() * 0.3 * turb_norm;
                let h3 = (phase3 * 2.0 * PI).sin() * 0.2 * turb_norm;
                h2 + h3
            } else {
                0.0
            };

            // Noise based on turbulence
            let noise_val = if params.noise {
                // Simple LCG noise
                noise_state = noise_state.wrapping_mul(1103515245).wrapping_add(12345);
                let n = (noise_state as f32 / u32::MAX as f32) * 2.0 - 1.0;
                n * 0.15 * turb_norm
            } else {
                0.0
            };

            let sample = (base + harmonic + noise_val) * amp * params.volume;

            // Stereo panning
            let left = sample * (1.0 - pan) * 1.4;
            let right = sample * pan * 1.4;

            // Convert to i16
            let left_i16 = (left.clamp(-1.0, 1.0) * 32767.0) as i16;
            let right_i16 = (right.clamp(-1.0, 1.0) * 32767.0) as i16;

            writer.write_sample(left_i16)?;
            writer.write_sample(right_i16)?;

            // Advance phases
            phase = (phase + freq / SAMPLE_RATE as f32) % 1.0;
            phase2 = (phase2 + freq * 2.0 / SAMPLE_RATE as f32) % 1.0;
            phase3 = (phase3 + freq * 3.0 / SAMPLE_RATE as f32) % 1.0;
        }
    }

    writer.finalize()?;
    Ok(())
}

/// Quick progress display
pub fn print_audio_progress(current: usize, total: usize) {
    let pct = (current as f32 / total as f32 * 100.0) as usize;
    let bar_width = 30;
    let filled = (pct * bar_width / 100).min(bar_width);
    let empty = bar_width - filled;

    print!(
        "\r[{}{}] {:3}% - Sonifying frame {}/{}",
        "=".repeat(filled),
        " ".repeat(empty),
        pct,
        current,
        total
    );

    if current >= total {
        println!();
    }

    use std::io::Write;
    std::io::stdout().flush().ok();
}
