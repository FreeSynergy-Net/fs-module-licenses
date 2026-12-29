//! Rows of the licence data: the lists of the SPDX files, the policy text and the refusals.
//!
//! Pattern: Table of cases - each row names one rule of the reader and proves it on a small text.

use fs_licenses_ids::{DataProblem, allowed_ids, known_ids};

/// The seed of the `license-policy` record of the profile `release` (a sample of the sheet, never part of the crate).
const RELEASE_POLICY_SAMPLE: &str = include_str!("../../../sample/license-policy-release.txt");

const LICENCES: &str = r#"{"licenseListVersion":"3.29.0","licenses":[{"licenseId":"MIT"},{"licenseId":"Apache-2.0"},{"licenseId":"GPL-3.0-or-later"},{"licenseId":"GPL-2.0","isDeprecatedLicenseId":true},{"licenseId":"BSD-2-Clause","isDeprecatedLicenseId":false}]}"#;
const EXCEPTIONS: &str = r#"{"licenseListVersion":"3.29.0","exceptions":[{"licenseExceptionId":"GCC-exception-3.1"},{"licenseExceptionId":"Old-exc","isDeprecatedLicenseId":true}]}"#;

#[test]
fn the_ids_of_the_two_files_are_read() {
    let known = known_ids(LICENCES, EXCEPTIONS).expect("the list");
    assert_eq!(known.version, "3.29.0");
    assert!(known.licences.contains("MIT") && known.licences.contains("GPL-3.0-or-later"));
    assert!(known.exceptions.contains("GCC-exception-3.1"));
}

#[test]
fn a_text_that_is_no_list_a_bad_id_and_two_versions_are_refused() {
    assert_eq!(known_ids("{", EXCEPTIONS), Err(DataProblem::NotAList));
    assert_eq!(
        known_ids(r#"{"licenseListVersion":"1","licenses":[]}"#, "{}"),
        Err(DataProblem::NotAList)
    );
    assert_eq!(
        known_ids(
            r#"{"licenseListVersion":"3.29.0","licenses":[{"licenseId":"M IT"}]}"#,
            EXCEPTIONS
        ),
        Err(DataProblem::BadId)
    );
    assert_eq!(
        known_ids(
            LICENCES,
            r#"{"licenseListVersion":"3.28.0","exceptions":[]}"#
        ),
        Err(DataProblem::NotAList)
    );
    assert_eq!(
        known_ids(&" ".repeat(5 * 1024 * 1024), EXCEPTIONS),
        Err(DataProblem::TooLong)
    );
}

#[test]
fn a_policy_text_gives_its_ids_and_refuses_what_is_no_id() {
    let ids = allowed_ids("# note\nMIT\n\n  Apache-2.0  # ours\n").expect("a policy");
    assert_eq!(ids.len(), 2);
    assert_eq!(allowed_ids("MIT OR Apache-2.0"), Err(DataProblem::BadId));
    assert_eq!(
        allowed_ids(&"a".repeat(70 * 1024)),
        Err(DataProblem::TooLong)
    );
    let many = (0..513).fold(String::new(), |mut all, n| {
        all.push('L');
        all.push_str(&n.to_string());
        all.push('\n');
        all
    });
    assert_eq!(allowed_ids(&many), Err(DataProblem::TooMany));
}

#[test]
fn the_starting_policy_is_a_good_policy_of_known_looking_ids() {
    let ids = allowed_ids(RELEASE_POLICY_SAMPLE).expect("the starting policy reads");
    assert!(ids.contains("MIT") && ids.contains("Apache-2.0"));
    assert!(!ids.contains("GPL-3.0-only"));
}

#[test]
fn the_deprecated_flag_is_kept_and_a_bad_flag_is_refused() {
    let known = known_ids(LICENCES, EXCEPTIONS).expect("the list");
    assert_eq!(
        known.deprecated_licences.iter().collect::<Vec<_>>(),
        ["GPL-2.0"]
    );
    assert!(known.licences.contains("GPL-2.0") && !known.deprecated_licences.contains("MIT"));
    assert!(known.deprecated_exceptions.contains("Old-exc"));
    assert_eq!(
        known_ids(
            r#"{"licenseListVersion":"3.29.0","licenses":[{"licenseId":"MIT","isDeprecatedLicenseId":"yes"}]}"#,
            EXCEPTIONS
        ),
        Err(DataProblem::NotAList)
    );
}
