# ADR 0015: the floors of questions 47, 48 and 60; question 51 counts git's English text

- Date: 2026-11-29
- Decided by: Ccvcslib-Designer, on Ccvcslib-Orc's note from lib's wuji-4 (#185).

## Floors under the write floor

Section 7 said every read from 31 to 51 needs no floor except 44. That was not true: question 47 runs
`rev-parse --path-format=absolute`, which git has from 2.31, and questions 48 and 60 rely on `GIT_CONFIG_GLOBAL`,
which git has from 2.32. Below 2.32, git ignores the variable silently and the user's own configuration shapes the
trailers, which section 1.8 rules out. Section 7 now names all four floors. Each one is under the write floor
(2.46.0), so `meets_write_floor` already covers them, and none of the four checks the version itself.

## Question 51 counts git's English text

Question 51 says the user's configuration shapes a listing as it does plain git. Every run the crate makes sets
`LC_ALL=C` (`git_env_sets`), so git's own words in a listing, most of the `Status` text, are English, and their
length can differ from what a git set to another language prints. The crate keeps `LC_ALL=C` for question 51 too:
the count stands for how big a listing is, a translation changes that little, and one locale for every run keeps the crate's replies the same on
every machine. Question 51 now says so.
