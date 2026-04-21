use rand::SeedableRng;
use rand_distr::{Distribution, Uniform};

use crate::config::Config;
use crate::particle::Particle;
use crate::wall::Wall;

/// Generate particles randomly packed in the silo (no overlaps).
/// Uses rejection sampling with max attempts per particle.
pub fn generate_particles(cfg: &Config, seed: u64) -> Vec<Particle> {
    let r_uni  = Uniform::new(cfg.r_min, cfg.r_max);
    let mut rng = rand::rngs::SmallRng::seed_from_u64(seed);

    let margin = cfg.r_max;
    let x_lo = margin;
    let x_hi = cfg.silo_width - margin;
    let y_lo = margin;
    let y_hi = cfg.silo_height * 0.6;   // fill lower 60% initially

    let x_uni = Uniform::new(x_lo, x_hi);
    let y_uni = Uniform::new(y_lo, y_hi);

    let mut particles: Vec<Particle> = Vec::with_capacity(cfg.n_particles);

    let mut placed = 0;
    let mut attempts = 0;
    let max_attempts = cfg.n_particles * 10_000;

    while placed < cfg.n_particles && attempts < max_attempts {
        attempts += 1;
        let r = r_uni.sample(&mut rng);
        let x = x_uni.sample(&mut rng);
        let y = y_uni.sample(&mut rng);

        // Check overlap with existing particles
        let overlap = particles.iter().any(|p| {
            let dx = x - p.x;
            let dy = y - p.y;
            (dx*dx + dy*dy).sqrt() < r + p.radius + 1e-4
        });

        if !overlap {
            particles.push(Particle::new(x, y, r, cfg.density));
            placed += 1;
        }
    }

    if placed < cfg.n_particles {
        eprintln!("Warning: only placed {}/{} particles", placed, cfg.n_particles);
    }

    particles
}

/// Build the silo walls.
///
/// Silo layout (matches PFC2D exercise geometry):
///   - Left wall:   x=0, y=0 → y=silo_height
///   - Right wall:  x=W, y=0 → y=silo_height
///   - Bottom wall: y=0, x=0 → x=W  (static floor)
///   - Top wall:    y=H, x=0 → x=W  (moves downward → drives flow)
pub fn build_silo(cfg: &Config) -> Vec<Wall> {
    let w = cfg.silo_width;
    let h = cfg.silo_height;

    let mut walls = Vec::new();

    // Left wall — inward normal points right (+x)
    let mut left = Wall::new(0.0, 0.0, 0.0, h, 1.0);
    left.nx =  1.0; left.ny = 0.0;
    walls.push(left);

    // Right wall — inward normal points left (−x)
    let mut right = Wall::new(w, 0.0, w, h, -1.0);
    right.nx = -1.0; right.ny = 0.0;
    walls.push(right);

    // Bottom wall — inward normal points up (+y)
    let mut bottom = Wall::new(0.0, 0.0, w, 0.0, 1.0);
    bottom.nx = 0.0; bottom.ny = 1.0;
    walls.push(bottom);

    // Top wall — inward normal points down (−y), moves downward
    let mut top = Wall::new(0.0, h, w, h, -1.0);
    top.nx = 0.0; top.ny = -1.0;
    top.yvel = -cfg.wall_yvel;   // moves down
    walls.push(top);

    walls
}
