//! Core fluid dynamics simulation using Jos Stam's Stable Fluids method.
//!
//! Implements the incompressible Navier-Stokes equations:
//! ∂u/∂t = -(u·∇)u + ν∇²u - ∇p + f
//! ∇·u = 0

/// A 2D fluid simulation grid
pub struct FluidGrid {
    /// Grid size (width and height, must be square)
    pub size: usize,
    /// Timestep
    pub dt: f32,
    /// Viscosity (kinematic)
    pub viscosity: f32,
    /// Diffusion rate for density
    pub diffusion: f32,

    /// Horizontal velocity component
    pub u: Vec<f32>,
    /// Vertical velocity component
    pub v: Vec<f32>,
    /// Previous horizontal velocity (for advection)
    u_prev: Vec<f32>,
    /// Previous vertical velocity
    v_prev: Vec<f32>,

    /// Density field (for visualization - like dye in water)
    pub density: Vec<f32>,
    /// Previous density
    density_prev: Vec<f32>,
}

impl FluidGrid {
    /// Create a new fluid grid with given size
    pub fn new(size: usize) -> Self {
        let n = size * size;
        Self {
            size,
            dt: 0.1,
            viscosity: 0.0001,
            diffusion: 0.00001,
            u: vec![0.0; n],
            v: vec![0.0; n],
            u_prev: vec![0.0; n],
            v_prev: vec![0.0; n],
            density: vec![0.0; n],
            density_prev: vec![0.0; n],
        }
    }

    /// Create with custom parameters
    pub fn with_params(size: usize, viscosity: f32, diffusion: f32, dt: f32) -> Self {
        let mut grid = Self::new(size);
        grid.viscosity = viscosity;
        grid.diffusion = diffusion;
        grid.dt = dt;
        grid
    }

    /// Index into the grid
    #[inline]
    pub fn ix(&self, x: usize, y: usize) -> usize {
        x.min(self.size - 1) + y.min(self.size - 1) * self.size
    }

    /// Add density at a point (like adding dye)
    pub fn add_density(&mut self, x: usize, y: usize, amount: f32) {
        let idx = self.ix(x, y);
        self.density[idx] += amount;
    }

    /// Add velocity at a point (like stirring)
    pub fn add_velocity(&mut self, x: usize, y: usize, vx: f32, vy: f32) {
        let idx = self.ix(x, y);
        self.u[idx] += vx;
        self.v[idx] += vy;
    }

    /// Add density in a circular region
    pub fn add_density_circle(&mut self, cx: f32, cy: f32, radius: f32, amount: f32) {
        let r2 = radius * radius;
        for y in 0..self.size {
            for x in 0..self.size {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let d2 = dx * dx + dy * dy;
                if d2 < r2 {
                    let falloff = 1.0 - (d2 / r2).sqrt();
                    let idx = self.ix(x, y);
                    self.density[idx] += amount * falloff;
                }
            }
        }
    }

    /// Add velocity in a circular region
    pub fn add_velocity_circle(&mut self, cx: f32, cy: f32, radius: f32, vx: f32, vy: f32) {
        let r2 = radius * radius;
        for y in 0..self.size {
            for x in 0..self.size {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let d2 = dx * dx + dy * dy;
                if d2 < r2 {
                    let falloff = 1.0 - (d2 / r2).sqrt();
                    let idx = self.ix(x, y);
                    self.u[idx] += vx * falloff;
                    self.v[idx] += vy * falloff;
                }
            }
        }
    }

    /// Step the simulation forward one timestep
    pub fn step(&mut self) {
        let n = self.size;
        let dt = self.dt;
        let visc = self.viscosity;
        let diff = self.diffusion;

        // Velocity step
        std::mem::swap(&mut self.u, &mut self.u_prev);
        std::mem::swap(&mut self.v, &mut self.v_prev);

        diffuse(n, dt, 1, &mut self.u, &self.u_prev, visc);
        diffuse(n, dt, 2, &mut self.v, &self.v_prev, visc);

        project(n, &mut self.u, &mut self.v, &mut self.u_prev, &mut self.v_prev);

        std::mem::swap(&mut self.u, &mut self.u_prev);
        std::mem::swap(&mut self.v, &mut self.v_prev);

        advect(n, dt, 1, &mut self.u, &self.u_prev, &self.u_prev, &self.v_prev);
        advect(n, dt, 2, &mut self.v, &self.v_prev, &self.u_prev, &self.v_prev);

        project(n, &mut self.u, &mut self.v, &mut self.u_prev, &mut self.v_prev);

        // Density step
        std::mem::swap(&mut self.density, &mut self.density_prev);
        diffuse(n, dt, 0, &mut self.density, &self.density_prev, diff);

        std::mem::swap(&mut self.density, &mut self.density_prev);
        advect(n, dt, 0, &mut self.density, &self.density_prev, &self.u, &self.v);
    }

    /// Get velocity magnitude at a point
    pub fn velocity_magnitude(&self, x: usize, y: usize) -> f32 {
        let idx = self.ix(x, y);
        (self.u[idx] * self.u[idx] + self.v[idx] * self.v[idx]).sqrt()
    }

    /// Get vorticity (curl) at a point
    pub fn vorticity(&self, x: usize, y: usize) -> f32 {
        if x == 0 || x >= self.size - 1 || y == 0 || y >= self.size - 1 {
            return 0.0;
        }
        let n = self.size;
        let idx = x + y * n;

        // ω = ∂v/∂x - ∂u/∂y
        let dvdx = (self.v[idx + 1] - self.v[idx - 1]) * 0.5;
        let dudy = (self.u[idx + n] - self.u[idx - n]) * 0.5;

        dvdx - dudy
    }

    /// Apply vorticity confinement to enhance swirling motion
    pub fn apply_vorticity_confinement(&mut self, strength: f32) {
        let n = self.size;
        let mut vort = vec![0.0f32; n * n];

        // Calculate vorticity field
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                vort[x + y * n] = self.vorticity(x, y);
            }
        }

        // Apply confinement force
        for y in 2..n - 2 {
            for x in 2..n - 2 {
                let idx = x + y * n;

                // Gradient of vorticity magnitude
                let dx = (vort[idx + 1].abs() - vort[idx - 1].abs()) * 0.5;
                let dy = (vort[idx + n].abs() - vort[idx - n].abs()) * 0.5;

                let len = (dx * dx + dy * dy).sqrt() + 1e-5;
                let nx = dx / len;
                let ny = dy / len;

                // Force perpendicular to gradient
                self.u[idx] += strength * self.dt * (ny * vort[idx]);
                self.v[idx] -= strength * self.dt * (nx * vort[idx]);
            }
        }
    }

    /// Clear all fields
    pub fn clear(&mut self) {
        self.u.fill(0.0);
        self.v.fill(0.0);
        self.u_prev.fill(0.0);
        self.v_prev.fill(0.0);
        self.density.fill(0.0);
        self.density_prev.fill(0.0);
    }

    /// Decay density over time (prevents buildup)
    pub fn decay_density(&mut self, factor: f32) {
        for d in &mut self.density {
            *d *= factor;
        }
    }
}

// Free functions to avoid borrow checker issues

/// Set boundary conditions
fn set_boundary(n: usize, b: i32, x: &mut [f32]) {
    // Top and bottom boundaries
    for i in 1..n - 1 {
        x[i] = if b == 2 { -x[i + n] } else { x[i + n] };
        x[i + (n - 1) * n] = if b == 2 { -x[i + (n - 2) * n] } else { x[i + (n - 2) * n] };
    }

    // Left and right boundaries
    for j in 1..n - 1 {
        x[j * n] = if b == 1 { -x[1 + j * n] } else { x[1 + j * n] };
        x[(n - 1) + j * n] = if b == 1 { -x[(n - 2) + j * n] } else { x[(n - 2) + j * n] };
    }

    // Corners (average of neighbors)
    x[0] = 0.5 * (x[1] + x[n]);
    x[n - 1] = 0.5 * (x[n - 2] + x[2 * n - 1]);
    x[(n - 1) * n] = 0.5 * (x[(n - 2) * n] + x[(n - 1) * n + 1]);
    x[n * n - 1] = 0.5 * (x[n * n - 2] + x[(n - 1) * n - 1]);
}

/// Gauss-Seidel linear solver
fn linear_solve(n: usize, b: i32, x: &mut [f32], x0: &[f32], a: f32, c: f32) {
    let c_recip = 1.0 / c;

    for _ in 0..20 {
        for j in 1..n - 1 {
            for i in 1..n - 1 {
                let idx = i + j * n;
                x[idx] = (x0[idx] + a * (x[idx - 1] + x[idx + 1] + x[idx - n] + x[idx + n]))
                    * c_recip;
            }
        }
        set_boundary(n, b, x);
    }
}

/// Diffuse a field using Gauss-Seidel relaxation
fn diffuse(n: usize, dt: f32, b: i32, x: &mut [f32], x0: &[f32], diff: f32) {
    let a = dt * diff * (n as f32 - 2.0) * (n as f32 - 2.0);
    linear_solve(n, b, x, x0, a, 1.0 + 6.0 * a);
}

/// Semi-Lagrangian advection - unconditionally stable
fn advect(n: usize, dt: f32, b: i32, d: &mut [f32], d0: &[f32], u: &[f32], v: &[f32]) {
    let dt0 = dt * (n as f32 - 2.0);

    for j in 1..n - 1 {
        for i in 1..n - 1 {
            let idx = i + j * n;

            // Trace particle backwards
            let mut x = i as f32 - dt0 * u[idx];
            let mut y = j as f32 - dt0 * v[idx];

            // Clamp to grid
            x = x.clamp(0.5, n as f32 - 1.5);
            y = y.clamp(0.5, n as f32 - 1.5);

            // Bilinear interpolation
            let i0 = x.floor() as usize;
            let i1 = i0 + 1;
            let j0 = y.floor() as usize;
            let j1 = j0 + 1;

            let s1 = x - i0 as f32;
            let s0 = 1.0 - s1;
            let t1 = y - j0 as f32;
            let t0 = 1.0 - t1;

            d[idx] = s0 * (t0 * d0[i0 + j0 * n] + t1 * d0[i0 + j1 * n])
                + s1 * (t0 * d0[i1 + j0 * n] + t1 * d0[i1 + j1 * n]);
        }
    }
    set_boundary(n, b, d);
}

/// Project velocity to be divergence-free (incompressibility)
fn project(n: usize, u: &mut [f32], v: &mut [f32], p: &mut [f32], div: &mut [f32]) {
    let h = 1.0 / (n as f32 - 2.0);

    // Calculate divergence
    for j in 1..n - 1 {
        for i in 1..n - 1 {
            let idx = i + j * n;
            div[idx] = -0.5 * h * (u[idx + 1] - u[idx - 1] + v[idx + n] - v[idx - n]);
            p[idx] = 0.0;
        }
    }
    set_boundary(n, 0, div);
    set_boundary(n, 0, p);

    // Solve for pressure
    linear_solve(n, 0, p, div, 1.0, 6.0);

    // Subtract pressure gradient
    for j in 1..n - 1 {
        for i in 1..n - 1 {
            let idx = i + j * n;
            u[idx] -= 0.5 * (p[idx + 1] - p[idx - 1]) / h;
            v[idx] -= 0.5 * (p[idx + n] - p[idx - n]) / h;
        }
    }
    set_boundary(n, 1, u);
    set_boundary(n, 2, v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_creation() {
        let grid = FluidGrid::new(64);
        assert_eq!(grid.size, 64);
        assert_eq!(grid.u.len(), 64 * 64);
    }

    #[test]
    fn test_add_density() {
        let mut grid = FluidGrid::new(64);
        grid.add_density(32, 32, 100.0);
        assert!(grid.density[grid.ix(32, 32)] > 0.0);
    }

    #[test]
    fn test_simulation_step() {
        let mut grid = FluidGrid::new(32);
        grid.add_density(16, 16, 100.0);
        grid.add_velocity(16, 16, 10.0, 10.0);

        // Should not panic
        for _ in 0..10 {
            grid.step();
        }

        // Density should have spread
        assert!(grid.density[grid.ix(16, 16)] < 100.0);
    }
}
