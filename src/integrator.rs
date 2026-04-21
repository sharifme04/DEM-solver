use crate::particle::Particle;

/// Velocity Verlet integrator for a single particle.
///
/// Step:
///   v(t + δt/2) = v(t) + (f/m) δt/2
///   r(t + δt)   = r(t) + v(t + δt/2) δt
///   [recompute forces]
///   v(t + δt)   = v(t + δt/2) + (f/m) δt/2
///
/// For efficiency we do the full update in two halves around force computation.
pub fn half_kick(p: &mut Particle, dt: f64) {
    let inv_m = 1.0 / p.mass;
    p.vx += p.fx * inv_m * 0.5 * dt;
    p.vy += p.fy * inv_m * 0.5 * dt;
}

pub fn drift(p: &mut Particle, dt: f64) {
    p.x += p.vx * dt;
    p.y += p.vy * dt;
}

/// Highest active particle y-coordinate (tracks `find_highest` from PFC2D).
pub fn highest_y(particles: &[Particle]) -> f64 {
    particles.iter()
        .filter(|p| p.active)
        .map(|p| p.y + p.radius)
        .fold(f64::NEG_INFINITY, f64::max)
}

/// Kinetic energy of all active particles.
pub fn kinetic_energy(particles: &[Particle]) -> f64 {
    particles.iter()
        .filter(|p| p.active)
        .map(|p| 0.5 * p.mass * (p.vx*p.vx + p.vy*p.vy))
        .sum()
}
