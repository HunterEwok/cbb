// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::collections::HashSet;
use std::fs;

use super::tree::{MOST_PARTS, MOST_SIZE, Reader, Why};
use super::*;
use crate::api::MediaPart;
use crate::testing::{Folder, repository};

#[test]
fn bytes_as_text() {
    assert_eq!(hex(&[0, 0xab]), "00ab");
    assert_eq!(unhex("00ab"), [0, 0xab]);
    for odd in ["xyz", "a", "zz", "\u{436}"] {
        assert!(unhex(odd).is_empty(), "{odd}");
    }
}

/// The names that every part of CBB takes alike (testdata/interop).
#[test]
fn names_are_those_of_the_core() {
    let all: serde_json::Value = serde_json::from_str(&repository("testdata/interop/media-names.json")).unwrap();
    let all = all.as_array().unwrap();
    assert!(all.len() > 30);
    for one in all {
        let (name, valid) = (one["name"].as_str().unwrap(), one["valid"].as_bool().unwrap());
        assert_eq!(names::fits(name), valid, "{name:?}");
        assert_eq!(names::clean(name), one["clean"].as_str().unwrap(), "{name:?}");
        if valid {
            assert_eq!(names::saved(name), one["save"].as_str().unwrap(), "{name:?}");
        }
    }
    assert!(names::path_fits("a/b.txt"));
    for path in ["", "a//b", "../b", &[&"a".repeat(200)[..]; 100].join("/")] {
        assert!(!names::path_fits(path), "{path:.20}");
    }
}

#[test]
fn two_of_one_name_get_numbers() {
    let mut taken = HashSet::new();
    let given = ["a.txt", "A.txt", "a.txt", "no", "no", ".env", ".env"].map(|n| names::free(n, &mut taken));
    assert_eq!(given, ["a.txt", "A (2).txt", "a (3).txt", "no", "no (2)", ".env", ".env (2)"]);
}

fn why(paths: &[std::path::PathBuf]) -> Why {
    tree::parts(paths).expect_err("they do not go").why
}

#[test]
fn a_folder_goes_with_all_that_is_in_it() {
    let folder = Folder::new();
    folder.file("box/b.txt", "bb");
    folder.file("box/in/c.txt", "ccc");
    let single = folder.file("a.txt", "a");
    std::os::unix::fs::symlink(&single, folder.join("box/link")).unwrap();
    let parts = tree::parts(&[folder.join("box/"), single]).unwrap();
    let all: Vec<String> = parts.iter().map(|p| format!("{} {} {}", p.path, p.dir, p.size)).collect();
    assert_eq!(all, ["box true 0", "box/b.txt false 2", "box/in true 0", "box/in/c.txt false 3", "a.txt false 1"]);
    let mut reader = Reader::open(&parts[3]).unwrap();
    assert_eq!(reader.more().unwrap(), Some(&b"ccc"[..]));
    assert_eq!(reader.more().unwrap(), None);
}

#[test]
fn files_that_do_not_go() {
    let folder = Folder::new();
    assert_eq!(why(&[]), Why::Nothing);
    assert_eq!(why(&[folder.join("none")]), Why::Unread);
    assert_eq!(why(&["/dev/null".into()]), Why::Nothing);
    let big = folder.join("big");
    // Without a byte of it on the disk.
    fs::File::create(&big).unwrap().set_len(MOST_SIZE + 1).unwrap();
    assert_eq!(why(&[big]), Why::TooLarge);
    let odd = folder.join(std::ffi::OsStr::new("odd"));
    let odd = odd.with_file_name(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"\xff"));
    fs::write(&odd, "x").unwrap();
    assert_eq!(why(&[odd]), Why::Unread);
    let mut deep = folder.join("deep");
    let long = deep.clone();
    for _ in 0..90 {
        deep.push("d".repeat(40));
    }
    fs::create_dir_all(&deep).unwrap();
    assert!(tree::parts(&[long]).is_ok());
    let many = folder.join("many");
    fs::create_dir(&many).unwrap();
    for i in 0..=MOST_PARTS {
        fs::File::create(many.join(i.to_string())).unwrap();
    }
    assert_eq!(why(&[many]), Why::TooMany);
    assert_eq!(tree::parts(&[folder.join("none")]).unwrap_err().to_string().split(": ").next(), Some("Unread"));
}

#[test]
fn a_file_that_changed_is_not_read_to_its_end() {
    let folder = Folder::new();
    let file = folder.file("shrunk", "1234");
    let part = tree::parts(std::slice::from_ref(&file)).unwrap().remove(0);
    fs::write(&file, "1").unwrap();
    let mut reader = Reader::open(&part).unwrap();
    assert_eq!(reader.more().unwrap(), Some(&b"1"[..]));
    assert_eq!(reader.more().unwrap_err().why, Why::Unread);
    fs::remove_file(file).unwrap();
    assert!(Reader::open(&part).is_err());
}

fn data(path: &str, text: &str) -> MediaPart {
    MediaPart { path: path.into(), data: text.as_bytes().to_vec(), ..Default::default() }
}

/// Names come from another device: none leads out of the folder, and none
/// takes the place of a file that is there.
#[test]
fn files_that_came_get_free_names_in_the_folder() {
    let folder = Folder::new();
    let into = folder.join("Downloads");
    folder.file("Downloads/a.txt", "mine");
    let from = folder.file("moved", "two");
    let parts = [
        data("a.txt", "one"),
        MediaPart { path: "box".into(), dir: true, ..Default::default() },
        MediaPart { path: "box/b.txt".into(), file: from.to_str().unwrap().into(), ..Default::default() },
        data("../../out.txt", "three"),
        data("con/../x:y", "four"),
    ];
    assert_eq!(downloads::take(&parts, &into).unwrap(), ["a (2).txt", "box", "out.txt", "con_"]);
    let read = |path: &str| fs::read_to_string(into.join(path)).unwrap();
    assert_eq!((read("a.txt"), read("a (2).txt"), read("box/b.txt")), ("mine".into(), "one".into(), "two".into()));
    assert_eq!(read("con_/x_y"), "four");
    assert!(!from.exists());
    assert_eq!(fs::read_dir(&*folder).unwrap().count(), 1);
}

/// As from the engine's folder to Downloads on another disk.
#[test]
fn a_file_goes_to_another_disk() {
    let Ok(other) = tempfile_on("/dev/shm") else { return };
    let folder = Folder::new();
    fs::write(&other, "far").unwrap();
    let part = MediaPart { path: "far.txt".into(), file: other.to_str().unwrap().into(), ..Default::default() };
    assert_eq!(downloads::take(&[part], &folder).unwrap(), ["far.txt"]);
    assert_eq!(fs::read_to_string(folder.join("far.txt")).unwrap(), "far");
    assert!(!other.exists());
}

fn tempfile_on(disk: &str) -> std::io::Result<std::path::PathBuf> {
    let file = std::path::Path::new(disk).join(format!("cbbd-{}", std::process::id()));
    fs::write(&file, "").map(|()| file)
}
