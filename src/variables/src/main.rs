// fn main() {
//     let x = 5;
//     println!("The value of x is: {}", x);
//     //  ^^^^^ cannot assign twice to immutable variable
//     x = 6;
//     println!("The value of x is: {}", x);
// }
fn main() {
    let mut x = 5;
    println!("The value of x is: {}", x);
    x = 6;
    println!("The value of x is: {}", x);
}