use super::ObjectHeadsCut;
use ccvcslib_data::VcsError;

impl ObjectHeadsCut {
    pub fn push(&mut self, mut bytes: &[u8]) -> Result<(), VcsError> {
        while let Some((&byte, rest)) = bytes.split_first() {
            match &mut self.body {
                None => {
                    if byte == b'\n' {
                        self.body = Some((object_size(&self.header)?, Vec::new()));
                        self.header.clear();
                    } else if self.header.len() == 1024 {
                        return Err(VcsError::Failed("cat-file: header too long".into()));
                    } else {
                        self.header.push(byte);
                    }
                    bytes = rest;
                }
                Some((0, head)) => {
                    if byte != b'\n' {
                        return Err(VcsError::Failed("cat-file: expected newline".into()));
                    }
                    self.heads.push(std::mem::take(head));
                    self.body = None;
                    bytes = rest;
                }
                Some((remaining, head)) => {
                    let count = bytes.len().min(usize::try_from(*remaining).unwrap_or(usize::MAX));
                    let keep = count.min(self.max_bytes - head.len());
                    head.extend_from_slice(&bytes[..keep]);
                    *remaining -= u64::try_from(count).unwrap_or(u64::MAX);
                    bytes = &bytes[count..];
                }
            }
        }
        Ok(())
    }
}

fn object_size(header: &[u8]) -> Result<u64, VcsError> {
    let invalid = || VcsError::Failed("cat-file: invalid header".into());
    let line = std::str::from_utf8(header).map_err(|_| invalid())?;
    if line.ends_with(" missing") {
        return Err(VcsError::Failed("cat-file: missing object".into()));
    }
    let mut fields = line.split(' ');
    let (Some(id), Some(kind), Some(size), None) = (fields.next(), fields.next(), fields.next(), fields.next()) else {
        return Err(invalid());
    };
    if id.is_empty() || kind.is_empty() || !size.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid());
    }
    size.parse().map_err(|_| invalid())
}
