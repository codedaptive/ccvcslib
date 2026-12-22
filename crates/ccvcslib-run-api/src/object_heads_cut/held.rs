use super::ObjectHeadsCut;

impl ObjectHeadsCut {
    pub(crate) fn held(&self) -> usize {
        self.header.len() + self.body.as_ref().map_or(0, |(_, head)| head.len())
    }
}
