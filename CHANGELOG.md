# Changelog

## Unreleased

- **Added (AI help, Claude Sonnet 5.5): the writer of the install layout.** `write_layout(&Layout) -> Result<String, LayoutFault>` writes the one canonical text (fixed key order, modules and frontends as the value holds them, one blank line between tables, no comment, no time): the same value gives the same bytes and `parse_layout(write_layout(x)) == x`; a text longer than the reader takes is `too-long`. Order of A1 row 15171 (Y1).

- **Added (AI help, Claude Sonnet 5.5): the reader of the install layout, format 3.** `parse_layout` reads `[layout]` (format, name, program, version, host), `[[module]]` (name, requires) and `[[file]]` (role `exchange`, frontend, path, covers) to a checked `Layout` (program, version, host, modules with a version range, frontends: the first starts); formats 1 and 2 are `format-old`, 4 and up `format-new`; every fault is a stable word of `LayoutFault`.
