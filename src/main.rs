#[derive(Debug)]
enum DriveMode {
    Automatic,
    Manual,
}
#[derive(Debug)]
enum Gear{
    Park,
    Reverse,
    Neutral,
    First,
    Second,
    Thrid,
    Fourth,
}
#[derive(Debug, Copy, Clone)]
enum SelectorPosition{
    Park,
    Reverse,
    Neutral,
    Drive,
    ManualFirst,
    ManualSecond,
    ManualThird,
    ManualFourth,
}
fn decode_selector(postion: u8) -> Option <SelectorPosition> {
    match postion {
        0 => Some (SelectorPosition::Park),
        1 => Some (SelectorPosition::Reverse),
        2 => Some (SelectorPosition::Neutral),
        3 => Some (SelectorPosition::Drive),
        4 => Some (SelectorPosition::ManualFirst),
        5 => Some (SelectorPosition::ManualSecond),
        6 => Some (SelectorPosition::ManualThird),
        7 => Some (SelectorPosition::ManualFourth),
        _ => None,
    }
}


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
}
