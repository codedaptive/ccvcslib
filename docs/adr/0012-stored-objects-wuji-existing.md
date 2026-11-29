# ADR 0012: rule 9 reaches the existing questions Wuji uses

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Kong's note (orc squash mrowlkqw) through Ccvcslib-Orc (#143).

## What changed in the spec

Section 1 rule 9 now also covers questions 1, 2 and 14, the existing questions section 2 gives Wuji for R1, R13
and R16. The other questions from 1 to 30 keep their behaviour.

## Why

Without it, Wuji's own reads through 1, 2 and 14 would follow replace refs while every other question it asks reads
what is stored. The wider choice, every question from 1 to 30, changes answers Tensile, Tao and Jin get and is
outside Wuji step 2; it is left for Bob to decide with the next milestone.
