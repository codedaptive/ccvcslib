# ADR 0023: each slot file is opened without following a link and checked on its open handle

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's question (#285) from lib's wuji-9 (#283) and Kong's finding F2.

## What changed in the spec

Section 6.5 now covers the slot files as well as the folder. On macOS and Linux each slot file, for a try or for
the wait, is opened without following a link (`O_NOFOLLOW`) and then checked on its open handle (`File::metadata`).
It is used only when it is a regular file owned by the user, with no group or other permission bit and one link;
otherwise the call runs without a slot. "Open to others" is spelled out as any group or other permission bit, for the
folder too, as lib built it.

## Why

- **The race (Kong's F2).** ADR 0021's checks read the folder by its path. In a temporary folder that others can
  write and that lacks the sticky bit, another user can rename the checked folder away and put their own in its
  place before the slot files are opened. The user then locks that user's files, and since the wait for a slot has
  no bound (6.2, 6.4), their git can wait forever: the case ADR 0021 closed. macOS gives each user their own
  temporary folder and Linux `/tmp` is sticky, so it is rare, but `TMPDIR` can point anywhere.
- **The handle check** (Ccvcslib-Orc's pick). The file locked is the file checked, so a swapped folder cannot put the
  user on another user's file. It needs no walk up the parent folders. Lib's walk failed review and is being removed.
- **Not following a link** (one step further). Without it, a link planted in a swapped folder sends the open, which
  makes the slot file when it is missing, to any path the user can write: an empty file appears there, and for root,
  that means anywhere. Checked in scratch on macOS: opening a dangling link with create made its target, and with
  `O_NOFOLLOW` the open failed ("Too many levels of symbolic links") and made nothing. A link to one of the user's own
  files would also pass the owner check, and that file may be one the user holds locked for a long time.
- **A regular file with one link.** A hard link to one of the user's own files is the same case as the link; a
  slot file the library made has one link. A FIFO opened read and write does not block (checked on macOS; Linux
  documents it), so the regular-file check on the handle refuses it rather than hanging before the check.
- **Accepting the race and naming it** was the alternative. It was not taken: the check costs a few lines in safe
  std, `libc` is already a dependency for `O_NOFOLLOW`, and ADR 0021 already made "another user's slots never make
  this user wait" the point of the per-user folder.
