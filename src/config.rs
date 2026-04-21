/// Simulation parameters — SI units throughout.
#[derive(Clone, Debug)]
pub struct Config {
    // Contact model
    pub kn: f64,           // normal stiffness [N/m]
    pub ks: f64,           // tangential stiffness [N/m]
    pub damping: f64,      // normal damping coefficient [N·s/m]
    pub friction: f64,     // Coulomb friction coefficient μ

    // Gravity
    pub g: f64,            // gravitational acceleration [m/s²]

    // Time integration
    pub dt: f64,           // time step [s]
    pub n_steps: usize,

    // Output
    pub out_every: usize,

    // Silo geometry (all meters)
    pub silo_width: f64,
    pub silo_height: f64,
    pub wall_yvel: f64,    // moving wall velocity [m/s]

    // Particle
    pub r_min: f64,
    pub r_max: f64,
    pub density: f64,      // particle density [kg/m³]

    pub n_particles: usize,
}

impl Config {
    pub fn new(with_friction: bool) -> Self {
        Config {
            kn: 1e6,
            ks: 1e6,
            damping: 300.0,
            friction: if with_friction { 0.5 } else { 0.0 },
            g: 9.81,
            dt: 1e-5,
            n_steps: 200_000,
            out_every: 200,
            silo_width: 1.0,
            silo_height: 3.0,
            wall_yvel: 0.05,
            r_min: 0.03,
            r_max: 0.08,
            density: 2700.0,
            n_particles: 200,
        }
    }
}
