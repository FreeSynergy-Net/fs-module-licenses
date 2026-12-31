# Open work – fs-operator-formula

- [ ] Repo name waits for the user; first push then.
- [ ] Update rhythm of the pinned `formualizer-*` crates (fixed rhythm; features: none): read upstream notes, bump all three together, rerun the rows; upstream issue card (copy block for the user's profile) for deprecated `serde_yaml` in the foreign tree, never patched by us.
- [ ] NOW/TODAY/RAND and friends are refused as unknown names; wire a clock and a seed handed in by the caller (A2: NOW/RAND from clock + seed).
- [ ] Dates, times and durations as results (today `unsupported`); named ranges and tables (today `name` / `unsupported`).
- [ ] Wrap as an `Operator` of fs-core-operators (Yes = value, refusals = the words) once the value kind of the formula exists; the stored references (field name + record id) become A1 coordinates for the engine in the cell source, not here.
- [ ] Deny check of the whole tree with the project's deny.toml in CI (licences checked ok on a probe 1.1.2027).
