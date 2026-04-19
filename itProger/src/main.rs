fn main() {
    println!("Hello, world!");

    // Comment

    /*
    Comment
    */

    // Integer:
    // i8, i16, i32, i64, i128
    // u8, u16, u32, u64, u128
    let mut num: u8 = 50;
    println!("Result: {}", num);
    num = 45;
    println!("Result: {}", num);

    let num: u8 = num + 55;
    println!("Result: {}", num);

    let num: &str = "hello";
    println!("Result: {}", num);

    let num: i32 = 2000000;
    println!("Result: {}", num);

    // Float
    let num: f32 = 5.453;
    println!("Result: {}", num);

    let num: f64 = 5.453234;
    println!("Result: {}", num);

    // Boolean
    let is_has_car: bool = false;
    println!("Result: {}", is_has_car);

    // Char
    let sym: char = '%';
    println!("Result: {}", sym);
}
