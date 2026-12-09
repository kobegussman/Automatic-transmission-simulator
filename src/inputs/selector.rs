#[derive(Debug, Copy, Clone, PartialEq)]
pub enum SelectorPosition{
    Park,
    Reverse,
    Neutral,
    Drive,
    ManualFirst,
    ManualSecond,
    ManualThird,
    ManualFourth,
}
pub fn decode_selector(postion: u8) -> Option <SelectorPosition> {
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