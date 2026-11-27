use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Universe {
    width: f32,
    height: f32,
    count: usize,
    // Flat array: [x0, y0, vx0, vy0, x1, y1, vx1, vy1, ...]
    data: Vec<f32>,
}

#[wasm_bindgen]
impl Universe {
    #[wasm_bindgen(constructor)]
    pub fn new(width: f32, height: f32, count: usize) -> Universe {
        let mut data = Vec::with_capacity(count * 4);
        for i in 0..count {
            let f = i as f32;
            // Deterministic spread so we don't need external RNG crates yet
            let x = (f * 13.7) % width;
            let y = (f * 29.3) % (height * 0.5);
            let vx = ((f * 7.1).sin()) * 120.0;
            let vy = ((f * 3.7).cos()) * 120.0;
            data.extend_from_slice(&[x, y, vx, vy]);
        }
        Universe { width, height, count, data }
    }

    pub fn tick(&mut self, dt: f32, gravity: f32, mouse_x: f32, mouse_y: f32, attract: bool) {
        let bounce = 0.85;
        for i in 0..self.count {
            let idx = i * 4;
            let mut x = self.data[idx];
            let mut y = self.data[idx + 1];
            let mut vx = self.data[idx + 2];
            let mut vy = self.data[idx + 3];

            // Apply gravity
            vy += gravity * dt;

            // Optional cursor gravity well
            if attract {
                let dx = mouse_x - x;
                let dy = mouse_y - y;
                let dist_sq = dx * dx + dy * dy + 100.0; // +100 prevents division by zero
                let force = 250_000.0 / dist_sq;
                vx += dx * force * dt;
                vy += dy * force * dt;
            }

            // Integrate position
            x += vx * dt;
            y += vy * dt;

            // Wall collisions
            if x < 0.0 { x = 0.0; vx = -vx * bounce; }
            if x > self.width { x = self.width; vx = -vx * bounce; }
            if y < 0.0 { y = 0.0; vy = -vy * bounce; }
            if y > self.height { y = self.height; vy = -vy * bounce; }

            self.data[idx] = x;
            self.data[idx + 1] = y;
            self.data[idx + 2] = vx;
            self.data[idx + 3] = vy;
        }
    }

    pub fn data_ptr(&self) -> *const f32 {
        self.data.as_ptr()
    }

    pub fn count(&self) -> usize {
        self.count
    }
}


