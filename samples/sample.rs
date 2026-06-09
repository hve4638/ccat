// header comment for the Rust sample
use std::collections::HashMap;

const MAX_RETRIES: u32 = 3;
static GREETING: &str = "hi";

/// A struct definition that must be kept whole.
struct Shape {
    name: String,
    area: f64,
}

/// A trait: provided methods get emptied, signature-only methods stay.
trait Greeter {
    fn greet(&self) -> String;
    fn shout(&self) -> String {
        format!("{}!", self.greet())
    }
}

// a top-level function with a nested fn and a closure
fn abc(a: i32) -> i32 {
    fn helper(x: i32) -> i32 {
        x * 2
    }
    let add = |x: i32| x + 1; // expression closure -> untouched
    helper(a) + add(a)
}

impl Shape {
    fn greet(&self) -> String {
        format!("I am {}", self.name)
    }
}

fn main() {
    let f = |x: i32| {
        println!("{x}");
    };
    f(1);
}
