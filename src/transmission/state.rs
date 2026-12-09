use super::gear::Gear;
use super::drive_mode::DriveMode;
use crate::inputs::selector::SelectorPosition;


pub struct TransmissionState{
    pub current_gear: Gear,
    pub drive_mode: DriveMode,
    pub requested_position: SelectorPosition,
    pub speed_kmh: f32,
    pub throttle: f32,
    pub brake_pressed: bool,
}
impl TransmissionState{
    pub fn new() -> Self {
        Self{
            current_gear: Gear::Park,
            drive_mode: DriveMode::Automatic,
            requested_position: SelectorPosition::Park,
            speed_kmh: 0.0,
            throttle: 0.0,
            brake_pressed: false,
        }
    }
    pub fn select_position(&mut self, position: SelectorPosition){
        self.requested_position = position;

        if self.speed_kmh > 0.0 && 
        (position == SelectorPosition::Park || 
        position == SelectorPosition::Reverse){
            println!("Shift rejected: Vehicle is moving");
            return;
        }

        if self.current_gear == Gear::Park &&
        position == SelectorPosition::Drive &&
        !self.brake_pressed{
            println!("Shift Rejected: Brake must be pressed");
            return;
        }

        match position{
            SelectorPosition::Park => {
                self.drive_mode = DriveMode::Automatic;
                self.current_gear = Gear::Park;
            }
            SelectorPosition::Reverse => {
                self.drive_mode = DriveMode::Automatic;
                self.current_gear = Gear::Reverse;
            }
            SelectorPosition::Neutral => {
                self.drive_mode = DriveMode::Automatic;
                self.current_gear = Gear::Neutral;
            }
            SelectorPosition::Drive => {
                self.drive_mode = DriveMode::Automatic;
                self.current_gear = Gear::First;
            }
            SelectorPosition::ManualFirst => {
                self.drive_mode = DriveMode::Manual;
                self.current_gear = Gear::First;
            }
            SelectorPosition::ManualSecond => {
                self.drive_mode = DriveMode::Manual;
                self.current_gear = Gear::Second;
            }
            SelectorPosition::ManualThird => {
                self.drive_mode = DriveMode::Manual;
                self.current_gear = Gear::Third;
            }
            SelectorPosition::ManualFourth => {
                self.drive_mode = DriveMode::Manual;
                self.current_gear = Gear::Fourth;
            }
            }
            
        }
        pub fn update_automatic_shift(&mut self) {
                if self.drive_mode != DriveMode::Automatic {
                    return;
                }
                match self.current_gear {
    Gear::First if self.speed_kmh >= 20.0 => {
        self.current_gear = Gear::Second;
    }
    Gear::Second if self.speed_kmh >= 40.0 => {
        self.current_gear = Gear::Third;
    }
    Gear::Third if self.speed_kmh >= 60.0 => {
        self.current_gear = Gear::Fourth;
    }

    Gear::Fourth if self.speed_kmh < 55.0 => {
        self.current_gear = Gear::Third;
    }
    Gear::Third if self.speed_kmh < 35.0 => {
        self.current_gear = Gear::Second;
    }
    Gear::Second if self.speed_kmh < 15.0 => {
        self.current_gear = Gear::First;
    }

    _ => {}
}
    }
}