#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;
use user_lib::exit;

const C1: i32 = 123456;
const C2: i32 = 0xff;
const C3: f64 = 3.11;
const C4: &str = "你好";
const C5: char = 'A';

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("[user] 03check start");
    println!("{}", C1);
    println!("{}", C4);
    println!("{:#x};{};{};", C2, C3, C5);
    print!("{} ", C1);
    print!("{:#x} ", C2);
    print!("{} ", C3);
    print!("{} ", C4);
    print!("{}\n", C5);
    let f: fn() -> i32 = main;
    println!("main: {:#x}", f as usize);
    let tmp = 0;
    println!("tmp: {:p}", &tmp);
    static S: i32 = 0x1234;
    println!("S: {:p}", &S);
    exit(16);
    0
}