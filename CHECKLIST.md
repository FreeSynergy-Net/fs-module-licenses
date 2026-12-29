# Open work - fs-module-licenses

- [ ] 29.12. First push: the sheet rows run only in CI (locally `cargo check` only): read the result; the host may refuse words of the sheet (`ai_access = "read"`, `basic = "choice"` with `choices`, the part `allowed`, `names`) - every one of them is modelled on the groups sheet.
- [ ] 29.12. The field `expression` is plain text until the host offers value kinds (`fs-object-license-expression`) as a field type; then the host refuses a bad expression itself.
- [ ] 29.12. The subject of `license-use` is a name; make it a reference to the program/data/crate record when the catalog objects exist; add the view licence -> users (reads `LicenseExpression::license_ids` of every record).
- [ ] 29.12. Add the id check: an id in `allowed` and in a note must be an id of `fs-data-licenses` (a native or the Check's input check).
- [ ] 29.12. The policy per profile: which profiles exist (release, internal, ...) is a setting; AI ceiling Read on the policy (done in the sheet).
- [ ] 29.12. Remove `.fs/ci-patch.toml` before landing; the lock comes from the index.
