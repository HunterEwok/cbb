// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The link of a server that a person runs (docs/mailbox.md, "The link of a
//! server"), and the path in it, which the server makes at its first start.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use cbb_core::bytes::random_bytes;
use cbb_core::error::{Error, Result, Wrap};
use cbb_core::mailbox::address::{Address, SecretPath};

use crate::disk::{private_dir, read_or_make};
use crate::server::Front;
use crate::settings::{Door, Settings};
use crate::tls::{Keys, Tls};

/// The file with the path in the server's folder.
const PATH: &str = "path";
/// The one before it, which goes on opening the server.
const OLD: &str = "path.old";
/// The port of a web server in front of this one.
const WEB: u16 = 443;

fn word(file: &Path, b: &[u8]) -> Result<SecretPath> {
    let word = std::str::from_utf8(b).ok().and_then(|s| SecretPath::read(s.trim()));
    word.ok_or_else(|| Error::msg(cbb_core::en!("{} holds no path: 8 to 64 letters, digits, - or _", file.display())))
}

/// The words with which a path to this server begins, the present one first; none
/// of a server that answers everybody. It makes one if there is none yet.
pub fn paths(door: &Door, dir: &Path) -> Result<Vec<SecretPath>> {
    match door {
        Door::Open => return Ok(Vec::new()),
        Door::Named(words) => return Ok(words.clone()),
        Door::Own => {}
    }
    private_dir(dir).map_err(|e| Error::with(cbb_core::en!("cannot make the folder {}", dir.display()), e))?;
    let (file, old) = (dir.join(PATH), dir.join(OLD));
    let made = read_or_make(&file, || Ok(SecretPath::of(&random_bytes()).word().as_bytes().to_vec()))?;
    let mut all = vec![word(&file, &made)?];
    match fs::read(&old) {
        Ok(b) => all.push(word(&old, &b)?),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(Error::with(cbb_core::en!("cannot read {}", old.display()), e)),
    }
    Ok(all)
}

/// The link of the server that `place` reaches from the internet: its name or
/// address, with a port or without. It makes nothing, as another user than the
/// server's may ask.
pub fn link(s: &Settings, dir: &Path, place: &str) -> Result<String> {
    let ready = |name: &str| {
        let there = dir.join(name).try_exists();
        match there.map_err(|e| Error::with(cbb_core::en!("cannot read {}", dir.display()), e))? {
            true => Ok(()),
            false => Err(Error::msg(cbb_core::en!("the server has no link before its first start: start it once"))),
        }
    };
    let port = if matches!(s.front, Front::Behind(_)) { WEB } else { s.listen.port() };
    let address = Address::typed(place).or_else(|_| Address::typed(&format!("{place}:{port}")));
    let address = address.map_err(|_| Error::msg(cbb_core::en!("{} is no name or address of a server", place)))?;
    let key = match &s.front {
        Front::Tls(Keys::Own) => {
            ready("key.p8")?;
            Some(Tls::load(Keys::Own, dir).wrap(cbb_core::en!("cannot read the server's key"))?.key())
        }
        // The certificate is one of a public CA, and its key may change.
        _ => None,
    };
    if s.door == Door::Own {
        ready(PATH)?;
    }
    let path = paths(&s.door, dir)?.into_iter().next();
    Ok(Address { path, key, ..address }.link())
}

/// Has the server make another path at its next start. The present one goes on
/// opening it, for the devices that sleep, until its file is gone.
pub fn new_path(s: &Settings, dir: &Path) -> Result<()> {
    if s.door != Door::Own {
        return Err(Error::msg(cbb_core::en!("the settings name the path of this server: change it there")));
    }
    let (file, old) = (dir.join(PATH), dir.join(OLD));
    fs::rename(&file, &old).map_err(|e| Error::with(cbb_core::en!("cannot move {}", file.display()), e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk::tests::Folder;

    #[test]
    fn a_link_leads_to_the_server() {
        let (f, mut s) = (Folder::new(), Settings::own());
        assert!(link(&s, &f.0, "a").unwrap_err().to_string().contains("start it once"), "nothing is made");
        assert!(!f.0.exists());
        let first = paths(&s.door, &f.0).unwrap();
        Tls::load(Keys::Own, &f.0).unwrap();
        let read = |s: &Settings, place: &str| Address::from_link(&link(s, &f.0, place).unwrap()).unwrap();
        let a = read(&s, "server.example");
        assert_eq!((a.to_string().as_str(), a.path.as_ref()), ("server.example:8765", first.first()));
        assert!(a.key.is_some() && first.len() == 1);
        assert_eq!(read(&s, "[2001:db8::7]:1").to_string(), "[2001:db8::7]:1");
        assert!(link(&s, &f.0, "a b").is_err());
        // Another path, and the one before it still opens.
        new_path(&s, &f.0).unwrap();
        let both = paths(&s.door, &f.0).unwrap();
        assert!(both.len() == 2 && both[1] == first[0] && both[0] != first[0]);
        assert_eq!(read(&s, "a").path.as_ref(), both.first());
        // Behind a web server the certificate is a public one.
        s.front = Front::Behind("x-source".into());
        let a = read(&s, "server.example");
        assert_eq!((a.to_string().as_str(), a.key), ("server.example:443", None));
        s.door = Door::Open;
        assert_eq!(link(&s, &f.0, "a").unwrap(), "cbb://server?addr=a%3A443");
        assert!(new_path(&s, &f.0).is_err());
        fs::write(f.0.join(OLD), "short").unwrap();
        assert!(paths(&Door::Own, &f.0).unwrap_err().to_string().contains("path.old holds no path"));
    }
}
