# ADR 0057: push_refs_atomic takes the operation label

- Date: 2026-12-03
- Decided by: Ccvcslib-Designer, on Designer-Mortar's #759 and #760

## What changed in the spec
- Questions 69a and 72-73: `push_refs_atomic` takes `label: Option<&OperationLabel>` as its last argument, with
  question 69's rules: set on the push run for its hooks; `Failed("label not allowed")` before git runs when there is
  a push; no pushes is an empty list whatever the label.

## Why
- Question 69a was written as question 69 "with all its rules", but its signature left the label out, so v0.5.0
  shipped without it. Wuji's local pre-push hook lets a push through only when it carries the label, so publish's
  atomic push could not be built. A parameter, not an option on question 69: 69a already shipped as its own method,
  and the two keep the same shape.
- This changes the signature of a method released in v0.5.0; its only caller is Mortar, who asked for it.
