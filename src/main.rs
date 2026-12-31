mod physics;

use std::io::stdout;
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseEventKind,
};
use ratatui::crossterm::{execute, terminal};
use ratatui::style::Color;
use ratatui::symbols::Marker;
use ratatui::widgets::canvas::{Canvas, Circle, Line};

use physics::{Bird, Block, RADIUS, SLING_X, SLING_Y, World};

const GRAB: f64 = 5.0; // how close the click has to be
const MAX_PULL: f64 = 15.0;
const FRAME: Duration = Duration::from_millis(33);

fn color(block: &Block) -> Color {
    if block.hp > 66.0 {
        Color::Yellow
    } else if block.hp > 33.0 {
        Color::Red
    } else {
        Color::DarkGray
    }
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

    let mut world = World::new();
    let mut state = State::Aiming;

    'game: loop {
        let frame_start = Instant::now();

        world.step(matches!(state, State::Flying));
        let b = &world.bird;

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
                    for block in &world.blocks {
                        let c = block.corners();
                        for i in 0..4 {
                            let (x1, y1) = c[i];
                            let (x2, y2) = c[(i + 1) % 4]; // last corner connects to the first
                            ctx.draw(&Line {
                                x1,
                                y1,
                                x2,
                                y2,
                                color: color(block),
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
                    world.bird = Bird::new();
                    state = State::Aiming;
                }
                Event::Key(key) if key.code == KeyCode::Char('n') => {
                    world = World::new(); // new house
                    state = State::Aiming;
                }
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::Down(_) => {
                        let (mx, my) = to_world(mouse.column, mouse.row)?;
                        let dist = (mx - world.bird.x).hypot(my - world.bird.y);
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
                            world.bird.x = SLING_X + dx * scale;
                            world.bird.y = SLING_Y + dy * scale;
                        }
                    }
                    MouseEventKind::Up(_) => {
                        if matches!(state, State::Dragging) {
                            world.bird.vx = (SLING_X - world.bird.x) * 0.15;
                            world.bird.vy = (SLING_Y - world.bird.y) * 0.15;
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
