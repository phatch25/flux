//! FLUX - Real-time Fluid Dynamics Simulator
//!
//! Simulates incompressible fluid flow using the Navier-Stokes equations.

use clap::{Parser, Subcommand};
use flux::{
    apply_frame_behavior, get_preset, list_presets, render_ascii_color,
    sonify_to_wav, ColorMap, FluidGrid, FluidSound, GifExporter, SonifyParams, VisMode,
};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "flux")]
#[command(author = "Claude <claude@anthropic.com>")]
#[command(version = "0.1.0")]
#[command(about = "Real-time fluid dynamics simulator", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Render a fluid simulation to GIF
    Render {
        /// Output file path
        #[arg(short, long, default_value = "fluid.gif")]
        output: PathBuf,

        /// Preset to use (ink-drop, smoke, vortex, fire, ocean)
        #[arg(short, long, default_value = "ink-drop")]
        preset: String,

        /// Grid resolution
        #[arg(short, long, default_value = "128")]
        resolution: usize,

        /// Number of frames to render
        #[arg(short, long, default_value = "200")]
        frames: usize,

        /// Output scale multiplier
        #[arg(short, long, default_value = "4")]
        scale: usize,

        /// Frames per second
        #[arg(long, default_value = "30")]
        fps: u16,

        /// Visualization mode (density, velocity, vorticity)
        #[arg(short, long, default_value = "density")]
        mode: String,

        /// Color map (ink, smoke, fire, plasma, rainbow, ocean)
        #[arg(short, long)]
        colormap: Option<String>,

        /// Custom viscosity
        #[arg(long)]
        viscosity: Option<f32>,

        /// Custom diffusion rate
        #[arg(long)]
        diffusion: Option<f32>,
    },

    /// Run simulation in terminal with ASCII visualization
    Simulate {
        /// Preset to use
        #[arg(short, long, default_value = "smoke")]
        preset: String,

        /// Grid resolution
        #[arg(short, long, default_value = "64")]
        resolution: usize,

        /// Terminal width for output
        #[arg(short, long, default_value = "80")]
        width: usize,

        /// Terminal height for output
        #[arg(short, long, default_value = "40")]
        height: usize,

        /// Delay between frames in milliseconds
        #[arg(short, long, default_value = "50")]
        delay: u64,

        /// Number of frames (0 for infinite)
        #[arg(short, long, default_value = "0")]
        frames: usize,
    },

    /// List available presets
    Presets,

    /// Show information about the simulation
    Info,

    /// Sonify a fluid simulation to WAV audio
    Sonify {
        /// Output WAV file path
        #[arg(short, long, default_value = "fluid.wav")]
        output: PathBuf,

        /// Preset to use
        #[arg(short, long, default_value = "vortex")]
        preset: String,

        /// Grid resolution
        #[arg(short, long, default_value = "64")]
        resolution: usize,

        /// Number of simulation frames
        #[arg(short, long, default_value = "300")]
        frames: usize,

        /// Minimum frequency (Hz)
        #[arg(long, default_value = "80")]
        freq_min: f32,

        /// Maximum frequency (Hz)
        #[arg(long, default_value = "800")]
        freq_max: f32,

        /// Duration per frame in seconds
        #[arg(long, default_value = "0.05")]
        frame_duration: f32,

        /// Disable harmonics
        #[arg(long)]
        no_harmonics: bool,

        /// Disable noise
        #[arg(long)]
        no_noise: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Render {
            output,
            preset,
            resolution,
            frames,
            scale,
            fps,
            mode,
            colormap,
            viscosity,
            diffusion,
        } => {
            render_simulation(
                &output,
                &preset,
                resolution,
                frames,
                scale,
                fps,
                &mode,
                colormap.as_deref(),
                viscosity,
                diffusion,
            );
        }

        Commands::Simulate {
            preset,
            resolution,
            width,
            height,
            delay,
            frames,
        } => {
            run_ascii_simulation(&preset, resolution, width, height, delay, frames);
        }

        Commands::Presets => {
            list_available_presets();
        }

        Commands::Info => {
            print_info();
        }

        Commands::Sonify {
            output,
            preset,
            resolution,
            frames,
            freq_min,
            freq_max,
            frame_duration,
            no_harmonics,
            no_noise,
        } => {
            sonify_simulation(
                &output,
                &preset,
                resolution,
                frames,
                freq_min,
                freq_max,
                frame_duration,
                !no_harmonics,
                !no_noise,
            );
        }
    }
}

fn render_simulation(
    output: &PathBuf,
    preset_name: &str,
    resolution: usize,
    frames: usize,
    scale: usize,
    fps: u16,
    mode: &str,
    colormap: Option<&str>,
    viscosity: Option<f32>,
    diffusion: Option<f32>,
) {
    let preset = match get_preset(preset_name) {
        Some(p) => p,
        None => {
            eprintln!("Unknown preset: {}. Use 'flux presets' to see available options.", preset_name);
            std::process::exit(1);
        }
    };

    let vis_mode = VisMode::from_str(mode).unwrap_or(VisMode::Density);
    let color = colormap
        .and_then(ColorMap::from_str)
        .unwrap_or(preset.colormap);

    println!("FLUX - Fluid Dynamics Simulator");
    println!("================================");
    println!("Preset: {} - {}", preset.name, preset.description);
    println!("Resolution: {}x{}", resolution, resolution);
    println!("Frames: {}", frames);
    println!("Output: {}", output.display());
    println!();

    let mut grid = FluidGrid::new(resolution);
    preset.setup(&mut grid);

    // Apply custom parameters if provided
    if let Some(v) = viscosity {
        grid.viscosity = v;
    }
    if let Some(d) = diffusion {
        grid.diffusion = d;
    }

    // Create GIF exporter
    let mut exporter = match GifExporter::new(output, resolution, scale, vis_mode, color, fps) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("Failed to create output file: {}", err);
            std::process::exit(1);
        }
    };

    // Simulation loop
    for frame in 0..frames {
        // Apply preset-specific behavior
        apply_frame_behavior(&mut grid, &preset, frame, frames);

        // Step simulation
        grid.step();

        // Export frame
        if let Err(err) = exporter.add_frame(&grid) {
            eprintln!("Failed to write frame {}: {}", frame, err);
            std::process::exit(1);
        }

        // Progress
        flux::export::print_progress(frame + 1, frames, &format!("Frame {}/{}", frame + 1, frames));
    }

    println!("\nDone! Output saved to {}", output.display());
}

fn run_ascii_simulation(
    preset_name: &str,
    resolution: usize,
    width: usize,
    height: usize,
    delay: u64,
    max_frames: usize,
) {
    let preset = match get_preset(preset_name) {
        Some(p) => p,
        None => {
            eprintln!("Unknown preset: {}", preset_name);
            std::process::exit(1);
        }
    };

    let mut grid = FluidGrid::new(resolution);
    preset.setup(&mut grid);

    println!("FLUX - {} [Press Ctrl+C to stop]", preset.description);
    println!();

    let infinite = max_frames == 0;
    let mut frame = 0;

    loop {
        // Clear screen
        print!("\x1b[2J\x1b[H");

        // Apply preset behavior
        apply_frame_behavior(&mut grid, &preset, frame, if infinite { 1000 } else { max_frames });

        // Step simulation
        grid.step();

        // Render ASCII
        let ascii = render_ascii_color(&grid, width, height);
        print!("{}", ascii);

        // Stats
        flux::ascii::print_stats(&grid);
        println!("Frame: {} | Preset: {}", frame, preset.name);

        frame += 1;

        if !infinite && frame >= max_frames {
            break;
        }

        thread::sleep(Duration::from_millis(delay));
    }
}

fn list_available_presets() {
    println!("Available Presets:");
    println!("==================");
    for preset in list_presets() {
        println!("  {:12} - {}", preset.name, preset.description);
    }
    println!();
    println!("Usage: flux render --preset <name>");
}

fn print_info() {
    println!(r#"
FLUX - Real-time Fluid Dynamics Simulator
==========================================

Implements the incompressible Navier-Stokes equations using
Jos Stam's "Stable Fluids" method (SIGGRAPH 1999).

The Navier-Stokes Equations:
  ∂u/∂t = -(u·∇)u + ν∇²u - ∇p + f
  ∇·u = 0

Where:
  u = velocity field
  ν = kinematic viscosity
  p = pressure (enforces incompressibility)
  f = external forces

Algorithm Steps:
  1. Add external forces (sources)
  2. Advection - move quantities through velocity field
     (semi-Lagrangian: trace particles backwards, interpolate)
  3. Diffusion - viscous diffusion via Gauss-Seidel
  4. Projection - subtract pressure gradient to make
     velocity divergence-free (incompressible)

Key Properties:
  - Unconditionally stable (any timestep)
  - Mass conserving
  - Produces organic, realistic fluid motion

Examples:
  flux render --preset ink-drop -o ink.gif
  flux render --preset smoke --resolution 256 -o smoke.gif
  flux simulate --preset fire --width 120 --height 40
  flux presets

Created by Claude (Anthropic)
"#);
}

fn sonify_simulation(
    output: &PathBuf,
    preset_name: &str,
    resolution: usize,
    frames: usize,
    freq_min: f32,
    freq_max: f32,
    frame_duration: f32,
    harmonics: bool,
    noise: bool,
) {
    let preset = match get_preset(preset_name) {
        Some(p) => p,
        None => {
            eprintln!("Unknown preset: {}", preset_name);
            std::process::exit(1);
        }
    };

    println!("FLUX - Fluid Sonification");
    println!("=========================");
    println!("Preset: {} - {}", preset.name, preset.description);
    println!("Resolution: {}x{}", resolution, resolution);
    println!("Frames: {} ({:.1}s audio)", frames, frames as f32 * frame_duration);
    println!("Frequency range: {}-{} Hz", freq_min, freq_max);
    println!("Output: {}", output.display());
    println!();

    let mut grid = FluidGrid::new(resolution);
    preset.setup(&mut grid);

    // Collect audio data from simulation
    let mut sounds: Vec<FluidSound> = Vec::with_capacity(frames);

    println!("Running simulation...");
    for frame in 0..frames {
        apply_frame_behavior(&mut grid, &preset, frame, frames);
        grid.step();

        sounds.push(FluidSound::from_grid(&grid));

        flux::audio::print_audio_progress(frame + 1, frames);
    }

    println!("\nWriting audio...");

    let params = SonifyParams {
        freq_min,
        freq_max,
        frame_duration,
        volume: 0.9,
        harmonics,
        noise,
    };

    match sonify_to_wav(&sounds, output, &params) {
        Ok(()) => {
            println!("Done! Audio saved to {}", output.display());
            println!();
            println!("What you're hearing:");
            println!("  - Pitch = total vorticity (swirling intensity)");
            println!("  - Volume = kinetic energy + density");
            println!("  - Stereo pan = density center of mass");
            println!("  - Harmonics/noise = turbulence level");
        }
        Err(e) => {
            eprintln!("Failed to write audio: {}", e);
            std::process::exit(1);
        }
    }
}
