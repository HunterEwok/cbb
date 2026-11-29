// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! src/v1.rs is what the schema in proto/ makes: the test compiles the
//! schema with protox (no protoc needed) and prost-build and compares.
//! `CBB_API_WRITE=1 cargo test -p cbb-api --test schema` writes it instead.

use std::path::Path;

const HEADER: &str = "// SPDX-License-Identifier: AGPL-3.0-only\n// Copyright (C) 2026 HunterEwok\n\n\
// Generated from api/proto by tests/schema.rs; do not edit.\n\n";

fn generate() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let proto = root.join("proto");
    let mut files: Vec<_> = std::fs::read_dir(proto.join("cbb/api/v1"))
        .expect("the schema's directory")
        .map(|e| e.expect("a schema file").path())
        .filter(|p| p.extension().is_some_and(|x| x == "proto"))
        .collect();
    files.sort();
    let fds = protox::compile(&files, [&proto]).expect("the schema compiles");
    let out = tempdir();
    prost_build::Config::new().out_dir(&out).btree_map(["."]).compile_fds(fds).expect("prost-build writes the types");
    let body = std::fs::read_to_string(out.join("cbb.api.v1.rs")).expect("the generated file");
    let _ = std::fs::remove_dir_all(&out);
    format!("{HEADER}{body}")
}

fn tempdir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cbb-api-gen-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a temporary directory");
    dir
}

#[test]
fn generated_types_match_the_schema() {
    let want = generate();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/v1.rs");
    if std::env::var_os("CBB_API_WRITE").is_some() {
        std::fs::write(&path, &want).expect("write src/v1.rs");
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "api/src/v1.rs is not what api/proto makes: run CBB_API_WRITE=1 cargo test -p cbb-api --test schema"
    );
}
