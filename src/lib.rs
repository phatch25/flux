//! FLUX - Real-time Fluid Dynamics Simulator
//!
//! A 2D fluid dynamics simulator implementing the Navier-Stokes equations
//! using Jos Stam's Stable Fluids method.
//!
//! # Features
//! - Semi-Lagrangian advection (unconditionally stable)
//! - Gauss-Seidel diffusion solver
//! - Pressure projection for incompressibility
//! - Vorticity confinement for enhanced swirling
//! - Multiple visualization modes and color maps
//! - PNG/GIF export and ASCII rendering
//! - Audio sonification of fluid dynamics

pub mod ascii;
pub mod audio;
pub mod color;
pub mod export;
pub mod fluid;
pub mod presets;

pub use ascii::{render_ascii, render_ascii_color};
pub use audio::{sonify_to_wav, FluidSound, SonifyParams};
pub use color::{Color, ColorMap, Gradient};
pub use export::{render_frame, save_png, ExportError, GifExporter, VisMode};
pub use fluid::FluidGrid;
pub use presets::{apply_frame_behavior, get_preset, list_presets, Preset};
