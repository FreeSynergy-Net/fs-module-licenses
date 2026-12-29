# Changelog

## Unreleased

- **Added (AI help, Claude Sonnet 5.5): the crate `fs-licenses-data`**: `known_ids` reads the ids of the two unchanged SPDX files of `fs-data-licenses` (licences, exceptions, the list version; both files must be the same version), `allowed_ids` reads a policy text (one SPDX id per line, `#` comments, bounded), `RELEASE_POLICY` is the starting policy for our own releases as data (`data/release-policy.txt`; the policy object is the truth). Pure functions: the host hands the text; the licence rule of `fs-operator-code` (`LicencePolicy::new(known, allowed)`) takes the two sets.

## 0.1.0

1. First version: the sheet with the kinds `license-use`, `license-policy` (with the part `allowed`) and `license-note`; words in English and German; the rows on the host of the kit.
