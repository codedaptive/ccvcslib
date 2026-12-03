//! `SlotTry`: what one try to take a slot file or an in-process place answers.

/// One try's answer: `Took` with what is now held, `Busy` when another holder has it (the try may be made again), or
/// `Unusable` when it can never be taken this way (the call then takes an in-process place instead).
pub(crate) enum SlotTry<T> {
    Took(T),
    Busy,
    Unusable,
}
