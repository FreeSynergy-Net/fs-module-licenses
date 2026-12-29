# Changelog

## Unreleased

- **Added (AI help, Claude Sonnet 5.5): the crate `fs-licenses-ids`**: `known_ids` reads the ids of the two unchanged SPDX files of `fs-data-licenses` (licences, exceptions, the list version; both files must be the same version) and keeps the `isDeprecatedLicenseId` flag (`deprecated_licences`, `deprecated_exceptions`) so a check can refuse a deprecated id; `allowed_ids` reads a policy text (one SPDX id per line, `#` comments, bounded). The starting policy for our own releases is seed data of the sheet (`sample/license-policy-release.txt`, imported once into a `license-policy` record of the profile `release`), not a constant of the crate.

## 0.1.0

1. First version: the sheet with the kinds `license-use`, `license-policy` (with the part `allowed`) and `license-note`; words in English and German; the rows on the host of the kit.
