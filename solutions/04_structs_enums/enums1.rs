//! # enums1 — Data-carrying enums & exhaustive match
//!
//! Reference solution.

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rect { width: f64, height: f64 },
    RightTriangle { base: f64, height: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        match *self {
            Shape::Circle { radius } => PI * radius * radius,
            Shape::Rect { width, height } => width * height,
            Shape::RightTriangle { base, height } => 0.5 * base * height,
        }
    }

    pub fn scale(&self, factor: f64) -> Shape {
        match *self {
            Shape::Circle { radius } => Shape::Circle { radius: radius * factor },
            Shape::Rect { width, height } => Shape::Rect {
                width: width * factor,
                height: height * factor,
            },
            Shape::RightTriangle { base, height } => Shape::RightTriangle {
                base: base * factor,
                height: height * factor,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Move { dx: i32, dy: i32 },
    Reset,
    Say(String),
}

pub fn run_commands(cmds: &[Command]) -> (i32, i32, Vec<String>) {
    let (mut x, mut y) = (0, 0);
    let mut spoken = Vec::new();
    for cmd in cmds {
        match cmd {
            Command::Move { dx, dy } => {
                x += dx;
                y += dy;
            }
            Command::Reset => {
                x = 0;
                y = 0;
            }
            Command::Say(msg) => spoken.push(msg.clone()),
        }
    }
    (x, y, spoken)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn shape_areas() {
        assert!(approx(Shape::Circle { radius: 2.0 }.area(), 4.0 * PI));
        assert!(approx(Shape::Rect { width: 3.0, height: 5.0 }.area(), 15.0));
        assert!(approx(Shape::RightTriangle { base: 4.0, height: 6.0 }.area(), 12.0));
    }

    #[test]
    fn shape_scale() {
        let c = Shape::Circle { radius: 2.0 }.scale(3.0);
        assert_eq!(c, Shape::Circle { radius: 6.0 });

        let r = Shape::Rect { width: 2.0, height: 4.0 }.scale(0.5);
        assert_eq!(r, Shape::Rect { width: 1.0, height: 2.0 });

        let t = Shape::RightTriangle { base: 3.0, height: 4.0 }.scale(2.0);
        assert_eq!(t, Shape::RightTriangle { base: 6.0, height: 8.0 });
    }

    #[test]
    fn executes_commands() {
        let cmds = [
            Command::Move { dx: 3, dy: 4 },
            Command::Say("hello".into()),
            Command::Move { dx: -1, dy: 2 },
            Command::Reset,
            Command::Move { dx: 5, dy: -2 },
            Command::Say("done".into()),
        ];
        assert_eq!(
            run_commands(&cmds),
            (5, -2, vec!["hello".to_string(), "done".to_string()])
        );
    }

    #[test]
    fn empty_commands() {
        assert_eq!(run_commands(&[]), (0, 0, vec![]));
    }
}
