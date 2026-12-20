//! The licence texts that must travel with every copy of the fonts and
//! themes compiled into the program, as `LICENSING.md` lists them.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fs;
use std::path::{Path, PathBuf};

/// The root of the workspace.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Where the licence texts of the bundled assets are kept.
fn places() -> [PathBuf; 3] {
    let root = root();
    [
        root.join("crates/adocpdf-theme/assets/fonts"),
        root.join("crates/adocpdf-theme/assets/themes"),
        root.join("crates/adocpdf-typst/assets/fonts"),
    ]
}

/// Every name of a licence file that `LICENSING.md` gives in backticks,
/// without its directory.
fn named_in_licensing() -> Vec<String> {
    let text = fs::read_to_string(root().join("LICENSING.md")).unwrap();
    let mut names: Vec<String> = text
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|quoted| quoted.rsplit('/').next())
        .filter(|name| name.starts_with("LICENSE-"))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The text of the licence file `name`, wherever it is kept.
fn licence(name: &str) -> String {
    places()
        .iter()
        .map(|place| place.join(name))
        .find(|path| path.is_file())
        .map_or_else(
            || panic!("{name} is not beside the assets"),
            |path| fs::read_to_string(path).unwrap(),
        )
}

#[test]
fn every_licence_text_licensing_names_is_beside_the_assets() {
    let names = named_in_licensing();

    assert!(names.contains(&"LICENSE-noto-ofl".to_owned()), "{names:?}");
    for name in names {
        assert!(!licence(&name).trim().is_empty(), "{name} is empty");
    }
}

#[test]
fn the_noto_fonts_ship_both_licences_they_are_given_under() {
    let apache = licence("LICENSE-noto");
    let ofl = licence("LICENSE-noto-ofl");

    assert!(apache.contains("Apache License"), "{apache}");
    assert!(apache.contains("Version 2.0"), "{apache}");
    assert!(ofl.contains("SIL OPEN FONT LICENSE Version 1.1"), "{ofl}");
    assert!(
        ofl.contains("Copyright 2012 Google Inc. All Rights Reserved.")
            && ofl.contains("Copyright 2013 Google Inc. All Rights Reserved."),
        "{ofl}"
    );
}
