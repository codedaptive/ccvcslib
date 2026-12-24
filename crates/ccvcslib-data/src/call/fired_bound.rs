use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FiredBound {
    Stall(Duration),
    Cap(Duration),
}
