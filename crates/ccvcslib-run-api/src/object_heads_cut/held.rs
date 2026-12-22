use super::ObjectHeadsCut;

impl ObjectHeadsCut {
    pub(crate) fn held(&self) -> usize {
        let Self { max_bytes: _, header, body, heads: _ } = self;
        header.len() + body.as_ref().map_or(0, |(_, head)| head.len())
    }
}
