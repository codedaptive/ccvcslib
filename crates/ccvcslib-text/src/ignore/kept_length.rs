pub(crate) fn kept_length(line: &[u8]) -> usize {
    let (mut at, mut spaces_from) = (0, None);
    while at < line.len() {
        match line[at] {
            b' ' => spaces_from = spaces_from.or(Some(at)),
            b'\\' if at + 1 == line.len() => return line.len(),
            b'\\' => {
                at += 1;
                spaces_from = None;
            }
            _ => spaces_from = None,
        }
        at += 1;
    }
    spaces_from.unwrap_or(line.len())
}
