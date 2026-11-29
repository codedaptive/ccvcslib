# ADR 0016: a label is checked only when git would run; rule 9's question 51 line aligned

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's question from lib's wuji-5 (#209) and Kong's note on ADR 0015
  (#193).

## A label is checked only when git would run

Question 52 said no moves is `Moved` without running git, and question 73 said a label not allowed is `Failed`
before git runs. With no moves and a label not allowed, the two disagreed. Question 73 now says the label is checked
only when the question would run git, so question 52 with no moves is `Moved` whatever the label. A run with nothing
to do sets no variable, so there is nothing for the check to protect; a caller with a bad label finds out on its
first call that does run git. The code already answers this way.

## Rule 9's question 51 line

ADR 0015 said question 51 counts git's English text. Section 1 rule 9 still described question 51 only as counting
what plain git would print; it now points at question 51's line for the English text.
