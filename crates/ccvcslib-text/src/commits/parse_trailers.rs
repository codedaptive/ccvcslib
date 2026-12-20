//! `parse_trailers`: the output of `git interpret-trailers --parse` read as key and value pairs.

use ccvcslib_data::VcsError;

/// Each line of `output` (`<key>: <value>`, git having unfolded folded values already) split at its first `": "`
/// into `(key, value)`, in order; a value may be empty (`Key: `). A line holding no `": "` is Failed naming it, and
/// output that is not UTF-8 is Failed("answer is not UTF-8"), since neither can be given back as a trailer. Empty
/// output is no trailers.
pub fn parse_trailers(output: &[u8]) -> Result<Vec<(String, String)>, VcsError> {
    let text = std::str::from_utf8(output).map_err(|_| VcsError::Failed("answer is not UTF-8".into()))?;
    text.split_terminator('\n')
        .map(|line| match line.split_once(": ") {
            Some((key, value)) => Ok((key.to_string(), value.to_string())),
            None => Err(VcsError::Failed(format!("not a trailer line: {line:?}").into())),
        })
        .collect()
}
