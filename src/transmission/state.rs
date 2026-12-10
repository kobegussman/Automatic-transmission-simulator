use super::drive_mode::DriveMode;
use super::gear::Gear;
use crate::inputs::selector::SelectorPosition;

pub struct TransmissionState {
    pub current_gear: Gear,
    pub drive_mode: DriveMode,
    pub requested_position: SelectorPosition,
    pub speed_kmh: f32,
    pub throttle: f32,
    pub brake_pressed: bool,
}
impl TransmissionState {
    pub fn new() -> Self {
        Self {
            current_gear: Gear::Park,
            drive_mode: DriveMode::Automatic,
            requested_position: SelectorPosition::Park,
            speed_kmh: 0.0,
            throttle: 0.0,
            brake_pressed: false,
        }
    }
    pub fn select_position(&mut self, position: SelectorPosition) {
        if self.speed_kmh > 0.0
            && (position == SelectorPosition::Park || position == SelectorPosition::Reverse)
        {
            println!("Shift rejected: Vehicle is moving");
            return;
        }

        if self.current_gear == Gear::Park
            && position == SelectorPosition::Drive
            && !self.brake_pressed
        {
            println!("Shift Rejected: Brake must be pressed");
            return;
        }

        self.requested_position = position;

        match position {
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
    pub fn update_vehicle_speed(&mut self, dt: f32) {
        self.throttle = self.throttle.clamp(0.0, 1.0);
        if self.brake_pressed {
            self.speed_kmh -= 80.0 * dt;
        } else if self.throttle > 0.0 {
            self.speed_kmh += self.throttle * 20.0 * dt;
        } else {
            self.speed_kmh -= 10.0 * dt;
        }

        self.speed_kmh = self.speed_kmh.clamp(0.0, 180.0);
    }
    pub fn update(&mut self, dt: f32) {
        self.update_vehicle_speed(dt);
        self.update_automatic_shift();
    }
}
