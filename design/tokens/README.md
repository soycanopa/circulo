# Tokens

Named values shared by every design: colors, lengths, numbers and strings. Keep
one type of value per file, such as `colors.elyx`.

The code's values are in `crates/ui/src/theme.rs`, and `docs/ui.md` records the
palette, sizes and type. The project is dark first: a token's plain value is its
dark one, and the light value goes in a file with `@context(appearance=light)`.
