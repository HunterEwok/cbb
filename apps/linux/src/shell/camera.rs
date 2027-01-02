// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The camera that reads QR codes, through GStreamer, which every desktop
//! with GTK brings. The app loads it when the camera opens and starts without
//! it: then a code goes in as text.

use std::cell::RefCell;
use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
use std::os::fd::OwnedFd;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use cbb_desk::{Later, qr};
use futures_channel::mpsc;
use futures_util::StreamExt;
use gtk::prelude::*;
use gtk::{gdk, glib};

use super::stage::Camera;
use crate::guard::guard;

const WIDE: usize = 640;
const TALL: usize = 480;

/// Where the pictures come from: elements of GStreamer, the one to try first
/// before the others, and what has to stay open for them.
#[derive(Default)]
pub struct Sources {
    pub elements: Vec<String>,
    pub keeps: Option<OwnedFd>,
}

/// Asks for the sources when the camera opens; why there are none.
pub type Opens = Box<dyn Fn() -> Later<Result<Sources, String>>>;

/// A camera is at this computer, and something that reads it.
pub fn is_there() -> bool {
    any() && library().is_ok()
}

#[cfg(not(feature = "inside"))]
fn any() -> bool {
    let videos = || std::fs::read_dir("/dev").into_iter().flatten().flatten();
    videos().any(|f| f.file_name().as_encoded_bytes().starts_with(b"video"))
}

/// In a sandbox the desktop knows it.
#[cfg(feature = "inside")]
fn any() -> bool {
    static THERE: OnceLock<bool> = OnceLock::new();
    *THERE.get_or_init(|| super::portal::property("Camera", "IsCameraPresent").and_then(|v| v.get()) == Some(true))
}

#[cfg(not(feature = "inside"))]
fn sources() -> Later<Result<Sources, String>> {
    let elements = ["autovideosrc", "v4l2src"].map(str::to_owned).to_vec();
    Box::pin(std::future::ready(Ok(Sources { elements, keeps: None })))
}

/// The desktop asks the person, and gives a way to the camera alone.
#[cfg(feature = "inside")]
fn sources() -> Later<Result<Sources, String>> {
    use std::os::fd::AsRawFd;

    use super::portal::{ask, bus, call};
    Box::pin(async {
        let asks = async {
            let bus = bus().await?;
            ask(&bus, "Camera", "AccessCamera", Vec::new(), None, glib::VariantDict::new(None)).await?;
            let options = glib::VariantDict::new(None).end();
            call(&bus, "Camera", "OpenPipeWireRemote", glib::Variant::tuple_from_iter([options]), None).await
        };
        let (_, fd) = asks.await.map_err(|e| e.to_string())?;
        let fd = fd.ok_or("the portal gave no way to the camera")?;
        Ok(Sources { elements: vec![format!("pipewiresrc fd={}", fd.as_raw_fd())], keeps: Some(fd) })
    })
}

/// A view that runs the camera as long as it shows. `fails` tells why it does not.
pub fn view(fails: impl Fn(&str) + 'static) -> Camera {
    of(Box::new(sources), fails)
}

/// The same with the pictures of other sources.
pub fn of(opens: Opens, fails: impl Fn(&str) + 'static) -> Camera {
    let (opens, fails) = (Rc::new(opens), Rc::new(fails));
    Rc::new(move |reads| {
        let picture = gtk::Picture::builder().content_fit(gtk::ContentFit::Cover).can_shrink(true).build();
        let running: Rc<RefCell<Option<Running>>> = Rc::default();
        let (starts, opens, fails) = (running.clone(), opens.clone(), fails.clone());
        picture.connect_map(move |picture| {
            *starts.borrow_mut() = Some(Running::start(picture, opens(), reads.clone(), fails.clone()));
        });
        picture.connect_unmap(move |_| _ = running.take());
        picture.upcast()
    })
}

/// What the camera's thread tells.
enum Came {
    Picture(Vec<u8>, Vec<String>),
    Failed(String),
}

/// A camera at work, until this goes.
struct Running(Arc<AtomicBool>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

impl Running {
    fn start(
        picture: &gtk::Picture,
        sources: Later<Result<Sources, String>>,
        reads: Rc<dyn Fn(&str)>,
        fails: Rc<dyn Fn(&str)>,
    ) -> Running {
        let over = Arc::new(AtomicBool::new(false));
        let (shows, ends) = (picture.downgrade(), over.clone());
        glib::spawn_future_local(async move {
            let sources = match sources.await {
                Ok(sources) => sources,
                Err(why) => return fails(&why),
            };
            // While one picture waits to be shown the others go by.
            let (tell, mut told) = mpsc::channel(0);
            let gone = ends.clone();
            std::thread::spawn(move || runs(&sources, &gone, tell));
            while let Some(came) = told.next().await {
                let Some(picture) = shows.upgrade().filter(|_| !ends.load(Ordering::Relaxed)) else { return };
                match came {
                    Came::Picture(pixels, texts) => {
                        let bytes = glib::Bytes::from_owned(pixels);
                        let format = gdk::MemoryFormat::R8g8b8x8;
                        let (wide, tall) = (WIDE as i32, TALL as i32);
                        picture.set_paintable(Some(&gdk::MemoryTexture::new(wide, tall, format, &bytes, WIDE * 4)));
                        texts.iter().for_each(|text| guard(|| reads(text)));
                    }
                    Came::Failed(why) => fails(&why),
                }
            }
        });
        Running(over)
    }
}

/// The camera's thread.
fn runs(sources: &Sources, over: &AtomicBool, mut tell: mpsc::Sender<Came>) {
    let gone = || over.load(Ordering::Relaxed);
    let Err(why) = run(&sources.elements, &gone, |came| _ = tell.try_send(came)) else { return };
    // The last word waits for its turn.
    let mut why = Some(Came::Failed(why));
    while let Some(last) = why.take().filter(|_| !gone()) {
        if let Err(back) = tell.try_send(last)
            && back.is_full()
        {
            why = Some(back.into_inner());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}

/// Runs the first source that works until `gone`; why none of them does.
fn run(sources: &[String], gone: &dyn Fn() -> bool, mut tells: impl FnMut(Came)) -> Result<(), String> {
    let gst = library().as_ref().map_err(Clone::clone)?;
    let mut why = Vec::new();
    for source in sources {
        match gst.play(source, gone, &mut tells) {
            Ok(()) => return Ok(()),
            Err(e) => why.push(format!("{source}: {e}")),
        }
    }
    Err(why.join("\n"))
}

/// The light of each pixel, by which a code is read.
fn gray(pixels: &[u8]) -> Vec<u8> {
    let light = |p: &[u8; 4]| ((u32::from(p[0]) * 77 + u32::from(p[1]) * 150 + u32::from(p[2]) * 29) >> 8) as u8;
    pixels.as_chunks().0.iter().map(light).collect()
}

// MARK: GStreamer

/// A thing of GStreamer, by its address.
type Thing = *mut c_void;

const PLAYING: c_int = 4;
const NULL: c_int = 1;
/// A change of the state that failed.
const FAILURE: c_int = 0;
const MESSAGE_ERROR: c_uint = 1 << 1;
/// In nanoseconds: how long a picture is waited for before the camera looks whether it is to stop.
const PATIENCE: u64 = 200_000_000;
/// So many times without a picture it does not work.
const TRIES: u32 = 50;

/// The functions of libgstreamer-1.0 and libgstapp-1.0 that the camera takes.
struct Gst {
    parse: unsafe extern "C" fn(*const c_char, *mut *mut glib::ffi::GError) -> Thing,
    by_name: unsafe extern "C" fn(Thing, *const c_char) -> Thing,
    set_state: unsafe extern "C" fn(Thing, c_int) -> c_int,
    bus: unsafe extern "C" fn(Thing) -> Thing,
    pop: unsafe extern "C" fn(Thing, c_uint) -> Thing,
    parse_error: unsafe extern "C" fn(Thing, *mut *mut glib::ffi::GError, *mut *mut c_char),
    pull: unsafe extern "C" fn(Thing, u64) -> Thing,
    buffer: unsafe extern "C" fn(Thing) -> Thing,
    extract: unsafe extern "C" fn(Thing, usize, *mut u8, usize) -> usize,
    unref: unsafe extern "C" fn(Thing),
    unref_mini: unsafe extern "C" fn(Thing),
}

fn library() -> &'static Result<Gst, String> {
    static LIBRARY: OnceLock<Result<Gst, String>> = OnceLock::new();
    LIBRARY.get_or_init(|| Gst::load(Path::new("libgstreamer-1.0.so.0"), Path::new("libgstapp-1.0.so.0")))
}

impl Gst {
    fn load(core: &Path, app: &Path) -> Result<Gst, String> {
        let (core, app) = (open(core)?, open(app)?);
        // SAFETY: each name is a function of GStreamer 1.0 of this type, which no release of 1.x changes.
        unsafe {
            let init: unsafe extern "C" fn(*mut c_int, *mut *mut *mut c_char, *mut *mut glib::ffi::GError) -> c_int =
                find(core, c"gst_init_check")?;
            let mut error = null_mut();
            if init(null_mut(), null_mut(), &raw mut error) == 0 {
                return Err(taken(error));
            }
            Ok(Gst {
                parse: find(core, c"gst_parse_launch")?,
                by_name: find(core, c"gst_bin_get_by_name")?,
                set_state: find(core, c"gst_element_set_state")?,
                bus: find(core, c"gst_element_get_bus")?,
                pop: find(core, c"gst_bus_pop_filtered")?,
                parse_error: find(core, c"gst_message_parse_error")?,
                pull: find(app, c"gst_app_sink_try_pull_sample")?,
                buffer: find(core, c"gst_sample_get_buffer")?,
                extract: find(core, c"gst_buffer_extract")?,
                unref: find(core, c"gst_object_unref")?,
                unref_mini: find(core, c"gst_mini_object_unref")?,
            })
        }
    }

    /// Shows what the source gives until `gone`; why it gives nothing.
    fn play(&self, source: &str, gone: &dyn Fn() -> bool, tells: &mut dyn FnMut(Came)) -> Result<(), String> {
        let line = format!(
            "{source} ! videoconvert ! videoscale ! \
             video/x-raw,format=RGBx,width={WIDE},height={TALL},pixel-aspect-ratio=1/1 ! \
             appsink name=eye max-buffers=1 drop=true sync=false"
        );
        let line = CString::new(line).map_err(|e| e.to_string())?;
        // SAFETY: the calls are those of GStreamer's own documentation, each thing is given back once, and the
        // pipeline stops before it goes.
        unsafe {
            let mut error = null_mut();
            let pipeline = (self.parse)(line.as_ptr(), &raw mut error);
            if !error.is_null() || pipeline.is_null() {
                if !pipeline.is_null() {
                    (self.unref)(pipeline);
                }
                return Err(taken(error));
            }
            let eye = (self.by_name)(pipeline, c"eye".as_ptr());
            let bus = (self.bus)(pipeline);
            let ended = if (self.set_state)(pipeline, PLAYING) == FAILURE {
                Err(self.said(bus))
            } else {
                self.watch(eye, bus, gone, tells)
            };
            (self.set_state)(pipeline, NULL);
            for thing in [bus, eye, pipeline] {
                (self.unref)(thing);
            }
            ended
        }
    }

    /// SAFETY: `eye` is the sink of a pipeline that plays, and `bus` its bus.
    unsafe fn watch(
        &self,
        eye: Thing,
        bus: Thing,
        gone: &dyn Fn() -> bool,
        tells: &mut dyn FnMut(Came),
    ) -> Result<(), String> {
        let mut without = 0;
        while !gone() {
            // SAFETY: as the caller says; the sample is given back below.
            let sample = unsafe { (self.pull)(eye, PATIENCE) };
            if sample.is_null() {
                without += 1;
                // SAFETY: the bus is of the pipeline.
                let message = unsafe { (self.pop)(bus, MESSAGE_ERROR) };
                if !message.is_null() {
                    // SAFETY: a message of an error, which `error_of` gives back.
                    return Err(unsafe { self.error_of(message) });
                }
                if without > TRIES {
                    return Err("no picture came".to_owned());
                }
                continue;
            }
            without = 0;
            let mut pixels = vec![0; WIDE * TALL * 4];
            // SAFETY: the buffer lives as long as its sample, and the copy is no longer than `pixels`.
            unsafe {
                (self.extract)((self.buffer)(sample), 0, pixels.as_mut_ptr(), pixels.len());
                (self.unref_mini)(sample);
            }
            let texts = qr::read(&gray(&pixels), WIDE, TALL);
            tells(Came::Picture(pixels, texts));
        }
        Ok(())
    }

    /// Why the pipeline does not start. SAFETY: `bus` is its bus.
    unsafe fn said(&self, bus: Thing) -> String {
        // SAFETY: as the caller says.
        let message = unsafe { (self.pop)(bus, MESSAGE_ERROR) };
        // SAFETY: a message of an error.
        if message.is_null() { "it does not start".to_owned() } else { unsafe { self.error_of(message) } }
    }

    /// SAFETY: `message` is a message of an error, which this gives back.
    unsafe fn error_of(&self, message: Thing) -> String {
        let (mut error, mut more) = (null_mut(), null_mut());
        // SAFETY: both are written by the call and given back here.
        unsafe {
            (self.parse_error)(message, &raw mut error, &raw mut more);
            (self.unref_mini)(message);
            let text = taken(error);
            if more.is_null() {
                return text;
            }
            let details = CStr::from_ptr(more).to_string_lossy().into_owned();
            glib::ffi::g_free(more.cast());
            format!("{text}\n{details}")
        }
    }
}

/// The words of an error, which goes. SAFETY: it is one of GLib's, or null.
unsafe fn taken(error: *mut glib::ffi::GError) -> String {
    if error.is_null() {
        return "no reason was given".to_owned();
    }
    // SAFETY: as the caller says; its message is a string as long as it lives.
    unsafe {
        let text = CStr::from_ptr((*error).message).to_string_lossy().into_owned();
        glib::ffi::g_error_free(error);
        text
    }
}

fn open(library: &Path) -> Result<Thing, String> {
    let name = CString::new(library.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
    // SAFETY: the name ends with a null; the library stays for as long as the app runs.
    let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if handle.is_null() { Err(last_error()) } else { Ok(handle) }
}

/// The function of the library.
///
/// # Safety
///
/// `F` is the type of a function, and of the one that has this name.
unsafe fn find<F: Copy>(library: Thing, name: &CStr) -> Result<F, String> {
    const { assert!(size_of::<F>() == size_of::<Thing>()) };
    // SAFETY: the library is open and the name ends with a null; the caller says that the address is an `F`.
    unsafe {
        let function = libc::dlsym(library, name.as_ptr());
        if function.is_null() { Err(last_error()) } else { Ok(std::mem::transmute_copy(&function)) }
    }
}

fn last_error() -> String {
    // SAFETY: the text is the loader's, good until its next call on this thread.
    unsafe {
        let text = libc::dlerror();
        if text == null::<c_char>().cast_mut() {
            String::new()
        } else {
            CStr::from_ptr(text).to_string_lossy().into_owned()
        }
    }
}

#[cfg(test)]
mod tests;
