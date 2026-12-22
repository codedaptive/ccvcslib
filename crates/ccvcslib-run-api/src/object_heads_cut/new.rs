use super::ObjectHeadsCut;

impl ObjectHeadsCut {
    pub fn new(max_bytes: u64) -> Self {
        Self {
            max_bytes: usize::try_from(max_bytes).unwrap_or(usize::MAX),
            header: Vec::new(),
            body: None,
            heads: Vec::new(),
        }
    }
}
