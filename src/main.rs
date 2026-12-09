mod inputs;
mod transmission;

use inputs::selector::{decode_selector, SelectorPosition};
use transmission::drive_mode::DriveMode;
use transmission::gear::Gear;
use transmission::state::TransmissionState;

fn main() {
    println!("Hello, world!");

    let current_mode = DriveMode::Automatic;
    let current_gear = Gear :: Park;
    let selector = SelectorPosition :: Park;
    let test_selector = decode_selector(3);
    match test_selector{
        Some(selection) => {
            println!("Valid selector: {:?}", selection);
        
        }
        None => {
            println!("ERROR: INVALID SELECTOR POSITION!");
        }
    }
    println!("Current Mode: {:?}", current_mode);
    println!("Current Gear: {:?}", current_gear);
    println!("Driver Selection: {:?}", selector);
    println!("Decoded Selector: {:?}", test_selector);
    let mut transmission = TransmissionState::new();

    transmission.brake_pressed = true;
    transmission.select_position(SelectorPosition::Drive);

    transmission.speed_kmh = 15.0;
    transmission.update_automatic_shift();
    println!("15 km/h: {:?}", transmission.current_gear);

    transmission.speed_kmh = 20.0;
    transmission.update_automatic_shift();
    println!("20 km/h: {:?}", transmission.current_gear);

    transmission.speed_kmh = 40.0;
    transmission.update_automatic_shift();
    println!("40 km/h: {:?}", transmission.current_gear);

    transmission.speed_kmh = 60.0;
    transmission.update_automatic_shift();
    println!("60 km/h: {:?}", transmission.current_gear);
    transmission.speed_kmh = 50.0;
    transmission.update_automatic_shift();
    println!("50 km/h: {:?}", transmission.current_gear);

        transmission.speed_kmh = 30.0;
    transmission.update_automatic_shift();
    println!("30 km/h: {:?}", transmission.current_gear);

    transmission.speed_kmh = 10.0;
    transmission.update_automatic_shift();
    println!("10 km/h: {:?}", transmission.current_gear);
    for input in 0..9 {
        match decode_selector(input) {
            Some (position) => {
                transmission.select_position(position);
                println!("Input {} accepted", input);
            }      
             None => {
            println!("ERROR: Invalid selector input: {}", input);
        }
        }
        println!("Current Gear: {:?} | Mode: {:?}",
        transmission.current_gear, transmission.drive_mode);
       
    }
    transmission.speed_kmh = 30.0;
    transmission.select_position(SelectorPosition::Reverse);
    println!("Requested: {:?}", transmission.requested_position);
    println!("Current Gear: {:?}", transmission.current_gear);

    println!("Transmission Controller Initialized");
    println!("Current Gear: {:?}", transmission.current_gear);
    println!("Drive Mode: {:?}", transmission.drive_mode);
}
