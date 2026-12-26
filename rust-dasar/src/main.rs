mod first;
mod second;

use std::ops::Add;

use first::say_hello;
use second::say_hello as say_hello_second;
fn main() {
    println!("Hello, world!");
}

#[test]
fn test_variable() {
    let name = "Alice";
    println!("{}", name);
}

#[test]
fn test_variable_mutable() {
    let mut name = "Alice";
    println!("{}", name);
    name = "Bob";
    println!("{}", name);
}

fn unit() {
    println!("This is a unit test");
}

#[test]
fn test_unit() {
    let result = unit();
    println!("{:?}", result);

    let test = ();
    println!("{:?}", test);
}

fn get_full_name(first_name: &String, last_name: &String, full_name: &mut String) {
    *full_name = format!("{} {}", first_name, last_name);
}

#[test]
fn test_fix_dangling_pointer() {
    let mut full_name = String::new();
    get_full_name(
        &String::from("Testing"),
        &String::from("Name"),
        &mut full_name,
    );
    println!("{}", full_name);
}

#[test]
fn slice_reference() {
    let array: [i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let slice1: &[i32] = &array[..];
    println!("{ :? }", slice1);

    let slice2: &[i32] = &array[0..5];
    println!("{ :? }", slice2);

    let slice3: &[i32] = &array[5..];
    println!("{ :? }", slice3);
}

#[test]
fn string_slice() {
    let name: String = String::from("Eko Kurniawan Khannedy");
    let first_name: &str = &name[0..3];
    println!("{}", first_name);

    let last_name: &str = &name[14..];
    println!("{}", last_name);

    println!("{}", name);
}

struct Person {
    first_name: String,
    middle_name: String,
    last_name: String,
}

impl Person {
    fn full_name(&self) -> String {
        format!(
            "{} {} {}",
            self.first_name, self.middle_name, self.last_name
        )
    }
}

#[test]
fn test_struct() {
    let new_person = Person {
        first_name: String::from("Eko"),
        middle_name: String::from("Kurniawan"),
        last_name: String::from("Khannedy"),
    };
    println!("Full Name: {}", new_person.full_name());
}

#[test]
fn test_match_value() {
    let name: &str = "Eko";

    match name {
        "Eko" => {
            println!("Hello Eko 2");
        }
        "Budi" => {
            println!("Hello Budi 2");
        }
        apaantat => {
            println!("Hello {}", apaantat);
        }
    }
}

struct GeoPoint(f64, f64);

#[test]
fn test_struct_patterns() {
    let point = GeoPoint(0.0, 11.0);
    match point {
        GeoPoint(long, 0.0) => {
            println!("long: {}", long);
        }
        GeoPoint(0.0, lat) => {
            println!("lat: {}", lat);
        }
        GeoPoint(long, lat) => {
            println!("long: {} lat: {}", long, lat);
        }
    }
}

#[test]
fn test_call_module() {
    say_hello("Eko");
    say_hello_second("Kurniawan");
}

struct Apple {
    quantity: i32,
}

impl Add for Apple {
    type Output = Apple;
    fn add(self, rhs: Self) -> Self::Output {
        Apple {
            quantity: self.quantity + rhs.quantity,
        }
    }
}

#[test]
fn test_operator_overloading() {
    let apple1 = Apple { quantity: 10 };
    let apple2 = Apple { quantity: 20 };

    let total_apples = apple1 + apple2;
    println!("Total apples: {}", total_apples.quantity);
}
