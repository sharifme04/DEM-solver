use crate::config::Config;
use crate::particle::Particle;
use crate::wall::Wall;

/// Apply spring-dashpot normal contact + Coulomb friction between two particles.
///
/// Contact model (matching PFC2D spring-dashpot, 2D):
///   overlap δ = r_i + r_j − |r_ij|
///   if δ > 0:
///     F_n = k_n · δ − c_n · v_rel_n    (normal: compression positive)
///     F_t = k_s · δ_s                   (tangential spring; sliding if |F_t| > μ·F_n)
///
/// This implementation uses an incremental tangential spring (standard DEM approach).
pub fn particle_particle(
    i: usize, j: usize,
    particles: &mut Vec<Particle>,
    cfg: &Config,
) -> f64   // returns contact force magnitude (for F_max tracking)
{
    let pi = particles[i].clone();
    let pj = particles[j].clone();

    if !pi.active || !pj.active { return 0.0; }

    let dx = pi.x - pj.x;
    let dy = pi.y - pj.y;
    let dist = (dx*dx + dy*dy).sqrt();
    let overlap = pi.radius + pj.radius - dist;

    if overlap <= 0.0 { return 0.0; }

    // Unit normal (i → j direction is compression direction)
    let nx = dx / dist;
    let ny = dy / dist;

    // Relative velocity at contact
    let dvx = pi.vx - pj.vx;
    let dvy = pi.vy - pj.vy;
    let vn  = dvx * nx + dvy * ny;     // normal component (positive = separating)

    // Normal force (repulsive: pushes i away from j)
    let fn_mag = (cfg.kn * overlap - cfg.damping * vn).max(0.0);
    let fnx = fn_mag * nx;
    let fny = fn_mag * ny;

    // Tangential relative velocity
    let vtx = dvx - vn * nx;
    let vty = dvy - vn * ny;
    let vt_mag = (vtx*vtx + vty*vty).sqrt();

    // Coulomb friction: f_t = min(μ·f_n, k_s·v_t·dt) — simplified kinetic friction
    let ft_max = cfg.friction * fn_mag;
    let ft_mag = (cfg.ks * vt_mag * cfg.dt).min(ft_max);
    let (ftx, fty) = if vt_mag > 1e-12 {
        (-ft_mag * vtx / vt_mag, -ft_mag * vty / vt_mag)
    } else {
        (0.0, 0.0)
    };

    particles[i].fx += fnx + ftx;
    particles[i].fy += fny + fty;
    particles[j].fx -= fnx + ftx;
    particles[j].fy -= fny + fty;

    fn_mag
}

/// Apply spring-dashpot contact between a particle and a wall.
pub fn particle_wall(
    idx: usize,
    particles: &mut Vec<Particle>,
    wall: &Wall,
    cfg: &Config,
) -> f64
{
    let p = &particles[idx];
    if !p.active || !wall.active { return 0.0; }

    let dist = wall.signed_distance(p.x, p.y);
    let overlap = p.radius - dist;

    if overlap <= 0.0 { return 0.0; }

    // Wall normal points inward
    let nx = wall.nx;
    let ny = wall.ny;

    // Relative velocity (wall moves with yvel)
    let dvx = p.vx;
    let dvy = p.vy - wall.yvel;
    let vn  = dvx * nx + dvy * ny;

    let fn_mag = (cfg.kn * overlap - cfg.damping * vn).max(0.0);
    let fnx = fn_mag * nx;
    let fny = fn_mag * ny;

    // Tangential
    let vtx = dvx - vn * nx;
    let vty = dvy - vn * ny;
    let vt_mag = (vtx*vtx + vty*vty).sqrt();
    let ft_max = cfg.friction * fn_mag;
    let ft_mag = (cfg.ks * vt_mag * cfg.dt).min(ft_max);
    let (ftx, fty) = if vt_mag > 1e-12 {
        (-ft_mag * vtx / vt_mag, -ft_mag * vty / vt_mag)
    } else {
        (0.0, 0.0)
    };

    particles[idx].fx += fnx + ftx;
    particles[idx].fy += fny + fty;

    fn_mag
}

/// Apply gravity to all active particles.
pub fn apply_gravity(particles: &mut Vec<Particle>, g: f64) {
    for p in particles.iter_mut() {
        if p.active {
            p.fy -= p.mass * g;
        }
    }
}
