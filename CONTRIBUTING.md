# Contributing

Please open an issue before a large change, so the question and its alternatives can be weighed first. ccvcslib has a
narrow job: answer version-control questions through the `Vcs` trait, with git behind it. A change that widens it (for
example a public function that runs an arbitrary git command) will not be accepted.

Pull requests are welcome. Before sending one, run both and make sure they pass:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

- One public symbol per file in `src/`, with its unit tests in a `*_tests.rs` sibling. Integration tests that run real
  git in temporary repositories live in `tests/`.
- Comments say what the code does now; keep them true when you change the code.
- By contributing you agree that your work is released under the MIT License in `LICENSE`.
