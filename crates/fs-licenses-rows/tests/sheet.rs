//! The sheet of the module runs on the host of the kit: the kinds are registered, the owner makes a link, a policy and a note and reads them, a
//! stranger does not see the owner's records.

use std::path::Path;

use fs_core_objects_kit::{Rig, me};

const T0: i64 = 1_794_823_200_000;

#[tokio::test]
async fn the_licenses_sheet_registers_and_the_owner_reads_the_records() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rig = Rig::open(&root, 1_000_000, T0)
        .await
        .expect("the sheet loads and registers");
    let owner = me(1);
    let grant = owner.write().unwrap();
    let rows: [(&str, &[(&str, &str)]); 3] = [
        (
            "LicenseUse",
            &[
                ("subject", "fs-object-unit"),
                ("subject-kind", "crate"),
                ("expression", "MIT OR Apache-2.0"),
            ],
        ),
        ("LicensePolicy", &[("profile", "release")]),
        (
            "LicenseNote",
            &[("license-id", "MIT"), ("note", "Permissive.")],
        ),
    ];
    for (kind, fields) in rows {
        let fields: Vec<(String, String)> = fields
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        let made = rig
            .host
            .create(kind, &fields, &grant, T0 + 1)
            .await
            .unwrap_or_else(|fault| panic!("the owner makes a {kind}: {}", fault.code()));
        assert!(rig.host.get(kind, made.id, &owner).await.is_ok(), "{kind}");
        assert_eq!(
            rig.host
                .get(kind, made.id, &me(2))
                .await
                .unwrap_err()
                .code(),
            "record-unseen",
            "{kind}"
        );
    }
}
