# fs-module-licenses

The licences of programs, data and crates as objects. The module is its sheet (`commands.toml`): the link `license-use` (a subject and its SPDX expression; both views, licence to users and subject to licences, come from this one kind), the `license-policy` (the allowed licences of a profile) and the `license-note` (our own note on a licence). The SPDX list is data (`fs-data-licenses`), the expression is the value kind `fs-object-license-expression`, the check over a dependency tree is one Check of `fs-operator-code`. AI seats read; the policy is never written by one.

The crate `fs-licenses-rows` only holds the rows that run the sheet on the host of the kit (CI).

AI participation: written with Claude Sonnet 5.5.
