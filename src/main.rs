use std::time::Duration;

use ratatui::crossterm::event;
use ratatui::style::Color;
use ratatui::symbols::Marker;
use ratatui::widgets::canvas::{Canvas, Circle};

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
fn main() -> std::io::Result<()> {
    // main can now return an error
    let mut terminal = ratatui::init(); // take over the screen
    let mut size = 1.0;
    let mut b = Bird {
        x: 0.0,
        y: 0.0,
        vx: 1.0,
        vy: 2.0,
    };

    loop {
        b.step(0.05); // 1. UPDATE

        terminal.draw(|frame| {
            // 2. DRAW
            let canvas = Canvas::default()
                .marker(Marker::HalfBlock)
                .x_bounds([0.0, 100.0]) // world is 100 wide
                .y_bounds([0.0, 50.0]) // and 50 tall, y goes UP
                .paint(|ctx| {
                    ctx.draw(&Circle {
                        x: b.x,
                        y: b.y,
                        radius: 2.0,
                        color: Color::Red,
                    });
                });
            frame.render_widget(canvas, frame.area());
        })?;

        // 3. WAIT 33 ms (about 30 frames a second), quit on any key
        if event::poll(Duration::from_millis(33))? && event::read()?.is_key_press() {
            break;
        }
    }

    ratatui::restore(); // give the screen back
    Ok(()) // "finished with no error"
}
