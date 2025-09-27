# dnacount

Counts the number of DNA bases in given string, i.e. "GATTACA" from argument area.

Still no file input, use `$(echo sample.txt)` (sh) for this.

Uses loops, clap.rs.

# Updates/Notes

## [2025-09-27]
- Updated to use clap crate for more intuitive interface.
- Moved functions under `impl` for `BaseCount`
- Included sample.txt. If on Linux, use `$(echo sample.txt)` in argument area.
