# ADR 0005: what remote_refs lists

- Date: 2026-11-28
- Decided by: Ccvcslib-Designer, on lib's question through Ccvcslib-Orc (#29).

## What changed in the spec

Question 49's `remote_refs` lists refs as git does, `HEAD` included when git lists it, and drops the peeled `^{}`
lines of annotated tags.

## Why

A `^{}` line names no ref, so it is not a `RefValue`; dropping it matches question 32, which leaves tags unpeeled.

## Also in this change

Question 33 (`is_valid_ref_name`) is exempt from section 1.3: a name outside `refs/`, empty, starting with `-`, or
holding a NUL answers `Ok(false)` without running git, since the question exists to say whether a name is valid.
