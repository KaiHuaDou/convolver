#![allow(dead_code)]
#![feature(trait_alias)]

#[cfg(not(target_family = "wasm"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod add;
mod colormode;
mod convolve;
mod function;
mod io;
mod matrix;
mod neighbors;

use crate::add::*;
use crate::colormode::*;
use crate::convolve::*;
use std::env::args_os;

fn main() {
    match args_os().nth(1) {
        Some(x) if x == "add" => add_cli(),
        Some(x) if x == "rgb" => convolve_cli::<Rgb>(),
        Some(x) if x == "hsl" => convolve_cli::<Hsl>(),
        Some(x) if x == "luv" => convolve_cli::<Luv>(),
        _ => {
            println!("Warning: unknown mode, fallback to RGB");
            convolve_cli::<Rgb>();
        }
    }
}
