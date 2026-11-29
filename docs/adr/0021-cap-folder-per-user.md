# ADR 0021: one slot folder per user; N when the CPUs cannot be read; what meets_write_floor says

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's questions from lib's wuji-9 (#259, #263).

## One slot folder per user (section 6.1, 6.5)

Section 6 said the cap is for the user running the git processes, but 6.1 put every user's slots in one folder
under `temp_dir`, which is `/tmp` on Linux and shared by every user. Two things followed: a second user could not
open the first user's slot files and so ran uncapped (6.5), and a user who made the folder and files open to all and
held every lock made another user's git wait forever under 6.2 (Ccvcslib-Orc recorded this as a security finding,
severity 2, owner lib).

The spec now puts the slots in one folder per user: `ccvcslib-git-slots-<uid>` on macOS and Linux, made with
owner-only permissions, and the same folder name as before on Windows, whose `temp_dir` is the user's own. On macOS
and Linux a folder owned by another user, open to others, or a link (checked without following it) is unusable, so
the call runs without a slot. The owner-only permissions matter as well as the ownership check: a lock needs only a
file another user can open, so a folder that others can enter would leave the wait-forever case open.

## N when the CPUs cannot be read (section 6)

N is 8, the only bound section 6 states; 6.5 rules out failing a call over the cap.

## What meets_write_floor says for the reads (section 7)

`meets_write_floor` true is enough for questions 44, 47, 48 and 60; false does not refuse them, and a caller may
compare `found` with a question's own floor. Without this a caller could refuse those questions on git 2.31 to 2.45,
where they work.

Lib builds section 6.1 as it was meanwhile; the per-user folder is a small rework order.
