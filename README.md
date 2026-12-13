# chickadee engine

help from tim-lappe setting up `wgpu` with `winit`

big help from https://sotrh.github.io/learn-wgpu/

the goal is to build a performant ECS engine, using rust's type system to do 
some cool abstractions. i am using it for personal projects.

## features

- *entity* hierarchy
- game logic written entirely with *components* and *systems* 
- heavy inspiration from real-time operating systems
  - systems are like RTOS tasks
  - component pools are resources
  - built for multithreading
- simple box collision system
- easily add Models to entities from `obj` files
- a retro aesthetic: CRT-like rendering shader

## cross-compilation for windows x86

`rustup target add x86_64-pc-windows-gnu`

`brew install mingw-w64`

`cargo build --target x86_64-pc-windows-gnu`

for some reason, `x86_64-pc-windows-msvc` has issues.

`PROJECT_OUT_DIR` should be defined to the location of the `res` folder for object loading. 
very subject to change!
