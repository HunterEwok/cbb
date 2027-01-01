// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! SF: the person chooses the device that gets the files another app shared.
//! It asks the engine nothing: FL sends them.

use cbb_api::v1::screen::{self, Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::send_screen::{Row, Step};
use cbb_api::v1::{self as api};

use crate::names::{self, sf as name};
use crate::{Known, files};

#[derive(Debug)]
pub struct Send {
    files: api::ScreenFiles,
    devices: Vec<Row>,
    step: Step,
    gone: bool,
    version: u64,
    drawn: Option<api::Screen>,
}

impl Send {
    pub fn open(mut files: api::ScreenFiles, known: &Known) -> Send {
        files::only_files(&mut files);
        let devices = known.takes.clone();
        Send { files, devices, step: Step::Choose, gone: false, version: 0, drawn: None }
    }

    /// The files with their device, once the person chose one.
    pub fn press(&mut self, p: &api::ScreenPress) -> Option<api::ScreenFiles> {
        let Some(With::Device(to)) = &p.with else { return None };
        let can =
            self.can() && self.devices.iter().any(|r| r.can && r.device.as_ref().is_some_and(|d| d.id == to.device));
        if p.button != name::DEVICE || !can {
            return None;
        }
        self.step = Step::Goes;
        Some(api::ScreenFiles { device: to.device.clone(), ..self.files.clone() })
    }

    /// The group changed.
    pub fn state(&mut self, known: &Known) {
        self.devices.clone_from(&known.takes);
    }

    pub fn gone(&mut self, gone: bool) {
        self.gone = gone;
    }

    fn can(&self) -> bool {
        self.step == Step::Choose && !self.gone && self.devices.iter().any(|r| r.can)
    }

    /// The screen, when it is another one than the app has.
    pub fn shown(&mut self) -> Option<api::Screen> {
        let chooses = self.step == Step::Choose;
        let content = api::SendScreen {
            step: self.step as i32,
            lot: self.files.lot.clone(),
            sum: Some(files::sum(&self.files.parts)),
            devices: if chooses { self.devices.clone() } else { Vec::new() },
        };
        let button = Button { name: name::DEVICE.into(), can: self.can(), confirm: false };
        let mut screen = api::Screen {
            name: names::SF.into(),
            version: self.version,
            buttons: if chooses { vec![button] } else { Vec::new() },
            problem: None,
            wait: (chooses && self.gone).then_some(screen::Wait { what: What::Engine as i32 }),
            now: String::new(),
            content: Some(Content::Send(content)),
        };
        if self.drawn.as_ref() == Some(&screen) {
            return None;
        }
        self.version += 1;
        screen.version = self.version;
        self.drawn = Some(screen.clone());
        Some(screen)
    }
}
