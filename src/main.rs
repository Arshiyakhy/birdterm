use std::io::stdout;
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseEventKind,
};
use ratatui::crossterm::{execute, terminal};
use ratatui::style::Color;
use ratatui::symbols::Marker;
use ratatui::widgets::canvas::{Canvas, Circle, Line};

const RADIUS: f64 = 2.0;
const SLING_X: f64 = 20.0;
const SLING_Y: f64 = 12.0;
const GRAB: f64 = 5.0; // how close the click has to be
const MAX_PULL: f64 = 15.0;
const FRAME: Duration = Duration::from_millis(33);

struct Bird {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
}
struct Block {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    w: f64,
    h: f64,
    hp: f64,
    angle: f64,
    spin: f64,
}

impl Bird {
    fn new() -> Self {
        Self {
            x: SLING_X,
            y: SLING_Y,
            vx: 0.0,
            vy: 0.0,
        }
    }
    fn step(&mut self, gravity: f64) {
        self.vy -= gravity;
        self.x += self.vx;
        self.y += self.vy;
        if self.y - RADIUS <= 0.0 {
            self.y = RADIUS;
            self.vy = -self.vy * 0.6;
            self.vx *= 0.8;
        }
    }
    fn bounce(&mut self, block: &Block) -> f64 {
        let cx = self.x.clamp(block.x, block.x + block.w);
        let cy = self.y.clamp(block.y, block.y + block.h);
        let dx = self.x - cx;
        let dy = self.y - cy;
        let dist = dx.hypot(dy);
        if dist >= RADIUS || dist == 0.0 {
            return 0.0;
        }
        let nx = dx / dist;
        let ny = dy / dist;
        let overlap = RADIUS - dist;
        self.x += nx * overlap;
        self.y += ny * overlap;
        let vn = self.vx * nx + self.vy * ny;
        if vn < 0.0 {
            self.vx -= 1.5 * vn * nx;
            self.vy -= 1.5 * vn * ny;
            return -vn;
        }
        return 0.0;
    }
}
impl Block {
    fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            w,
            h,
            hp: 100.0,
            angle: 0.0,
            spin: 0.0,
        }
    }
    // the 4 corners after rotating around the center
    fn corners(&self) -> [(f64, f64); 4] {
        let hw = self.w / 2.0;
        let hh = self.h / 2.0;
        let cx = self.x + hw;
        let cy = self.y + hh;
        let (sin, cos) = self.angle.sin_cos();

        [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(ox, oy)| {
            let rx = ox * cos - oy * sin;
            let ry = ox * sin + oy * cos;
            (cx + rx, cy + ry)
        })
    }
    fn color(&self) -> Color {
        if self.hp > 66.0 {
            Color::Yellow
        } else if self.hp > 33.0 {
            Color::Red
        } else {
            Color::DarkGray
        }
    }
    fn fall(&mut self, floor: f64) {
        self.vy -= 0.05;
        self.y += self.vy;
        self.x += self.vx;
        self.angle += self.spin;
        if self.y <= floor {
            if -self.vy > 0.3 {
                self.hp -= -self.vy * 25.0;
            }
            self.y = floor;
            self.vy = 0.0;
            self.vx *= 0.8;
        }
    }
}
// height of the highest thing directly under block i (0 is the ground)
fn floor_under(blocks: &[Block], i: usize) -> f64 {
    let me = &blocks[i];
    let mut floor = 0.0;
    for (j, other) in blocks.iter().enumerate() {
        let top = other.y + other.h;
        let overlaps = me.x < other.x + other.w && other.x < me.x + me.w;
        if j != i && overlaps && top <= me.y + 0.01 && top > floor {
            floor = top;
        }
    }
    floor
}
enum State {
    Aiming,
    Dragging,
    Flying,
}

// terminal rows go down, world y goes up
fn to_world(column: u16, row: u16) -> std::io::Result<(f64, f64)> {
    let (width, height) = terminal::size()?;
    let x = column as f64 / width as f64 * 100.0;
    let y = 50.0 - row as f64 / height as f64 * 50.0;
    Ok((x, y))
}

fn main() -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    execute!(stdout(), EnableMouseCapture)?;

    let mut b = Bird::new();
    let mut state = State::Aiming;
    let mut blocks = vec![
        Block::new(65.0, 0.0, 4.0, 12.0),  // left wall
        Block::new(79.0, 0.0, 4.0, 12.0),  // right wall
        Block::new(65.0, 12.0, 18.0, 4.0), // beam
    ];
    blocks[2].spin = 0.05; // just a test, delete after you see it spin

    'game: loop {
        let frame_start = Instant::now();

        if matches!(state, State::Flying) {
            b.step(0.05);
            for block in &mut blocks {
                let before = b.vx;
                let impact = b.bounce(block);
                block.vx += (before - b.vx) * 0.3;
                if impact > 0.3 {
                    block.hp -= impact * 25.0;
                }
            }
        }

        for i in 0..blocks.len() {
            let floor = floor_under(&blocks, i);
            blocks[i].fall(floor);
        }
        blocks.retain(|block| block.hp > 0.0);

        terminal.draw(|frame| {
            let canvas = Canvas::default()
                .marker(Marker::HalfBlock)
                .x_bounds([0.0, 100.0])
                .y_bounds([0.0, 50.0])
                .paint(|ctx| {
                    // ground
                    ctx.draw(&Line {
                        x1: 0.0,
                        y1: 0.0,
                        x2: 100.0,
                        y2: 0.0,
                        color: Color::Green,
                    });
                    // post
                    ctx.draw(&Line {
                        x1: SLING_X,
                        y1: 0.0,
                        x2: SLING_X,
                        y2: SLING_Y,
                        color: Color::White,
                    });
                    // rubber band
                    if matches!(state, State::Dragging) {
                        ctx.draw(&Line {
                            x1: SLING_X,
                            y1: SLING_Y,
                            x2: b.x,
                            y2: b.y,
                            color: Color::Yellow,
                        });
                    }
                    for block in &blocks {
                        let c = block.corners();
                        for i in 0..4 {
                            let (x1, y1) = c[i];
                            let (x2, y2) = c[(i + 1) % 4]; // last corner connects to the first
                            ctx.draw(&Line {
                                x1,
                                y1,
                                x2,
                                y2,
                                color: block.color(),
                            });
                        }
                    }
                    ctx.draw(&Circle {
                        x: b.x,
                        y: b.y,
                        radius: RADIUS,
                        color: Color::Red,
                    });
                });
            frame.render_widget(canvas, frame.area());
        })?;

        // handle all input until this frame's 33 ms are up
        while event::poll(FRAME.saturating_sub(frame_start.elapsed()))? {
            match event::read()? {
                Event::Key(key) if key.code == KeyCode::Char('q') => break 'game,
                Event::Key(key) if key.code == KeyCode::Char('r') => {
                    b = Bird::new();
                    state = State::Aiming;
                }
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::Down(_) => {
                        let (mx, my) = to_world(mouse.column, mouse.row)?;
                        let dist = (mx - b.x).hypot(my - b.y);
                        if matches!(state, State::Aiming) && dist <= GRAB {
                            state = State::Dragging;
                        }
                    }
                    MouseEventKind::Drag(_) => {
                        if matches!(state, State::Dragging) {
                            let (mx, my) = to_world(mouse.column, mouse.row)?;
                            let dx = mx - SLING_X;
                            let dy = my - SLING_Y;
                            let dist = dx.hypot(dy);
                            // past the limit, shrink the pull back to MAX_PULL
                            let scale = if dist > MAX_PULL {
                                MAX_PULL / dist
                            } else {
                                1.0
                            };
                            b.x = SLING_X + dx * scale;
                            b.y = SLING_Y + dy * scale;
                        }
                    }
                    MouseEventKind::Up(_) => {
                        if matches!(state, State::Dragging) {
                            b.vx = (SLING_X - b.x) * 0.15;
                            b.vy = (SLING_Y - b.y) * 0.15;
                            state = State::Flying;
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    execute!(stdout(), DisableMouseCapture)?;
    ratatui::restore();
    Ok(())
}
