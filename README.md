# ccvcslib

The Code Chi VCS library: one Rust library through which every Code Chi tool asks its questions of version control
and makes its low-level changes to it. Git is the only system behind it today.

- The questions are the trait `Vcs`, named for what a tool asks (the files tracked at a revision, a file's bytes at a
  revision, the root of the working copy), not after git commands. `GitVcs` answers each one.
- Public functions take and return plain values: paths, strings, revision ids, lists.
- It works the same on macOS, Linux and Windows.
- It runs git and nothing else. No public function runs an arbitrary git command.

## Using it

Pin a tag in your `Cargo.toml`. A tagged version never changes.

    ccvcslib = { git = "https://github.com/codedaptive/ccvcslib", tag = "v0.2.0" }

## Building and testing

    cargo test

The tests that run git make a throwaway repository in a temporary folder and remove it. `tensile.toml` declares the
same three groups as checks for `tn run`; `temperare.toml` is the rule file for `tm check`.
