use std::str::FromStr;

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl FromStr for Point {
    type Err = std::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(',').collect();

        let x = parts[0].parse::<i32>()?;
        let y = parts[1].parse::<i32>()?;

        Ok(Point { x, y })
    }
}

pub fn run() {
    let s_int = "123";
    let num: i32 = s_int.parse().unwrap();
    println!("Parsed number: {}", num);

    let s_float = "123.45";
    let num: f64 = s_float.parse().unwrap();
    println!("Parsed float: {}", num);

    let point: Point = "10,20".parse().unwrap();
    println!("{:?}", point);
}
