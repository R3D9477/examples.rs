use std::cmp::Ordering;
use std::ops::Add;

#[derive(Debug, Copy, Clone, PartialEq)]
struct Vector2D {
    x: f64,
    y: f64,
}

// Overload +
impl Add for Vector2D {
    type Output = Vector2D;

    fn add(self, rhs: Self) -> Self::Output {
        Vector2D {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Add for &Vector2D {
    type Output = Vector2D;

    fn add(self, rhs: Self) -> Self::Output {
        Vector2D {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

// Overload < and >
impl PartialOrd for Vector2D {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let self_len = self.x * self.x + self.y * self.y;
        let other_len = other.x * other.x + other.y * other.y;

        self_len.partial_cmp(&other_len)
    }
}

pub fn run() {
    let a = Vector2D { x: 3.0, y: 4.0 };
    let b = Vector2D { x: 1.0, y: 2.0 };

    let c = a + b; // impl Add for Vector2D {
    println!("c = {:?}", c);

    let d = &a + &b; // impl Add for &Vector2D {
    println!("d = {:?}", d);

    println!("a > b: {}", a > b);
    println!("a < b: {}", a < b);
}
