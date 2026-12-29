// The fixture vdap's integration test debugs: built with `rustc -g` by the test.

struct Point {
    x: i64,
    y: i64,
}

fn add(a: i64, b: i64) -> i64 {
    let total = a + b;
    total
}

fn main() {
    let p = Point { x: 2, y: 3 };
    let sum = add(p.x, p.y);
    println!("sum {sum}");
}
