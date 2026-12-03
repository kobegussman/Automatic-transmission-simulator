# Automatic Transmission Simulator

A Rust-based automatic transmission simulator developed as an Electrical Engineering portfolio project.

The project combines embedded systems, digital logic, and vehicle modeling to simulate a four-speed automatic transmission using an Arduino Nano R4.

## Project Goals

- Model vehicle dynamics, including speed, acceleration, and braking.
- Simulate engine behavior and torque output.
- Implement automatic and manual transmission modes.
- Model four forward gears and transmission shift logic.
- Simulate torque converter behavior and lockup.
- Implement safety interlocks.
- Detect invalid inputs and simulated sensor faults.
- Display vehicle information through an OLED dashboard.

## System Architecture

**Software (Rust)**
- Vehicle and engine simulation
- Transmission control logic
- Automatic shift strategy
- Torque converter model
- Safety monitoring and fault handling

**Hardware**
- Arduino Nano R4
- Eight-position rotary selector
- Throttle potentiometer
- Brake and ignition inputs
- LED indicators
- SSD1306 OLED display
- External logic ICs

## Development Status

**Completed**
- Rust development environment configured
- Cargo project created
- Transmission-related enums defined
- Rotary selector decoder implemented
- Valid and invalid selector positions tested

**In Development**
- Transmission state management
- Gear-selection logic
- Vehicle and engine simulation
- Automatic shifting strategy

**Planned**
- Torque converter model
- Safety interlocks
- Hardware input integration
- OLED dashboard
- Physical logic implementation
- Full system testing

## Development Environment

- Language: Rust
- Build system: Cargo
- Hardware target: Arduino Nano R4
- Editor: Visual Studio Code

The current Rust code is being developed and tested on macOS. Deployment to the Arduino Nano R4 is a separate integration milestone.

## Disclaimer

This is an educational simulation and embedded systems project. It is not intended for installation in or control of a real vehicle.
