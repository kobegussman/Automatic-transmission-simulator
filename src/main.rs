mod inputs;
mod transmission;
use std::io::{ErrorKind, Read, Write};
use std::time::Duration;

use inputs::selector::SelectorPosition;
use transmission::state::TransmissionState;

fn main() {
    let port_name = "/dev/cu.usbmodem1101";
    let mut port = serialport::new(port_name, 115200)
        .timeout(Duration::from_millis(1000))
        .open()
        .expect("Failed to open Arduino serial port");

    println!("Connected to Arduino Nano R4");

    std::thread::sleep(Duration::from_secs(2));

    port.clear(serialport::ClearBuffer::Input)
        .expect("Failed to clear serial buffer");

    let mut transmission = TransmissionState::new();
    transmission.brake_pressed = true;

    let mut response = String::new();
    let mut buffer = [0u8; 128];

    println!("Transmission Controller Ready");
    println!("Move the rotary selector...");

    loop {
        match port.read(&mut buffer) {
            Ok(bytes_read) => {
                response.push_str(&String::from_utf8_lossy(&buffer[..bytes_read]));

                while let Some(newline) = response.find('\n') {
                    let command = response[..newline].trim().to_string();
                    response.drain(..=newline);

                    let position = match command.as_str() {
                        "GEAR:P" => Some(SelectorPosition::Park),
                        "GEAR:R" => Some(SelectorPosition::Reverse),
                        "GEAR:N" => Some(SelectorPosition::Neutral),
                        "GEAR:D" => Some(SelectorPosition::Drive),
                        "GEAR:1" => Some(SelectorPosition::ManualFirst),
                        "GEAR:2" => Some(SelectorPosition::ManualSecond),
                        "GEAR:3" => Some(SelectorPosition::ManualThird),
                        "GEAR:4" => Some(SelectorPosition::ManualFourth),
                        _ => None,
                    };

                    if let Some(position) = position {
                        transmission.select_position(position);

                        println!("Received: {}", command);
                        println!("Current Gear: {:?}", transmission.current_gear);
                        println!("Drive Mode: {:?}", transmission.drive_mode);

                        writeln!(
                            port,
                            "STATE:{:?}:{:?}",
                            transmission.current_gear, transmission.drive_mode
                        )
                        .expect("Failed to send transmission state to Arduino");

                        println!("State sent to OLED");
                        println!("----------------------------");
                    }
                }
            }

            Err(error) if error.kind() == ErrorKind::TimedOut => {
                continue;
            }

            Err(error) => {
                eprintln!("Serial error: {}", error);
                break;
            }
        }
    }
}
