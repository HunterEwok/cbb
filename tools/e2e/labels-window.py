#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 HunterEwok
"""A window that copies and pastes for tools/e2e/labels-desktop.sh.

  labels-window.py DIR

It does what DIR/do says, a JSON object, and then removes that file:

  {"say": TEXT}                  shows TEXT to the person, in large letters
  {"clear": 1}                   empties the field
  {"copy": [[TYPE, HEX], ...]}   copies these formats; of the type files, a list of paths
  {"read": 1}                    writes what the clipboard holds to DIR/clipboard, as {TYPE: HEX}

DIR/text has the field's text, DIR/active whether the window has the keyboard.
"""

import json
import os
import sys

import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gdk, Gio, GLib, Gtk

READ = ("text/plain;charset=utf-8", "text/html", "image/png", "text/uri-list", "x-kde-passwordManagerHint")


class Window:
    def __init__(self, app, folder):
        self.folder = folder
        self.label = Gtk.Label(wrap=True, margin_top=12, margin_bottom=12)
        self.field = Gtk.TextView(vexpand=True)
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        box.append(self.label)
        box.append(self.field)
        self.window = Gtk.ApplicationWindow(
            application=app, title="CBB test", default_width=640, default_height=360, child=box
        )
        self.field.get_buffer().connect("changed", lambda *_: self.text())
        self.window.connect("notify::is-active", lambda *_: self.active())
        self.window.present()
        self.text()
        self.active()
        GLib.timeout_add(150, self.work)

    def put(self, name, data):
        path = os.path.join(self.folder, name)
        with open(path + "~", "w", encoding="utf-8") as f:
            f.write(data)
        os.rename(path + "~", path)

    def text(self):
        b = self.field.get_buffer()
        self.put("text", b.get_text(b.get_start_iter(), b.get_end_iter(), True))

    def active(self):
        self.put("active", "yes" if self.window.is_active() else "no")

    def work(self):
        path = os.path.join(self.folder, "do")
        try:
            with open(path, encoding="utf-8") as f:
                todo = json.load(f)
        except FileNotFoundError:
            return True
        if "say" in todo:
            self.label.set_markup(f'<span size="300%">{GLib.markup_escape_text(todo["say"])}</span>')
            self.field.grab_focus()
        if "clear" in todo:
            self.field.get_buffer().set_text("")
        if "copy" in todo:
            self.window.get_clipboard().set_content(Gdk.ContentProvider.new_union([self.offer(*c) for c in todo["copy"]]))
        if "read" in todo:
            self.read()
        os.remove(path)
        return True

    @staticmethod
    def offer(kind, data):
        if kind == "files":
            return Gdk.ContentProvider.new_for_value(Gdk.FileList.new_from_list([Gio.File.new_for_path(p) for p in data]))
        return Gdk.ContentProvider.new_for_bytes(kind, GLib.Bytes.new(bytes.fromhex(data)))

    def read(self):
        clipboard = self.window.get_clipboard()
        left = [t for t in clipboard.get_formats().get_mime_types() or [] if t in READ]
        out = {}

        def following():
            if left:
                clipboard.read_async([left[0]], GLib.PRIORITY_DEFAULT, None, opened)
            else:
                self.put("clipboard", json.dumps(out))

        def opened(_, result):
            try:
                stream, _ = clipboard.read_finish(result)
            except GLib.Error as e:
                out[left.pop(0)] = f"error: {e.message}"
                following()
                return
            memory = Gio.MemoryOutputStream.new_resizable()
            flags = Gio.OutputStreamSpliceFlags.CLOSE_SOURCE | Gio.OutputStreamSpliceFlags.CLOSE_TARGET
            memory.splice_async(stream, flags, GLib.PRIORITY_DEFAULT, None, done)

        def done(memory, result):
            try:
                memory.splice_finish(result)
                out[left.pop(0)] = (memory.steal_as_bytes().get_data() or b"").hex()
            except GLib.Error as e:
                out[left.pop(0)] = f"error: {e.message}"
            following()

        following()


app = Gtk.Application(application_id="tools.cbb.LabelsTest", flags=Gio.ApplicationFlags.NON_UNIQUE)
app.connect("activate", lambda a: setattr(a, "cbb", Window(a, sys.argv[1])))
app.run([])
