// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The newest signed release the group passes around (docs/protocol.md,
//! section 16, "In the group"), as Go's releaseStore: a member keeps the
//! newest that checks out for the stable channel, says in cbb status when
//! it is above this build, and keeps the archives of it that cbb update
//! installed or that another device gave. The engine gives both to the
//! group's other devices.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use cbb_core::bus::content::object;
use cbb_core::bus::message::{MAX_ARCHIVES, Object, Release};
use cbb_core::release::{self, Asset, File, Seen};
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::error::{Error, Result};
use crate::files::write_atomic;

/// The file it is kept in, in the state directory, as the full member's.
pub const FILE: &str = "release.json";

/// The folder of the held release's archives, named by their SHA-256.
pub const FILES_DIR: &str = "release-files";

#[derive(Deserialize)]
struct Set {
    keys: File,
    channel: File,
    release: File,
}

struct Held {
    set: Box<RawValue>,
    /// The bytes of the set, as another device asks for them.
    object: Object,
    seen: Seen,
    version: String,
    files: Vec<Asset>,
    expires_ms: i64,
}

/// The release this member holds.
pub struct Releases {
    dir: PathBuf,
    roots: Vec<cbb_core::release::Key>,
    held: Mutex<Option<Held>>,
}

/// Reports whether the order (keys.json seq, channel seq) a is newer than
/// b: a release under a newer keys.json is newer whatever its channel
/// file's seq.
pub fn newer(a: (u64, u64), b: (u64, u64)) -> bool {
    a.0 > b.0 || (a.0 == b.0 && a.1 > b.1)
}

impl Releases {
    /// Opens the release kept in dir, checked again under roots, which may
    /// be others since; one that no longer checks out is dropped, and
    /// logged.
    pub fn open(dir: &Path, roots: Vec<cbb_core::release::Key>, now_ms: i64, log: &dyn Fn(&str)) -> Releases {
        let r = Releases { dir: dir.to_path_buf(), roots, held: Mutex::new(None) };
        match std::fs::read(dir.join(FILE)) {
            Ok(data) => {
                match serde_json::from_slice::<Box<RawValue>>(&data)
                    .map_err(|_| Error::msg(cbb_core::en!("it does not decode")))
                {
                    Ok(v) => match r.check(&v, now_ms, &Seen::default()) {
                        Ok(h) => *r.held.lock().unwrap() = Some(h),
                        Err(err) => log(&cbb_core::said!("cbb: the release kept in {FILE}: {}", err.for_log())),
                    },
                    Err(err) => log(&cbb_core::said!("cbb: the release kept in {FILE}: {}", err.for_log())),
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => log(&cbb_core::said!("cbb: cannot read {}: {err}", dir.join(FILE).display())),
        }
        r
    }

    fn check(&self, v: &RawValue, now_ms: i64, seen: &Seen) -> Result<Held> {
        if self.roots.is_empty() {
            return Err(Error::msg(cbb_core::en!("this build pins no release keys")));
        }
        // The set in the strict form of signed bodies, each file read from
        // the bytes that came, as it was signed.
        cbb_core::strict::check(v.get().as_bytes(), &["keys", "channel", "release"])
            .map_err(|e| Error::msg(cbb_core::en!("the release: {}", e.message())))?;
        let set: Set =
            serde_json::from_str(v.get()).map_err(|_| Error::msg(cbb_core::en!("the release does not decode")))?;
        let roots = &self.roots;
        let seen = Seen { version: String::new(), ..seen.clone() };
        let (r, next) =
            release::check(&set.keys, &set.channel, &set.release, roots, crate::update::CHANNEL, now_ms, &seen)?;
        let c = release::decode_channel(&set.channel.body)?;
        let object = object(v.get().as_bytes());
        Ok(Held { set: v.to_owned(), object, seen: next, version: r.version, files: r.files, expires_ms: c.expires_ms })
    }

    /// The release held, `{keys, channel, release}`, while its channel file
    /// has not expired.
    pub fn current(&self, now_ms: i64) -> Option<Box<RawValue>> {
        self.held.lock().unwrap().as_ref().filter(|h| now_ms < h.expires_ms).map(|h| h.set.clone())
    }

    /// The version of the release held, while it has not expired.
    pub fn version(&self, now_ms: i64) -> Option<String> {
        self.held.lock().unwrap().as_ref().filter(|h| now_ms < h.expires_ms).map(|h| h.version.clone())
    }

    /// The release held, as this device says it to the group: its numbers, its
    /// signed files as a content and the archives held whole.
    pub fn for_group(&self, now_ms: i64) -> Option<Release> {
        let (keys, channel, set, files) = {
            let held = self.held.lock().unwrap();
            let h = held.as_ref().filter(|h| now_ms < h.expires_ms)?;
            (h.seen.keys_seq, h.seen.channel_seq, h.object, h.files.clone())
        };
        let whole = files.iter().filter(|a| self.held(&a.sha256, now_ms).is_some());
        let archives = whole.filter_map(|a| unhex(&a.sha256)?.try_into().ok()).take(MAX_ARCHIVES).collect();
        Some(Release { keys, channel, set, archives })
    }

    /// The file with the SHA-256 sha that the group's other devices may have: the
    /// signed files of the release held, or an archive of it held whole.
    pub fn file_for_group(&self, sha: &[u8; 32], now_ms: i64) -> Option<PathBuf> {
        let set = |h: &Held| now_ms < h.expires_ms && h.object.sha256 == *sha;
        if self.held.lock().unwrap().as_ref().is_some_and(set) {
            return Some(self.dir.join(FILE));
        }
        let sha = hex(sha);
        self.held(&sha, now_ms).map(|_| self.path_of(&sha))
    }

    /// Whether the release r, which another device says it has, is newer than the
    /// one held.
    pub fn wants(&self, r: &Release, now_ms: i64) -> bool {
        let held = self.held.lock().unwrap();
        let live = held.as_ref().filter(|h| now_ms < h.expires_ms);
        let have = live.map_or((0, 0), |h| (h.seen.keys_seq, h.seen.channel_seq));
        !self.roots.is_empty() && newer((r.keys, r.channel), have)
    }

    /// The archive of the release held whose SHA-256 is sha, hex.
    pub fn file(&self, sha: &str, now_ms: i64) -> Option<Asset> {
        let held = self.held.lock().unwrap();
        held.as_ref().filter(|h| now_ms < h.expires_ms)?.files.iter().find(|f| f.sha256 == sha).cloned()
    }

    /// Where the archive with the SHA-256 sha is kept once held whole.
    pub fn path_of(&self, sha: &str) -> PathBuf {
        self.dir.join(FILES_DIR).join(sha)
    }

    /// The size of the archive sha of the release held when this member
    /// holds it whole; only those are served.
    pub fn held(&self, sha: &str, now_ms: i64) -> Option<u64> {
        let a = self.file(sha, now_ms)?;
        let size = u64::try_from(a.size).ok()?;
        std::fs::metadata(self.path_of(sha)).ok().filter(|m| m.is_file() && m.len() == size).map(|_| size)
    }

    /// Takes the archive at tmp, whole, as the archive sha of the release
    /// held: it must be listed, of the listed size and match the hash.
    pub fn keep_file(&self, sha: &str, tmp: &Path, now_ms: i64) -> Result<()> {
        let a = self
            .file(sha, now_ms)
            .ok_or_else(|| Error::msg(cbb_core::en!("the release this device holds lists no such file")))?;
        let (size, sum) = crate::files::sum(tmp).map_err(|e| e.context(cbb_core::en!("cannot read the archive")))?;
        if i64::try_from(size).ok() != Some(a.size) {
            return Err(Error::msg(cbb_core::en!("{} is {} bytes, not as said", a.name, size)));
        }
        if hex(&sum) != sha {
            return Err(Error::msg(cbb_core::en!("{} does not match the signed release.json", a.name)));
        }
        std::fs::rename(tmp, self.path_of(sha)).map_err(|e| Error::with(cbb_core::en!("cannot keep the archive"), e))
    }

    /// The folder of the archives, made when it is not there.
    pub fn files_dir(&self) -> Result<PathBuf> {
        let dir = self.dir.join(FILES_DIR);
        std::fs::create_dir_all(&dir)
            .map_err(|e| Error::with(cbb_core::en!("cannot make the folder of the release's archives"), e))?;
        Ok(dir)
    }

    /// Takes a release when it checks out and is newer than the one held,
    /// keeps it in the file and reports whether it did; the archives of
    /// the older one go.
    pub fn take(&self, v: &RawValue, now_ms: i64) -> Result<bool> {
        if v.get().len() > release::MAX_SET {
            return Err(Error::msg(cbb_core::en!("the release is too large")));
        }
        let mut held = self.held.lock().unwrap();
        let live = held.as_ref().filter(|h| now_ms < h.expires_ms);
        let seen = live.map(|h| h.seen.clone()).unwrap_or_default();
        let have = live.map_or((0, 0), |h| (h.seen.keys_seq, h.seen.channel_seq));
        let h = self.check(v, now_ms, &seen)?;
        if !newer((h.seen.keys_seq, h.seen.channel_seq), have) {
            return Ok(false);
        }
        write_atomic(&self.dir.join(FILE), v.get().as_bytes(), 0o600)?;
        let keep: Vec<String> = h.files.iter().map(|f| f.sha256.clone()).collect();
        // Who sees the new release may bring an archive of it at once.
        self.prune(&keep);
        *held = Some(h);
        Ok(true)
    }

    /// Deletes the archives that the release held does not list.
    fn prune(&self, keep: &[String]) {
        let Ok(rd) = std::fs::read_dir(self.dir.join(FILES_DIR)) else { return };
        for e in rd.flatten() {
            if !keep.iter().any(|k| e.file_name().to_str() == Some(k.as_str())) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
}

/// A set of signed files, `{"NAME": FILE, ...}`, of the bytes of each file
/// as fetched, which must each be one JSON value; the readers check them.
#[cfg(test)]
pub(crate) fn set_of(files: &[(&str, &[u8])]) -> Result<Box<RawValue>> {
    let mut out = String::from("{");
    for (i, (name, data)) in files.iter().enumerate() {
        let text = std::str::from_utf8(data).map_err(|_| Error::msg(cbb_core::en!("{} is not UTF-8", name)))?;
        let one: &RawValue =
            serde_json::from_str(text).map_err(|_| Error::msg(cbb_core::en!("{} does not decode", name)))?;
        if i > 0 {
            out.push(',');
        }
        out.push_str(&serde_json::to_string(name).map_err(|_| Error::msg(cbb_core::en!("cannot encode a name")))?);
        out.push(':');
        out.push_str(one.get());
    }
    out.push('}');
    RawValue::from_string(out).map_err(|_| Error::msg(cbb_core::en!("cannot encode the signed files")))
}

/// sum in lowercase hex.
pub fn hex(sum: &[u8]) -> String {
    sum.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes of s in hex, lowercase or not; None when it is not hex.
pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// Whether this device should install the release v: it is above this
/// build's version. A development build is offered nothing, as cbb update
/// installs over releases only.
pub fn offered(v: &str) -> bool {
    let own = crate::service::VERSION.trim_start_matches('v');
    own != "dev" && release::compare(v, own) == std::cmp::Ordering::Greater
}

#[cfg(test)]
mod tests {
    use super::*;

    // The release is read from the bytes that came: the valid one of the
    // Go vectors is taken as signed, and the same files with release.json
    // in an envelope no reader takes, or a set not in the strict form, are
    // refused.
    /// The valid release of the Go vectors, held by a new `Releases` in
    /// dir, with the moment it is current at.
    fn held_vector(dir: &Path) -> (Releases, i64) {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/interop/go-release.json");
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
        let now = v["now_ms"].as_i64().unwrap();
        let roots: Vec<cbb_core::release::Key> = serde_json::from_value(v["roots"].clone()).unwrap();
        let c = &v["vectors"][0];
        assert_eq!(c["name"], "valid");
        let file = |n: &str| v["files"][c[n].as_u64().unwrap() as usize].to_string();
        let set = set_of(&[
            ("keys", file("keys").as_bytes()),
            ("channel", file("channel").as_bytes()),
            ("release", file("release").as_bytes()),
        ])
        .unwrap();
        let _ = std::fs::remove_dir_all(dir);
        std::fs::create_dir_all(dir).unwrap();
        let r = Releases::open(dir, roots, now, &|_| {});
        assert!(r.take(&set, now).unwrap());
        (r, now)
    }

    #[test]
    fn takes_only_the_canonical_envelope() {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/interop/go-release.json");
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
        let now = v["now_ms"].as_i64().unwrap();
        let roots: Vec<cbb_core::release::Key> = serde_json::from_value(v["roots"].clone()).unwrap();
        let c = &v["vectors"][0];
        assert_eq!(c["name"], "valid");
        let file = |n: &str| v["files"][c[n].as_u64().unwrap() as usize].clone();
        let (keys, channel, rel) = (file("keys").to_string(), file("channel").to_string(), file("release"));
        let set = |rel: &str| {
            set_of(&[("keys", keys.as_bytes()), ("channel", channel.as_bytes()), ("release", rel.as_bytes())]).unwrap()
        };
        let dir = std::env::temp_dir().join(format!("cbb-releases-canonical-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let r = Releases::open(&dir, roots, now, &|_| {});
        let (body, sigs) = (rel["body"].as_str().unwrap(), rel["sigs"].to_string());
        for bad in [format!(r#"{{"sigs":{sigs},"body":"{body}"}}"#), format!(r#"{{ "body":"{body}","sigs":{sigs}}}"#)] {
            assert!(r.take(&set(&bad), now).is_err(), "{bad:.40}");
        }
        let escaped = format!(r#"{{"k\u0065ys":{keys},"channel":{channel},"release":{rel}}}"#);
        assert!(r.take(&RawValue::from_string(escaped).unwrap(), now).is_err());
        assert!(r.version(now).is_none(), "none of them is held");
        let good = set(&rel.to_string());
        assert!(r.take(&good, now).unwrap());
        assert_eq!(std::fs::read(dir.join(FILE)).unwrap(), good.get().as_bytes());
        assert_eq!(r.version(now).as_deref(), Some("0.6.0"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An archive is kept only whole, of the size the signed release lists
    /// and with its hash, and served by ranges once held whole; a release
    /// kept in the folder is held again when the member opens it, and one
    /// that does not decode is dropped, and said.
    #[test]
    fn an_archive_is_kept_only_whole() {
        let dir = std::env::temp_dir().join(format!("cbb-releases-keep-{}", std::process::id()));
        let (r, now) = held_vector(&dir);
        let a = {
            let held = r.held.lock().unwrap();
            held.as_ref().unwrap().files.iter().find(|a| a.name == "cbb_0.6.0_linux_amd64.tar.gz").unwrap().clone()
        };
        let size = usize::try_from(a.size).unwrap();
        let tmp = dir.join("download");
        let err = |sha: &str| r.keep_file(sha, &tmp, now).unwrap_err().to_string();

        std::fs::write(&tmp, b"short").unwrap();
        assert!(err(&"00".repeat(32)).contains("lists no such file"));
        assert!(err(&a.sha256).contains("not as said"));
        std::fs::write(&tmp, vec![7u8; size]).unwrap();
        assert!(err(&a.sha256).contains("does not match"));
        assert!(tmp.exists() && r.held(&a.sha256, now).is_none(), "a refused archive is not kept");

        // Held whole (its bytes written as kept): served by ranges.
        r.files_dir().unwrap();
        let body: Vec<u8> = (0..size).map(|i| (i % 251) as u8).collect();
        std::fs::write(r.path_of(&a.sha256), &body).unwrap();
        assert_eq!(r.held(&a.sha256, now), Some(a.size as u64));
        assert_eq!(r.held(&a.sha256, i64::MAX), None, "an expired release");

        // Opened again from its folder.
        let lines = std::sync::Mutex::new(Vec::<String>::new());
        let roots = r.roots.clone();
        let again = Releases::open(&dir, roots.clone(), now, &|l| lines.lock().unwrap().push(l.into()));
        assert_eq!(again.version(now).as_deref(), Some("0.6.0"));
        assert!(lines.lock().unwrap().is_empty());
        std::fs::write(dir.join(FILE), b"{").unwrap();
        let dropped = Releases::open(&dir, roots, now, &|l| lines.lock().unwrap().push(l.into()));
        assert_eq!(dropped.version(now), None);
        assert!(lines.lock().unwrap().iter().any(|l| l.contains("does not decode")), "{:?}", lines.lock().unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The same release again is not newer, and taking one deletes the
    /// archives it does not list; a build that pins no release keys takes
    /// none, and a release past the size any can have is refused unread.
    #[test]
    fn a_release_is_taken_once_and_prunes_what_it_does_not_list() {
        let dir = std::env::temp_dir().join(format!("cbb-releases-prune-{}", std::process::id()));
        let (r, now) = held_vector(&dir);
        let set = RawValue::from_string(std::fs::read_to_string(dir.join(FILE)).unwrap()).unwrap();
        assert!(!r.take(&set, now).unwrap(), "the release held already");

        let fresh = Releases::open(&dir.join("other"), r.roots.clone(), now, &|_| {});
        std::fs::create_dir_all(dir.join("other").join(FILES_DIR)).unwrap();
        let stray2 = dir.join("other").join(FILES_DIR).join("stray");
        std::fs::write(&stray2, b"x").unwrap();
        assert!(fresh.take(&set, now).unwrap());
        assert!(!stray2.exists(), "an archive the release does not list goes");

        let none = Releases::open(&dir.join("no-roots"), Vec::new(), now, &|_| {});
        assert!(none.take(&set, now).unwrap_err().to_string().contains("pins no release keys"));
        let big = RawValue::from_string(format!("\"{}\"", "a".repeat(release::MAX_SET))).unwrap();
        assert!(r.take(&big, now).unwrap_err().to_string().contains("too large"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A release file the folder holds but cannot be read is said, and no
    /// release is held.
    #[test]
    fn an_unreadable_release_file_is_said() {
        let dir = std::env::temp_dir().join(format!("cbb-releases-unreadable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(FILE)).unwrap();
        let lines = std::sync::Mutex::new(Vec::<String>::new());
        let r = Releases::open(&dir, Vec::new(), 0, &|l| lines.lock().unwrap().push(l.into()));
        assert_eq!(r.version(0), None);
        assert!(lines.lock().unwrap().iter().any(|l| l.contains("cannot read")), "{:?}", lines.lock().unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Hex reads both cases and refuses an odd length, a letter that is not
    /// a digit and text that is not ASCII; a development build is offered
    /// no release (cbb update installs over releases only).
    #[test]
    fn hex_is_read_back_and_a_development_build_is_offered_nothing() {
        assert_eq!(unhex("00aBff"), Some(vec![0, 0xab, 0xff]));
        assert_eq!(unhex(&hex(&[1, 2, 254])), Some(vec![1, 2, 254]));
        for bad in ["abc", "zz", "é"] {
            assert_eq!(unhex(bad), None, "{bad}");
        }
        if crate::service::VERSION == "dev" {
            assert!(!offered("99.0.0") && !offered("0.0.1"));
        } else {
            assert!(offered("999.0.0") && !offered("0.0.1"));
        }
    }
}
