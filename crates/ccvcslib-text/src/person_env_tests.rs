// codechi:test zut
//! Unit tests of `person_env`: the set and removed shapes, and each refusal before git runs.

use super::person_env::person_env;
use ccvcslib_data::{Person, VcsError};

const AUTHOR: [&str; 3] = ["GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL", "GIT_AUTHOR_DATE"];

fn person(name: &str, email: &str, date: &str) -> Person {
    Person { name: name.into(), email: email.into(), date: date.into() }
}

#[test]
fn person_env_sets_removes_or_refuses() {
    let given = person("A Name", "a@example.invalid", "1700000000 +0100");
    assert_eq!(
        person_env(AUTHOR, Some(&given)),
        Ok([
            ("GIT_AUTHOR_NAME", Some("A Name")),
            ("GIT_AUTHOR_EMAIL", Some("a@example.invalid")),
            ("GIT_AUTHOR_DATE", Some("1700000000 +0100")),
        ])
    );
    assert_eq!(
        person_env(AUTHOR, None),
        Ok([("GIT_AUTHOR_NAME", None), ("GIT_AUTHOR_EMAIL", None), ("GIT_AUTHOR_DATE", None)])
    );
    let empty = person("", "", "1700000000 +0100");
    assert_eq!(
        person_env(AUTHOR, Some(&empty)),
        Ok([
            ("GIT_AUTHOR_NAME", Some("")),
            ("GIT_AUTHOR_EMAIL", Some("")),
            ("GIT_AUTHOR_DATE", Some("1700000000 +0100")),
        ]),
        "an empty name or email is git's to refuse"
    );
    for bad in ["a<b", "a>b", "a\nb", "a\rb", "a\0b"] {
        for refused in [person(bad, "e@x", "1 +0000"), person("n", bad, "1 +0000")] {
            let Err(VcsError::Failed(failure)) = person_env(AUTHOR, Some(&refused)) else {
                panic!("{refused:?} not refused");
            };
            assert_eq!(failure.exit_status, None, "{refused:?}");
        }
    }
    for bad in ["1 +0000\n", "1 +0000\r", "1\0 +0000"] {
        let refused = person("n", "e@x", bad);
        let Err(VcsError::Failed(failure)) = person_env(AUTHOR, Some(&refused)) else { panic!("{bad:?} not refused") };
        assert_eq!(failure.exit_status, None, "{bad:?}");
    }
}
