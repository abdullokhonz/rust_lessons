fn main() {
    //* lesson 1
    println!("\nLesson 1");

    println!("Hello, world!");

    //* lesson 2
    println!("\nLesson 2");

    // Comment

    /*
    Comment
    */

    //? Integer:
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

    //? Float
    let num: f32 = 5.453;
    println!("Result: {}", num);

    let num: f64 = 5.453234;
    println!("Result: {}", num);

    //? Boolean
    let is_has_car: bool = false;
    println!("Result: {}", is_has_car);

    //? Char
    let sym: char = '%';
    println!("Result: {}", sym);

    //* lesson 3
    println!("\nLesson 3");

    //? Const, tuple, arrays

    //? Const
    const USER_MAX_SCORE: u32 = 1_000_000;
    println!("Info: {}", USER_MAX_SCORE);

    //? Tuple
    let mut user_alex: (i8, bool, f32, char) = (42, true, 1.86, 'R');
    user_alex.2 = 2.0;
    println!("Info: {}", user_alex.2);

    //? Arrays
    let mut nums: [i8; 5] = [1, 5, 2, 7, 3];
    nums[0] = 10;
    println!("Info: {}", nums[0]);
}
