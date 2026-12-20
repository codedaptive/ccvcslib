//! `glob_matches`: git's wildmatch with `WM_PATHNAME`, the matcher of `.gitignore` patterns.

use super::bracket_posix_class::bracket_posix_class;
use super::star_run::star_run;

/// How far a match attempt failed, as git's wildmatch.c tells it: `AbortAll` (the text ran out, nothing later can
/// match) and `AbortToStarStar` (a `*` reached a `/`, only an earlier `**` can go on) stop the outer `*` loops early,
/// so a pattern with many `*` takes polynomial time, not exponential.
#[derive(PartialEq, Eq)]
enum Wild {
    Match,
    NoMatch,
    AbortAll,
    AbortToStarStar,
}

/// True when `text` (a `/`-separated path) matches `glob` whole, byte for byte and case included, as git 2.56's
/// wildmatch with `WM_PATHNAME` decides: `*` matches any bytes but `/`; `?` one byte but `/`; `[...]` one byte of
/// the set (`!` or `^` first negates it, `a-z` ranges, `]` first is literal, `\` escapes, `[:alpha:]` style classes),
/// never `/`; `\x` is a literal `x`. `**` between `/`s or the pattern's ends matches across folders: a leading
/// `**/` and a `/**/` inside match zero or more folders, a trailing `/**` everything inside the folder (not the
/// folder itself); any other `**` is `*`. A malformed class or a trailing lone `\` matches nothing.
pub(crate) fn glob_matches(glob: &[u8], text: &[u8]) -> bool {
    wild(glob, 0, text, 0) == Wild::Match
}

/// Matches `glob[p..]` against `text[t..]`.
fn wild(glob: &[u8], mut p: usize, text: &[u8], mut t: usize) -> Wild {
    while p < glob.len() {
        if glob[p] == b'*' {
            return star(glob, p, text, t);
        }
        let Some(&ch) = text.get(t) else {
            return Wild::AbortAll;
        };
        match one_byte(glob, p, ch) {
            Ok(last) => p = last + 1,
            Err(outcome) => return outcome,
        }
        t += 1;
    }
    if t == text.len() { Wild::Match } else { Wild::NoMatch }
}

/// Matches the one-byte item at `glob[p]` (`?`, a bracket class, an escape or a literal) against `ch`: Ok with the
/// index of the item's last pattern byte, or Err with the outcome to return when it does not match.
fn one_byte(glob: &[u8], p: usize, ch: u8) -> Result<usize, Wild> {
    match glob[p] {
        b'?' if ch != b'/' => Ok(p),
        b'[' => match class(glob, p + 1, ch) {
            Some((true, close)) => Ok(close),
            Some((false, _)) => Err(Wild::NoMatch),
            None => Err(Wild::AbortAll),
        },
        b'\\' if glob.get(p + 1) == Some(&ch) => Ok(p + 1),
        b'\\' => Err(Wild::NoMatch),
        literal if literal == ch => Ok(p),
        _ => Err(Wild::NoMatch),
    }
}

/// Matches the run of `*` at `glob[first]` and what follows it against `text[t..]`.
fn star(glob: &[u8], first: usize, text: &[u8], t: usize) -> Wild {
    let (p, match_slash) = star_run(glob, first);
    match glob.get(p) {
        None if match_slash || !text[t..].contains(&b'/') => Wild::Match,
        None => Wild::NoMatch,
        Some(b'/') if !match_slash => text[t..]
            .iter()
            .position(|&b| b == b'/')
            .map_or(Wild::NoMatch, |slash| wild(glob, p + 1, text, t + slash + 1)),
        Some(b'/') if wild(glob, p + 1, text, t) == Wild::Match => Wild::Match,
        Some(&next) => star_scan(glob, p, next, match_slash, text, t),
    }
}

/// Tries `glob[p..]` (what follows a run of `*`, starting with the byte `next`) at each `text` index from `t` on, as
/// the run takes in one more byte each round; `match_slash` lets the run take in `/`.
fn star_scan(glob: &[u8], p: usize, next: u8, match_slash: bool, text: &[u8], mut t: usize) -> Wild {
    while t < text.len() {
        t = match scan_from(text, t, next, match_slash) {
            Some(at) => at,
            None => return Wild::NoMatch,
        };
        match wild(glob, p, text, t) {
            Wild::NoMatch if !match_slash && text[t] == b'/' => return Wild::AbortToStarStar,
            Wild::NoMatch => {}
            Wild::AbortToStarStar if match_slash => {}
            other => return other,
        }
        t += 1;
    }
    Wild::AbortAll
}

/// The next `text` index from `t` worth trying after a run of `*`: `t` itself when the pattern goes on with a
/// wildcard, else the next byte equal to the literal `next`; None when the text ends first, or a `/` comes first
/// and the run cannot take in `/`.
fn scan_from(text: &[u8], t: usize, next: u8, match_slash: bool) -> Option<usize> {
    if matches!(next, b'*' | b'?' | b'[' | b'\\') {
        return Some(t);
    }
    let at = t + text[t..].iter().take_while(|&&b| b != next && (match_slash || b != b'/')).count();
    (text.get(at) == Some(&next)).then_some(at)
}

/// Whether `ch` is in the bracket class whose body starts at `glob[p]`, with the index of its closing `]`; None
/// when the class is malformed (unclosed, or an unknown `[:name:]`). `/` is never in a class.
fn class(glob: &[u8], mut p: usize, ch: u8) -> Option<(bool, usize)> {
    let negated = matches!(glob.get(p), Some(b'!' | b'^'));
    p += usize::from(negated);
    let (mut hit, mut prev) = (false, None);
    loop {
        let (item_hit, last, bound) = class_item(glob, p, ch, prev)?;
        hit |= item_hit;
        prev = bound;
        p = last + 1;
        if glob.get(p) == Some(&b']') {
            return Some((hit != negated && ch != b'/', p));
        }
    }
}

/// One item of a bracket class at `glob[p]` (`prev` is the byte a `-` here would start a range from): whether `ch`
/// is in it, the index of its last byte, and the byte a following `-` may start a range from (None after a range or
/// a POSIX class); None when the class is malformed.
fn class_item(glob: &[u8], p: usize, ch: u8, prev: Option<u8>) -> Option<(bool, usize, Option<u8>)> {
    let this = *glob.get(p)?;
    if this == b'\\' {
        let escaped = *glob.get(p + 1)?;
        return Some((ch == escaped, p + 1, Some(escaped)));
    }
    if let (b'-', Some(low), Some(&high)) = (this, prev, glob.get(p + 1).filter(|&&b| b != b']')) {
        let (high, last) = if high == b'\\' { (*glob.get(p + 2)?, p + 2) } else { (high, p + 1) };
        return Some(((low..=high).contains(&ch), last, None));
    }
    if let Some((hit, close)) = bracket_posix_class(glob, p, ch)? {
        return Some((hit, close, None));
    }
    Some((ch == this, p, Some(this)))
}
