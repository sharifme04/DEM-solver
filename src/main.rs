mod config;
mod particle;
mod wall;
mod init;
mod cell_list;
mod contact;
mod integrator;

use std::io::Write;
use config::Config;
use contact::{apply_gravity, particle_particle, particle_wall};
use integrator::{drift, half_kick, highest_y, kinetic_energy};
use cell_list::CellList;

fn main() {
    println!("=== DEM Silo — with friction (mu=0.5) ===");
    run_silo(true,  "output_dem_friction.csv");

    println!("\n=== DEM Silo — frictionless ===");
    run_silo(false, "output_dem_frictionless.csv");
}

fn run_silo(with_friction: bool, out_file: &str) {
    let cfg = Config::new(with_friction);
    let mut particles = init::generate_particles(&cfg, 1234);
    let mut walls     = init::build_silo(&cfg);

    let n = particles.len();
    let mut cl = CellList::new(cfg.silo_width, cfg.silo_height, cfg.r_max, n);

    // Initial force computation
    let xs: Vec<f64> = particles.iter().map(|p| p.x).collect();
    let ys: Vec<f64> = particles.iter().map(|p| p.y).collect();
    cl.build(&xs, &ys);

    let mut f = std::fs::File::create(out_file).unwrap();
    writeln!(f, "step,time,F_max,highest_y,KE").unwrap();

    let mut wall_deleted = false;

    for step in 0..cfg.n_steps {
        let t = step as f64 * cfg.dt;

        // ─ ① Half-kick (v += f/m · dt/2) ─────────────────────────────────
        for p in particles.iter_mut() { half_kick(p, cfg.dt); }

        // ─ ② Drift (r += v · dt) ─────────────────────────────────────────
        for p in particles.iter_mut() { drift(p, cfg.dt); }

        // ─ Move walls ────────────────────────────────────────────────────
        for w in walls.iter_mut() { w.step(cfg.dt); }

        // ─ Check wall-deletion trigger (PFC2D del_walls logic) ───────────
        if !wall_deleted {
            let hy = highest_y(&particles);
            // Top wall has moved to y2 ≈ top.y2; delete when it passes highest particle
            let top_y = walls[3].y1;  // top wall current y
            if top_y < hy {
                walls[3].active = false;
                walls[3].yvel = 0.0;
                wall_deleted = true;
                println!("  step {:6}  t={:.4}s  Top wall deleted (highest_y={:.3}m)", step, t, hy);
            }
        }

        // ─ Reset forces ───────────────────────────────────────────────────
        for p in particles.iter_mut() { p.reset_forces(); }

        // ─ Gravity ────────────────────────────────────────────────────────
        apply_gravity(&mut particles, cfg.g);

        // ─ Rebuild cell list ──────────────────────────────────────────────
        let xs: Vec<f64> = particles.iter().map(|p| p.x).collect();
        let ys: Vec<f64> = particles.iter().map(|p| p.y).collect();
        cl.build(&xs, &ys);

        // ─ Particle–particle contacts ─────────────────────────────────────
        let pairs = cl.candidate_pairs(&xs, &ys);
        let mut f_max = 0.0_f64;
        for (i, j) in pairs {
            let fm = particle_particle(i, j, &mut particles, &cfg);
            if fm > f_max { f_max = fm; }
        }

        // ─ Particle–wall contacts ─────────────────────────────────────────
        for wi in 0..walls.len() {
            if !walls[wi].active { continue; }
            let wall = walls[wi].clone();
            for pi in 0..n {
                let fm = particle_wall(pi, &mut particles, &wall, &cfg);
                if fm > f_max { f_max = fm; }
            }
        }

        // ─ ③ Second half-kick ─────────────────────────────────────────────
        for p in particles.iter_mut() { half_kick(p, cfg.dt); }

        // ─ Output ─────────────────────────────────────────────────────────
        if step % cfg.out_every == 0 {
            let hy  = highest_y(&particles);
            let ke  = kinetic_energy(&particles);
            writeln!(f, "{},{:.6},{:.4},{:.4},{:.4}", step, t, f_max, hy, ke).unwrap();
            if step % (cfg.out_every * 10) == 0 {
                println!("  step {:6}  t={:.3}s  F_max={:.1}N  highest_y={:.3}m  KE={:.3}J",
                         step, t, f_max, hy, ke);
            }
        }
    }

    println!("  Output -> {}", out_file);
}
