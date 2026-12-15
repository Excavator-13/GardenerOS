#![no_std] 
#![no_main]

#[macro_use] 
extern crate user_lib;
use user_lib::{get_time, yield_};

#[unsafe(no_mangle)]
fn main() -> i32 { 
    println!("hello"); 
    for _ in 0..2 { 
        yield_(); 
    } 
    println!("time={}", get_time()); 
    0 
}
