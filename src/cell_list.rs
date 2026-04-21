/// 2D cell list for O(N) particle–particle collision detection.
pub struct CellList {
    pub nc_x: usize,
    pub nc_y: usize,
    pub cell_w: f64,
    pub cell_h: f64,
    pub domain_w: f64,
    pub domain_h: f64,
    pub heads: Vec<i32>,
    pub next: Vec<i32>,
}

impl CellList {
    pub fn new(domain_w: f64, domain_h: f64, r_max: f64, n: usize) -> Self {
        let cell_size = 2.0 * r_max;
        let nc_x = ((domain_w / cell_size).floor() as usize).max(1);
        let nc_y = ((domain_h / cell_size).floor() as usize).max(1);
        CellList {
            nc_x, nc_y,
            cell_w: domain_w / nc_x as f64,
            cell_h: domain_h / nc_y as f64,
            domain_w, domain_h,
            heads: vec![-1_i32; nc_x * nc_y],
            next:  vec![-1_i32; n],
        }
    }

    fn cell_of(&self, x: f64, y: f64) -> usize {
        let cx = ((x / self.domain_w) * self.nc_x as f64)
                    .floor().clamp(0.0, self.nc_x as f64 - 1.0) as usize;
        let cy = ((y / self.domain_h) * self.nc_y as f64)
                    .floor().clamp(0.0, self.nc_y as f64 - 1.0) as usize;
        cx + self.nc_x * cy
    }

    pub fn build(&mut self, xs: &[f64], ys: &[f64]) {
        for h in self.heads.iter_mut() { *h = -1; }
        for i in 0..xs.len() {
            let c = self.cell_of(xs[i], ys[i]);
            self.next[i] = self.heads[c];
            self.heads[c] = i as i32;
        }
    }

    /// Iterate over all unique pairs (i < j) that might be in contact.
    /// Checks 3×3 neighbourhood of each cell.
    pub fn candidate_pairs(&self, xs: &[f64], ys: &[f64]) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();
        for cy in 0..self.nc_y {
            for cx in 0..self.nc_x {
                let ci = cx + self.nc_x * cy;
                let mut i = self.heads[ci];
                while i >= 0 {
                    let iu = i as usize;
                    // Check 3×3 neighbourhood
                    for dy in 0i32..=1 {
                        for dx in -1i32..=1 {
                            if dy == 0 && dx < 0 { continue; }  // half-shell
                            if dy == 0 && dx == 0 {
                                // Same cell — only pairs with j > i
                                let mut j = self.heads[ci];
                                while j >= 0 {
                                    let ju = j as usize;
                                    if ju > iu { pairs.push((iu, ju)); }
                                    j = self.next[ju];
                                }
                                continue;
                            }
                            let nx = cx as i32 + dx;
                            let ny = cy as i32 + dy;
                            if nx < 0 || nx >= self.nc_x as i32 ||
                               ny < 0 || ny >= self.nc_y as i32 { continue; }
                            let cj = nx as usize + self.nc_x * ny as usize;
                            let mut j = self.heads[cj];
                            while j >= 0 {
                                let ju = j as usize;
                                pairs.push((iu, ju));
                                j = self.next[ju];
                            }
                        }
                    }
                    i = self.next[iu];
                }
            }
        }
        pairs
    }
}
