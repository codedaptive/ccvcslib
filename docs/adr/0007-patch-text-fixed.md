# ADR 0007: the fixed patch text of questions 44 and 45, and full ids

- Date: 2026-11-28
- Decided by: Ccvcslib-Designer, on lib's preflight questions through Ccvcslib-Orc (#99).

## What changed in the spec

- Question 44 (`change_identity`) lists every flag, `-c` value and environment variable that fixes its patch text,
  in place of "as gitio does", and names what stays unfixed (the repository's `info/attributes`, a shallow
  boundary).
- Question 45 (`series_comparison`) runs with question 44's config and environment, less `GIT_ATTR_SOURCE`, and
  `--no-color`.
- Section 7: question 44 needs git 2.40, which `meets_write_floor` covers.
- Section 1.3: a new question's id is a full id, 40 or 64 hex digits; questions 1-30 keep `is_revision_id`.

## Why

- 44 is an identity: "the same change on any base gives the same id" holds only if nothing on the machine or in
  the working copy shapes the patch text. ADR 0004 took gitio out of the spec's references, so the list is written
  here.
- 45 is text for a person, never compared as an id. It takes the parts of 44's fixing that reach the log git runs
  inside it and leaves the rest; there is no single commit to read attributes from.
- `GIT_ATTR_SOURCE` arrived in git 2.40 and is ignored silently below it. 2.40 is under the 2.46 write floor Wuji
  already needs, so it adds no new requirement.

## Also in this change

Question 74's refusal text: the message carries git's stdout and stderr, and the spec now says a hook's output
arrives on stderr (lib's finding on git 2.56, through Ccvcslib-Orc #105). Wording only; the behaviour is unchanged.
