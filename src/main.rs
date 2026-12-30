struct Bird {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
}

impl Bird {
    fn show(&self, tick: i32) {
        println!(
            "tick {}: x={} y={} vx={} vy={}",
            tick, self.x, self.y, self.vx, self.vy
        )
    }
    fn step(&mut self, gravity: f64) {
        self.vy -= gravity;
        self.x += self.vx;
        self.y += self.vy;
    }
}
fn main() {
    let mut b = Bird {
        x: 0.0,
        y: 0.0,
        vx: 4.0,
        vy: 6.0,
    };
    for tick in 1..=4 {
        b.step(2.0);
        b.show(tick);
    }
}
