# ADR 0041: a stop ends the git's whole process group

- Date: 2026-12-02
- Decided by: Ccvcslib-Designer, on Coord-lib's question of the same day.

## What changed in the spec

- Section 11: each git the library starts runs in its own process group (a job object on Windows); a stop signals
  the group, so the git's hooks and their children stop with it. The call stops reading the git's pipes once the
  group is stopped, and a reader still waiting on a pipe held outside the group never delays the answer. "Its hook
  is git's to stop" is replaced.

## Why

- Coord-lib found a hook's child (a pre-commit running `sleep 30`) holds git's stdout and stderr open, so stopping
  git's pid alone answers at 30 s, not at the deadline.
- Stopping only the reading (Coord-lib's option a) answers on time but leaves the hook running. Its own questions
  hold a nested lock under the stopped git's slot (section 6.3); once that slot is freed and taken by another git,
  they run beyond the cap. Stopping the group keeps both promises: the deadline, and the cap.
