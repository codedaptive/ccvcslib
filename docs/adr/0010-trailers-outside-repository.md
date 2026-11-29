# ADR 0010: how questions 48 and 60 read no configuration

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Kong's question (orc squash wzvmsmoy) through Ccvcslib-Orc (#125).

## What changed in the spec

Section 1.8 names questions 48 and 60 as its exception: `git interpret-trailers` runs in an empty temporary folder,
with no repository found above it and no system or user configuration, and `dir` is not used for the run.

## Why

ADR 0009 made 48 and 60 read no configuration, but a git run in `dir` reads the repository's. Running outside any
repository keeps "by git's rules" (git still parses the trailers; Ccvcslib-Orc ran it on git 2.56, exit 0), where
a reader written in Rust would have to copy those rules.
