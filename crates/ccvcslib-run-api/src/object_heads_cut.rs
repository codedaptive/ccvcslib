mod finish;
#[cfg(test)]
mod held;
mod new;
mod push;
#[cfg(test)]
mod push_tests;
#[cfg(test)]
mod held_tests;
#[cfg(test)]
mod new_tests;
#[cfg(test)]
mod finish_tests;

pub struct ObjectHeadsCut {
    max_bytes: usize,
    header: Vec<u8>,
    body: Option<(u64, Vec<u8>)>,
    heads: Vec<Vec<u8>>,
}
