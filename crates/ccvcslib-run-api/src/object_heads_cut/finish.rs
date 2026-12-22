use super::ObjectHeadsCut;
use ccvcslib_data::VcsError;

impl ObjectHeadsCut {
    pub fn finish(self) -> Result<Vec<Vec<u8>>, VcsError> {
        if self.body.is_some() || !self.header.is_empty() {
            return Err(VcsError::Failed("cat-file: incomplete stream".into()));
        }
        Ok(self.heads)
    }
}
