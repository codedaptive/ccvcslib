//! `read_system_version`: `git version`'s line read into a `SystemVersion`.

use ccvcslib_data::SystemVersion;

/// The write floor, 2.46.0: the oldest git that sends a symbolic-ref write to the reference-transaction hook, the
/// newest of the floors the writes need (spec section 7).
const WRITE_FLOOR: (u32, u32, u32) = (2, 46, 0);

/// Reads `line`, `git version`'s reply with its line feed stripped. `found` is the text after the leading
/// `git version ` prefix, trimmed, vendor suffix kept. The comparison reads found's first whitespace-separated token
/// split on `.`: major and minor are the leading ASCII digits of the first two components, patch those of the third
/// (0 when it is missing or starts with no digit), so `2.46.0.windows.1` and `2.47.0-rc1` compare on their numbers.
/// None, unreadable, when the prefix is missing, found is empty, major or minor has no leading digit, or any of the
/// three overflows a u32.
pub fn read_system_version(line: &str) -> Option<SystemVersion> {
    let found = line.strip_prefix("git version ")?.trim();
    let mut components = found.split_whitespace().next()?.split('.');
    let major = leading_digits(components.next()?).parse().ok()?;
    let minor = leading_digits(components.next()?).parse().ok()?;
    let patch = match components.next().map(leading_digits) {
        None | Some("") => 0,
        Some(digits) => digits.parse().ok()?,
    };
    Some(SystemVersion { found: found.to_string(), meets_write_floor: (major, minor, patch) >= WRITE_FLOOR })
}

/// The ASCII digits `component` starts with; empty when it starts with none.
fn leading_digits(component: &str) -> &str {
    let end = component.find(|c: char| !c.is_ascii_digit()).unwrap_or(component.len());
    &component[..end]
}
