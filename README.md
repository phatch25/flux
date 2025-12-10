# FLUX - Real-time Fluid Dynamics Simulator

A Rust implementation of 2D incompressible fluid simulation using the Navier-Stokes equations. Watch ink bloom in water, smoke curl through air, and vortices dance.

![Ink Drop](https://img.shields.io/badge/preset-ink--drop-blue)
![Smoke](https://img.shields.io/badge/preset-smoke-gray)
![Fire](https://img.shields.io/badge/preset-fire-orange)

## Quick Start

```bash
# Build
cargo build --release

# Render a fluid simulation to GIF
./target/release/flux render --preset ink-drop -o ink.gif

# Watch live in terminal (Ctrl+C to stop)
./target/release/flux simulate --preset smoke

# See all presets
./target/release/flux presets
```

## The Physics

### The Navier-Stokes Equations

FLUX simulates **incompressible fluid flow** governed by the Navier-Stokes equations, one of the seven Millennium Prize Problems in mathematics (still unsolved for general 3D case!):

```
∂u/∂t = -(u·∇)u + ν∇²u - (1/ρ)∇p + f
```

Breaking this down:

| Term | Meaning |
|------|---------|
| `∂u/∂t` | Change in velocity over time |
| `-(u·∇)u` | **Advection** - fluid carries itself along |
| `ν∇²u` | **Diffusion** - viscosity smooths velocity |
| `-(1/ρ)∇p` | **Pressure** - pushes fluid from high to low pressure |
| `f` | **External forces** - gravity, user input, etc. |

Plus the **incompressibility constraint**:

```
∇·u = 0
```

This says the fluid has zero divergence - nothing compresses or expands. What flows in must flow out.

### Why It's Beautiful

These equations produce the organic, swirling motion we see in real fluids because:

1. **Advection** creates the sweeping, carrying motion
2. **Diffusion** prevents sharp discontinuities
3. **Pressure** enforces incompressibility, creating the characteristic "push-back"
4. **Vorticity** (curl of velocity) tends to persist, creating those hypnotic swirls

## The Algorithm

FLUX implements **Jos Stam's "Stable Fluids"** method from SIGGRAPH 1999. This was revolutionary because previous methods were *conditionally stable* - use too large a timestep and your simulation explodes. Stam's method is **unconditionally stable** for any timestep.

### The Four Steps

Each simulation frame:

```
1. ADD FORCES      → Apply external forces (gravity, user input)
2. ADVECT          → Move quantities through velocity field
3. DIFFUSE         → Apply viscous diffusion
4. PROJECT         → Enforce incompressibility (∇·u = 0)
```

### Step 1: Add Forces

Simply add velocity or density at source points:

```rust
grid.add_velocity(x, y, force_x, force_y);
grid.add_density(x, y, amount);
```

### Step 2: Advection (The Magic)

The key insight: instead of pushing particles forward (unstable), **trace backwards** from each grid cell and interpolate.

```
For each cell (i, j):
    1. Where would a particle at (i,j) have come FROM?
    2. Trace backwards: pos = (i,j) - dt * velocity(i,j)
    3. Interpolate the value at that source position
    4. That's your new value at (i,j)
```

This "semi-Lagrangian" approach is unconditionally stable because you're always interpolating between existing values - you can never create values larger than what already exists.

```rust
// Trace particle backwards
let x = i as f32 - dt * velocity_x[idx];
let y = j as f32 - dt * velocity_y[idx];

// Bilinear interpolation at source
let i0 = x.floor() as usize;
let j0 = y.floor() as usize;
let s = x - i0 as f32;
let t = y - j0 as f32;

new_value[idx] = (1-s)*(1-t)*old[i0,j0] + s*(1-t)*old[i0+1,j0]
               + (1-s)*t*old[i0,j0+1]   + s*t*old[i0+1,j0+1];
```

### Step 3: Diffusion

Viscosity causes velocity to spread out. We solve:

```
∂u/∂t = ν∇²u
```

Using an implicit method (Gauss-Seidel iteration):

```rust
// Iteratively solve: (I - ν·dt·∇²)u_new = u_old
for _ in 0..20 {  // 20 iterations usually enough
    for each cell (i,j) {
        u[i,j] = (u_old[i,j] + a*(u[i-1,j] + u[i+1,j] + u[i,j-1] + u[i,j+1])) / (1 + 4*a);
    }
}
```

### Step 4: Projection (Incompressibility)

This is where the "fluid" behavior comes from. We enforce ∇·u = 0 by:

1. **Compute divergence**: How much is flowing in/out of each cell?
2. **Solve for pressure**: Find pressure field that would fix the divergence
3. **Subtract gradient**: Remove the "compressible" part of velocity

```rust
// 1. Compute divergence
div[i,j] = (u[i+1,j] - u[i-1,j] + v[i,j+1] - v[i,j-1]) / 2

// 2. Solve Poisson equation: ∇²p = div
// (using Gauss-Seidel again)

// 3. Subtract pressure gradient
u[i,j] -= (p[i+1,j] - p[i-1,j]) / 2
v[i,j] -= (p[i,j+1] - p[i,j-1]) / 2
```

After projection, the velocity field is **divergence-free** - mass is conserved!

### Vorticity Confinement

Real fluids have small-scale turbulence that numerical diffusion tends to kill. **Vorticity confinement** adds it back:

1. Compute vorticity (curl): `ω = ∂v/∂x - ∂u/∂y`
2. Find gradient of vorticity magnitude
3. Add force perpendicular to gradient, proportional to vorticity

This re-injects energy into swirls, keeping them alive longer.

## Code Architecture

```
src/
├── main.rs      # CLI interface (clap)
├── lib.rs       # Public API
├── fluid.rs     # Core simulation (FluidGrid, step(), advect, diffuse, project)
├── color.rs     # Color gradients for visualization
├── export.rs    # PNG/GIF rendering
├── ascii.rs     # Terminal visualization
└── presets.rs   # Preset scenarios (ink-drop, smoke, fire, etc.)
```

### Key Data Structures

```rust
pub struct FluidGrid {
    size: usize,           // Grid dimensions (NxN)
    dt: f32,               // Timestep
    viscosity: f32,        // Kinematic viscosity
    diffusion: f32,        // Density diffusion rate

    u: Vec<f32>,           // Velocity X component
    v: Vec<f32>,           // Velocity Y component
    u_prev: Vec<f32>,      // Previous velocity (for advection)
    v_prev: Vec<f32>,

    density: Vec<f32>,     // Dye/smoke density (for visualization)
    density_prev: Vec<f32>,
}
```

### The Main Loop

```rust
pub fn step(&mut self) {
    // Velocity step
    swap(u, u_prev); swap(v, v_prev);
    diffuse(u, u_prev, viscosity);
    diffuse(v, v_prev, viscosity);
    project(u, v);  // Make divergence-free

    swap(u, u_prev); swap(v, v_prev);
    advect(u, u_prev, u_prev, v_prev);
    advect(v, v_prev, u_prev, v_prev);
    project(u, v);  // Make divergence-free again

    // Density step
    swap(density, density_prev);
    diffuse(density, density_prev, diffusion);
    swap(density, density_prev);
    advect(density, density_prev, u, v);
}
```

## CLI Reference

### Render to GIF

```bash
flux render [OPTIONS]

Options:
  -o, --output <FILE>       Output file [default: fluid.gif]
  -p, --preset <NAME>       Preset: ink-drop, smoke, vortex, fire, ocean
  -r, --resolution <N>      Grid size [default: 128]
  -f, --frames <N>          Number of frames [default: 200]
  -s, --scale <N>           Output scale multiplier [default: 4]
  --fps <N>                 Frames per second [default: 30]
  -m, --mode <MODE>         Visualization: density, velocity, vorticity
  -c, --colormap <NAME>     Color scheme: ink, smoke, fire, plasma, rainbow, ocean
  --viscosity <F>           Custom viscosity
  --diffusion <F>           Custom diffusion rate
```

### Live ASCII Simulation

```bash
flux simulate [OPTIONS]

Options:
  -p, --preset <NAME>       Preset to use [default: smoke]
  -r, --resolution <N>      Grid size [default: 64]
  -w, --width <N>           Terminal width [default: 80]
  -h, --height <N>          Terminal height [default: 40]
  -d, --delay <MS>          Frame delay in ms [default: 50]
  -f, --frames <N>          Number of frames, 0 for infinite [default: 0]
```

## Presets

| Preset | Description | Best For |
|--------|-------------|----------|
| `ink-drop` | Ink blooming in still water | Beautiful organic spreading |
| `smoke` | Rising smoke plume with turbulence | Continuous upward flow |
| `vortex` | Two counter-rotating vortices | Watching vortex dynamics |
| `fire` | Flickering flames | Chaotic, energetic motion |
| `ocean` | Swirling ocean currents | Calm, flowing patterns |

## Color Maps

| Name | Description |
|------|-------------|
| `ink` | Dark blue to cyan to white (default for ink-drop) |
| `smoke` | Black to gray to white |
| `fire` | Black to red to yellow to white |
| `plasma` | Purple to pink to cyan |
| `rainbow` | Full spectrum velocity visualization |
| `ocean` | Deep blue to light cyan |
| `vorticity` | Blue (negative) to red (positive) for curl |

## Examples

```bash
# High-res ink drop
flux render -p ink-drop -r 256 -f 300 -o ink_hd.gif

# Smoke with fire colors
flux render -p smoke -c fire -o fire_smoke.gif

# Vorticity visualization
flux render -p vortex -m vorticity -c vorticity -o swirls.gif

# Low viscosity (more turbulent)
flux render -p smoke --viscosity 0.00001 -o turbulent.gif

# High viscosity (more viscous, like honey)
flux render -p ink-drop --viscosity 0.001 -o honey.gif
```

## Further Reading

### Papers
- **Jos Stam, "Stable Fluids" (SIGGRAPH 1999)** - The foundational paper
- **Jos Stam, "Real-Time Fluid Dynamics for Games" (GDC 2003)** - Accessible tutorial

### Books
- **"Fluid Simulation for Computer Graphics" by Robert Bridson** - The definitive reference
- **"The Art of Fluid Animation" by Jos Stam** - From the creator himself

### Online Resources
- [Mike Ash's Fluid Simulation Tutorial](https://mikeash.com/pyblog/fluid-simulation-for-dummies.html)
- [Philip Rideout's Visual Introduction](https://prideout.net/blog/old/blog/index.html@p=58.html)

## The Millennium Prize Problem

The Navier-Stokes existence and smoothness problem is one of seven Millennium Prize Problems (worth $1 million). The question: do smooth solutions always exist for 3D Navier-Stokes, or can singularities form?

In 2D (what FLUX simulates), we know solutions are always smooth. In 3D, it remains unsolved. If you figure it out, let me know!

## License

MIT

---

*Built with curiosity about the mathematics of flowing water.*
