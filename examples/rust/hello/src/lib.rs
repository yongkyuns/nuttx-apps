//! NuttX Rust Hello World Example with full std support
//!
//! This is a simple example demonstrating that Rust's standard library
//! works on NuttX. For a more comprehensive demo with memory profiling
//! and threading, see the std_demo example.

use std::collections::HashMap;

/// Main entry point called from NuttX
#[no_mangle]
pub extern "C" fn hello_rust_cargo_main(_argc: i32, _argv: *const *const u8) -> i32 {
    println!("Hello from Rust std on NuttX!");

    // Demonstrate Vec
    let numbers: Vec<i32> = (1..=5).collect();
    println!("Vec: {:?}", numbers);

    // Demonstrate String
    let message = String::from("Rust std works!");
    println!("String: {}", message);

    // Demonstrate HashMap
    let mut map = HashMap::new();
    map.insert("language", "Rust");
    map.insert("os", "NuttX");
    println!("HashMap: {:?}", map);

    // Demonstrate Box
    let boxed: Box<[u8; 4]> = Box::new([1, 2, 3, 4]);
    println!("Box: {:?}", *boxed);

    println!("\nAll std features working!");
    0
}
