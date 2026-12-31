// The physics engine. Knows nothing about drawing or the mouse.

pub const RADIUS: f64 = 2.0;
pub const SLING_X: f64 = 20.0;
pub const SLING_Y: f64 = 12.0;

const GRAVITY: f64 = 0.05;
const STEPS: usize = 8; // small steps per frame, keeps stacks calm
const ROUNDS: usize = 10; // times we go over all contacts per small step
const DT: f64 = 1.0 / STEPS as f64;
const FRICTION: f64 = 0.6;
const SLOP: f64 = 0.02; // tiny overlap we allow, so contacts don't flicker
const BIRD_MASS: f64 = 20.0;

pub struct Bird {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
}

// x and y are the CENTER of the block
pub struct Block {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub w: f64,
    pub h: f64,
    pub hp: f64,
    pub angle: f64,
    pub spin: f64,
}

pub struct World {
    pub bird: Bird,
    pub blocks: Vec<Block>,
    still: u32, // frames in a row where nothing moved
}

// one point where block a touches block b, or the ground if b is None
struct Contact {
    a: usize,
    b: Option<usize>,
    x: f64,
    y: f64,
    nx: f64, // points away from b, towards a
    ny: f64,
    depth: f64,
    push: f64, // total push so far this step
    rub: f64,  // total friction so far this step
}

impl Bird {
    pub fn new() -> Self {
        Self {
            x: SLING_X,
            y: SLING_Y,
            vx: 0.0,
            vy: 0.0,
        }
    }

    fn step(&mut self) {
        self.vy -= GRAVITY * DT;
        self.x += self.vx * DT;
        self.y += self.vy * DT;
        if self.y < RADIUS {
            self.y = RADIUS;
            let hard = self.vy < -0.1;
            self.vy = if hard { -self.vy * 0.6 } else { 0.0 };
            self.vx *= if hard { 0.8 } else { 0.97 };
        }
    }

    // bounces off a tilted block, pushes it, and returns how hard the hit was
    fn bounce(&mut self, block: &mut Block) -> f64 {
        // turn the world so the block is straight, then it's the old clamp trick
        let (sin, cos) = block.angle.sin_cos();
        let (dx, dy) = (self.x - block.x, self.y - block.y);
        let lx = dx * cos + dy * sin;
        let ly = -dx * sin + dy * cos;
        let (hw, hh) = (block.w / 2.0, block.h / 2.0);
        let cx = lx.clamp(-hw, hw);
        let cy = ly.clamp(-hh, hh);
        let dist = (lx - cx).hypot(ly - cy);
        if dist >= RADIUS {
            return 0.0;
        }

        // normal and overlap, still in the turned world
        let (nx, ny, overlap) = if dist > 0.0 {
            ((lx - cx) / dist, (ly - cy) / dist, RADIUS - dist)
        } else if hw - lx.abs() < hh - ly.abs() {
            (lx.signum(), 0.0, RADIUS + hw - lx.abs())
        } else {
            (0.0, ly.signum(), RADIUS + hh - ly.abs())
        };

        // turn the results back
        let (nx, ny) = (nx * cos - ny * sin, nx * sin + ny * cos);
        let (rx, ry) = (cx * cos - cy * sin, cx * sin + cy * cos);
        self.x += nx * overlap;
        self.y += ny * overlap;

        let (bvx, bvy) = block.speed_at(rx, ry);
        let vn = (self.vx - bvx) * nx + (self.vy - bvy) * ny;
        if vn >= 0.0 {
            return 0.0;
        }
        let push = -1.5 * vn / (1.0 / BIRD_MASS + block.give(rx, ry, nx, ny));
        self.vx += push * nx / BIRD_MASS;
        self.vy += push * ny / BIRD_MASS;
        block.shove(rx, ry, -push * nx, -push * ny);
        -vn
    }
}

impl Block {
    // takes the bottom left corner, because that's easier for building houses
    pub fn new(left: f64, bottom: f64, w: f64, h: f64) -> Self {
        Self {
            x: left + w / 2.0,
            y: bottom + h / 2.0,
            vx: 0.0,
            vy: 0.0,
            w,
            h,
            hp: 100.0,
            angle: 0.0,
            spin: 0.0,
        }
    }

    pub fn corners(&self) -> [(f64, f64); 4] {
        let (hw, hh) = (self.w / 2.0, self.h / 2.0);
        let (sin, cos) = self.angle.sin_cos();
        [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(ox, oy)| {
            let rx = ox * cos - oy * sin;
            let ry = ox * sin + oy * cos;
            (self.x + rx, self.y + ry)
        })
    }

    fn mass(&self) -> f64 {
        self.w * self.h
    }

    // how hard it is to turn
    fn inertia(&self) -> f64 {
        self.mass() * (self.w * self.w + self.h * self.h) / 12.0
    }

    // speed of the point at (rx, ry) from the center, spin included
    fn speed_at(&self, rx: f64, ry: f64) -> (f64, f64) {
        (self.vx - self.spin * ry, self.vy + self.spin * rx)
    }

    // how easily that point moves when pushed along the normal
    fn give(&self, rx: f64, ry: f64, nx: f64, ny: f64) -> f64 {
        let turn = rx * ny - ry * nx;
        1.0 / self.mass() + turn * turn / self.inertia()
    }

    // push at a point: moves the block and spins it
    fn shove(&mut self, rx: f64, ry: f64, px: f64, py: f64) {
        self.vx += px / self.mass();
        self.vy += py / self.mass();
        self.spin += (rx * py - ry * px) / self.inertia();
    }
}

impl World {
    pub fn new() -> Self {
        Self {
            bird: Bird::new(),
            blocks: vec![
                Block::new(65.0, 0.0, 4.0, 12.0),  // left wall
                Block::new(79.0, 0.0, 4.0, 12.0),  // right wall
                Block::new(65.0, 12.0, 18.0, 4.0), // beam
            ],
            still: 0,
        }
    }

    // one frame
    pub fn step(&mut self, flying: bool) {
        // biggest hit each block took this frame
        let mut hits = vec![0.0_f64; self.blocks.len()];
        let mut crashes = hits.clone(); // same, but from the ground or other blocks

        for _ in 0..STEPS {
            if flying {
                self.bird.step();
                for (i, block) in self.blocks.iter_mut().enumerate() {
                    let impact = self.bird.bounce(block);
                    if impact > 0.0 {
                        self.still = 0;
                        hits[i] = hits[i].max(impact);
                    }
                }
            }
            // asleep: nothing moved for a while, so leave the blocks alone
            if self.still < 30 {
                self.step_blocks(&mut crashes);
            }
        }

        for (i, block) in self.blocks.iter_mut().enumerate() {
            if hits[i] > 0.3 {
                block.hp -= hits[i] * 25.0;
            }
            if crashes[i] > 0.5 {
                block.hp -= crashes[i] * 12.0;
            }
        }
        let before = self.blocks.len();
        self.blocks.retain(|b| b.hp > 0.0 && b.x.abs() < 200.0);

        let calm = self
            .blocks
            .iter()
            .all(|b| b.vx.hypot(b.vy) < 0.02 && b.spin.abs() < 0.003);
        if calm && self.blocks.len() == before {
            self.still += 1;
        } else {
            self.still = 0;
        }
    }

    fn step_blocks(&mut self, crashes: &mut [f64]) {
        for b in &mut self.blocks {
            b.vy -= GRAVITY * DT;
        }

        let mut contacts = find_contacts(&self.blocks);
        for c in &contacts {
            let hit = -self.contact_speed(c).0;
            crashes[c.a] = crashes[c.a].max(hit);
            if let Some(b) = c.b {
                crashes[b] = crashes[b].max(hit);
            }
        }

        // fixing one contact disturbs the others, so go over them many times
        for _ in 0..ROUNDS {
            for c in &mut contacts {
                self.solve(c);
            }
        }

        for b in &mut self.blocks {
            b.x += b.vx * DT;
            b.y += b.vy * DT;
            b.angle += b.spin * DT;
        }
    }

    // how fast the two sides move apart: along the normal, and sideways
    fn contact_speed(&self, c: &Contact) -> (f64, f64) {
        let a = &self.blocks[c.a];
        let (mut vx, mut vy) = a.speed_at(c.x - a.x, c.y - a.y);
        if let Some(b) = c.b {
            let b = &self.blocks[b];
            let (bx, by) = b.speed_at(c.x - b.x, c.y - b.y);
            vx -= bx;
            vy -= by;
        }
        (vx * c.nx + vy * c.ny, -vx * c.ny + vy * c.nx)
    }

    fn contact_give(&self, c: &Contact, nx: f64, ny: f64) -> f64 {
        let a = &self.blocks[c.a];
        let mut give = a.give(c.x - a.x, c.y - a.y, nx, ny);
        if let Some(b) = c.b {
            let b = &self.blocks[b];
            give += b.give(c.x - b.x, c.y - b.y, nx, ny);
        }
        give
    }

    fn contact_shove(&mut self, c: &Contact, px: f64, py: f64) {
        let a = &mut self.blocks[c.a];
        a.shove(c.x - a.x, c.y - a.y, px, py);
        if let Some(b) = c.b {
            let b = &mut self.blocks[b];
            b.shove(c.x - b.x, c.y - b.y, -px, -py);
        }
    }

    fn solve(&mut self, c: &mut Contact) {
        // push apart: stop them moving into each other, plus fix some overlap
        let (vn, _) = self.contact_speed(c);
        let fix = 0.1 * (c.depth - SLOP).max(0.0) / DT;
        let old = c.push;
        c.push = (old + (fix.min(0.5) - vn) / self.contact_give(c, c.nx, c.ny)).max(0.0);
        let p = c.push - old;
        self.contact_shove(c, p * c.nx, p * c.ny);

        // friction: stop the sliding, but never stronger than the push allows
        let (tx, ty) = (-c.ny, c.nx);
        let (_, vt) = self.contact_speed(c);
        let limit = FRICTION * c.push;
        let old = c.rub;
        c.rub = (old - vt / self.contact_give(c, tx, ty)).clamp(-limit, limit);
        let p = c.rub - old;
        self.contact_shove(c, p * tx, p * ty);
    }
}

fn find_contacts(blocks: &[Block]) -> Vec<Contact> {
    let mut contacts = Vec::new();
    for (i, block) in blocks.iter().enumerate() {
        // corners touching the ground
        for (x, y) in block.corners() {
            if y < SLOP {
                contacts.push(contact(i, None, (x, y), (0.0, 1.0), -y));
            }
        }
        for (j, other) in blocks.iter().enumerate().skip(i + 1) {
            touch(i, block, j, other, &mut contacts);
        }
    }
    contacts
}

fn contact(a: usize, b: Option<usize>, at: (f64, f64), n: (f64, f64), depth: f64) -> Contact {
    Contact {
        a,
        b,
        x: at.0,
        y: at.1,
        nx: n.0,
        ny: n.1,
        depth,
        push: 0.0,
        rub: 0.0,
    }
}

// outward normal of side i
fn normal(c: &[(f64, f64); 4], i: usize) -> (f64, f64) {
    let (x1, y1) = c[i];
    let (x2, y2) = c[(i + 1) % 4];
    let len = (x2 - x1).hypot(y2 - y1);
    ((y2 - y1) / len, (x1 - x2) / len)
}

// the side of p with the biggest gap to q. A gap above 0 means they don't touch
fn best_side(p: &[(f64, f64); 4], q: &[(f64, f64); 4]) -> (usize, f64) {
    let mut best = (0, f64::MIN);
    for i in 0..4 {
        let (nx, ny) = normal(p, i);
        let gap = q
            .iter()
            .map(|(x, y)| (x - p[i].0) * nx + (y - p[i].1) * ny)
            .fold(f64::MAX, f64::min);
        if gap > best.1 {
            best = (i, gap);
        }
    }
    best
}

// finds where two tilted blocks touch (separating axis test + clipping)
fn touch(i: usize, a: &Block, j: usize, b: &Block, out: &mut Vec<Contact>) {
    let (ca, cb) = (a.corners(), b.corners());
    let (side_a, gap_a) = best_side(&ca, &cb);
    let (side_b, gap_b) = best_side(&cb, &ca);
    if gap_a > SLOP || gap_b > SLOP {
        return;
    }

    // p has the flat side, q pokes into it
    let (p, q, side, pi, qi) = if gap_b > gap_a + 0.001 {
        (cb, ca, side_b, j, i)
    } else {
        (ca, cb, side_a, i, j)
    };
    let (nx, ny) = normal(&p, side);

    // the side of q that faces p
    let facing = |k: usize| {
        let (mx, my) = normal(&q, k);
        mx * nx + my * ny
    };
    let k = (0..4)
        .min_by(|&s, &t| facing(s).total_cmp(&facing(t)))
        .unwrap();
    let (q1, q2) = (q[k], q[(k + 1) % 4]);

    // cut that side so it stays between the two ends of p's side
    let (p1, p2) = (p[side], p[(side + 1) % 4]);
    let (tx, ty) = (-ny, nx);
    let along = |v: (f64, f64)| (v.0 - p1.0) * tx + (v.1 - p1.1) * ty;
    let len = along(p2);
    let (s1, s2) = (along(q1), along(q2));
    if s1.max(s2) < 0.0 || s1.min(s2) > len {
        return;
    }
    let cut = |s: f64| {
        let t = if s1 == s2 {
            0.0
        } else {
            (s.clamp(0.0, len) - s1) / (s2 - s1)
        };
        (q1.0 + (q2.0 - q1.0) * t, q1.1 + (q2.1 - q1.1) * t)
    };

    for (x, y) in [cut(s1), cut(s2)] {
        let gap = (x - p1.0) * nx + (y - p1.1) * ny;
        if gap < SLOP {
            out.push(contact(qi, Some(pi), (x, y), (nx, ny), -gap));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(blocks: Vec<Block>) -> World {
        World {
            bird: Bird::new(),
            blocks,
            still: 0,
        }
    }

    fn run(w: &mut World, frames: usize) {
        for _ in 0..frames {
            w.step(false);
        }
    }

    #[test]
    fn house_stands_still() {
        let mut w = World::new();
        run(&mut w, 600);
        assert!((w.blocks[2].y - 14.0).abs() < 0.1);
        assert!(
            w.blocks
                .iter()
                .all(|b| b.hp == 100.0 && b.angle.abs() < 0.01)
        );
        assert!(w.still >= 30);
    }

    #[test]
    fn tall_tower_stands_still() {
        let mut w = world(
            (0..6)
                .map(|i| Block::new(50.0, i as f64 * 5.0, 5.0, 5.0))
                .collect(),
        );
        run(&mut w, 900);
        let top = &w.blocks[5];
        assert!((top.x - 52.5).abs() < 0.1 && (top.y - 27.5).abs() < 0.2);
        assert!(w.still >= 30);
    }

    #[test]
    fn leaning_wall_tips_over() {
        let mut w = world(vec![Block::new(50.0, 0.5, 4.0, 12.0)]);
        w.blocks[0].angle = -0.5;
        run(&mut w, 300);
        // lying flat: its center is half its width above the ground
        assert!((w.blocks[0].y - 2.0).abs() < 0.1);
    }

    #[test]
    fn beam_falls_when_a_wall_breaks() {
        let mut w = World::new();
        w.blocks.remove(0);
        run(&mut w, 400);
        assert!(w.blocks[1].y < 12.0);
        assert!(w.still >= 30);
    }

    #[test]
    fn hitting_the_top_tips_the_wall() {
        let mut w = world(vec![Block::new(65.0, 0.0, 4.0, 12.0)]);
        w.blocks[0].hp = 1000.0; // so it tips instead of breaking
        w.bird = Bird {
            x: 60.0,
            y: 11.0,
            vx: 2.0,
            vy: 0.2,
        };
        for _ in 0..300 {
            w.step(true);
        }
        assert!((w.blocks[0].y - 2.0).abs() < 0.1);
    }

    #[test]
    fn a_good_shot_collapses_the_house() {
        let mut w = World::new();
        w.bird = Bird {
            x: 6.0,
            y: 7.0,
            vx: 2.1,
            vy: 0.75,
        };
        for _ in 0..500 {
            w.step(true);
        }
        // the beam started at 14 and ends up low, and the pile is at rest
        assert!(w.blocks.last().unwrap().y < 7.0);
        assert!(w.still >= 30);
    }
}
