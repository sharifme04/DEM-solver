# 2D Discrete Element Method — Silo Simulation

> **TU Bergakademie Freiberg — CMS-DEM Course (PFC2D)**  
> Rust reimplementation of the silo exercise originally solved in PFC2D (Itasca).  
> No PFC2D, no FISH scripting — pure Rust physics.

---

## What This Is

A 2D DEM simulator of disc particles in a silo with a moving top wall.  
Directly reimplements the PFC2D exercises:

- **Exercise 1** — silo geometry, spring-dashpot contact, friction coefficient study
- **Exercise 2** — `F_max` vs time history, `find_highest` particle tracking, `del_walls` trigger

The Rust code produces the same observables as the PFC2D FISH scripts, from scratch.

---

## Physics

### Spring-Dashpot Contact Model (normal)

For two overlapping particles (overlap δ = r_i + r_j − |r_ij| > 0):

```
F_n = k_n · δ − c_n · v_rel_n        (repulsive, damped)
```

- `k_n = 1e6 N/m` — normal stiffness (matches PFC2D default)
- `c_n = 300 N·s/m` — damping coefficient
- Damping dissipates kinetic energy on contact — prevents perpetual bouncing

### Coulomb Friction (tangential)

```
F_t = k_s · v_t · δt         (tangential spring increment)
|F_t| ≤ μ · F_n              (Coulomb limit — slides when exceeded)
```

- `μ = 0.5` (with friction) or `μ = 0` (frictionless)
- Frictionless: particles slide freely → faster energy redistribution, different F_max profile

### Gravity

```
F_g = m · g     (downward, g = 9.81 m/s²)
```

### Velocity Verlet Integration

```
v(t + δt/2) = v(t) + (f/m) δt/2        [half-kick]
r(t + δt)   = r(t) + v_half · δt        [drift]
              → recompute forces
v(t + δt)   = v_half + (f_new/m) δt/2   [half-kick]
```

Same integrator as the MD project — Velocity Verlet is the standard for both DEM and MD.

---

## Collision Detection — O(N) Cell List

Naïve O(N²) pair checking is unusable at N=200+. Cell list:

- Divide domain into cells of size `2 × r_max`
- Each particle checks only adjacent 3×3 = 9 cells
- Complexity: O(N) per step

This is the same algorithm as the MD neighbour list — the same analysis was done in the HPC/MD lectures.

---

## Silo Geometry

```
┌──────────────┐  ← Top wall (moves down at v=0.05 m/s)
│   particles  │
│   ░░░░░░░░   │
│  ░░░░░░░░░░  │
│   ░░░░░░░░   │
└──────────────┘  ← Bottom wall (static)
Left wall          Right wall
```

- **Left / Right walls** — fixed vertical walls (inward normals ±x)
- **Bottom wall** — static floor (inward normal +y)
- **Top wall** — moves downward, compresses particles, deleted when it reaches the highest particle (matches `del_walls` FISH function)

---

## Observables

### F_max vs time
Maximum contact force across all contacts at each step.  
Reproduces Exercise 2 force history plot. Shows:
- Load build-up as top wall compresses particles
- Force peak when particles jam
- Decay after wall deletion / rearrangement

### highest_y vs time
Y-coordinate of the topmost particle.  
Reproduces `find_highest` FISH function. Triggers wall deletion when top wall descends past this point.

### KE vs time
Kinetic energy decay from initial compression.  
**With friction:** energy dissipated faster, lower steady-state KE.  
**Without friction:** higher KE oscillations, particles slide more freely.

---

## Project Structure

```
dem-solver/
├── src/
│   ├── main.rs         — two runs: friction vs frictionless, side-by-side comparison
│   ├── config.rs       — all physical parameters (kn, ks, damping, μ, dt, geometry)
│   ├── particle.rs     — 2D disc: (x, y, vx, vy, fx, fy, radius, mass)
│   ├── wall.rs         — rigid wall segment: endpoints, inward normal, yvel
│   ├── init.rs         — random packing (rejection sampling) + silo wall builder
│   ├── cell_list.rs    — O(N) cell list, candidate pair generation
│   ├── contact.rs      — spring-dashpot + Coulomb friction (P-P and P-W)
│   └── integrator.rs   — Velocity Verlet half-kick / drift, observables
├── python/
│   └── plot_results.py — 3-panel: F_max, highest_y, KE (friction vs frictionless)
└── Cargo.toml
```

---

## Results Summary

| Metric | With friction (μ=0.5) | Frictionless (μ=0) |
|---|---|---|
| Peak F_max | ~18 000 N | ~18 000 N |
| Steady-state KE | ~5–10 J | ~20–30 J |
| Particle flow | More ordered, slower | More chaotic, faster |
| F_max fluctuation amplitude | Smaller (energy dissipated) | Larger (more elastic bouncing) |

The friction vs no-friction comparison directly reproduces the two-scenario study from the PFC2D exercise.

---

## Building & Running

```bash
cargo build --release
./target/release/dem-solver
```

Produces `output_dem_friction.csv` and `output_dem_frictionless.csv`.  
Plot with:

```bash
python3 python/plot_results.py
```

---

## Connection to Coursework

| Code component | PFC2D / Course equivalent |
|---|---|
| `contact.rs` — `particle_particle()` | Spring-dashpot: `kn=ks=1e6`, `damp=0.3` (Exercise 1 parameters) |
| `contact.rs` — `particle_wall()` | Ball–wall contact in PFC2D |
| `main.rs` — wall deletion trigger | `del_walls` FISH function |
| `integrator.rs` — `highest_y()` | `find_highest` FISH function |
| `main.rs` — F_max accumulation | `force_monitoring` FISH function |
| `main.rs` — friction vs frictionless | Two-scenario Exercise 2 comparison |
| `cell_list.rs` — O(N) pair detection | Contact detection vs Verlet list analysis |

### Why This Matters Industrially

Itasca PFC costs ~$50k/year. EDEM (Altair) similar. Companies in mining (potash, coal), pharmaceuticals (powder mixing), and civil geomechanics use DEM daily. This project demonstrates you understand what the software is computing — not just how to click buttons in PFC2D.
