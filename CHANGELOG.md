# Changelog

## Unreleased

- **Added (AI help, Claude Sonnet 5.5): the reader of the frontend file header.** `parse_frontend(&str) -> Result<FrontendHeader, FsfError>`: `format = "fsf/1"`, `name`, `title`, optional `engine` (a kebab name, never a path), `extends`, `style`; closed header keys (an unknown key is `key-unknown` with its place; the old `schema`, `kind`, `exec` are unknown), fixed ceilings 64 KiB header and 1 MiB body that a caller may only lower (`parse_frontend_with`), `installer_word()` = `frontend-refused`. A1 rows 15212 and 15220.
