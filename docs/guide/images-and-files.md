<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Images, files and formatted text

For anyone who copies more than plain text. On this page, you learn what goes to all your devices, how to
send files to one of them, where they land, and how to change size limits.

A text you copy goes to all your devices, with its formatting. An image or a file goes only to the device you
send it to: large content does not travel to devices that do not need it. Everything is encrypted end to end
([How it works](how-it-works.md#what-happens-when-you-copy)).

## What goes where

| Content | Computers with a desktop | Phones | Computers and small devices without a desktop |
|---|---|---|---|
| **Formatted text** (HTML from a browser or office app) | Pasted with formatting (up to 1 MiB of HTML) | Pasted as plain text | Plain text |
| **An image or files that you copy** | Stay on the device where you copied them | Stay on the phone | Stay on the device |
| **Files that you send to a device** | Saved in the folder `CBB` in your downloads folder | A phone does not take or send files yet | Wait until you run `cbb paste -o DIR` |
| **Files that you paste on a device** (`cbb paste -on DEVICE FILE`) | Pasted into the focused app | Not taken | Not taken |

Cutting files in a file manager is treated as a copy: Connect Beyond Borders never deletes source
files on any device. When a desktop clipboard contains both text and an image without separate
file selection, the text goes to your group.

## Send and save from a phone

A phone sends texts: choose **Share > Connect Beyond Borders** in another app. It does not send files to a device or
take them yet.

## Send and save from the command line

Run these commands on any computer or small device without `sudo`. Both devices have to be connected, on one
network or by a [server of your own](over-the-internet.md#a-server-of-your-own): `cbb.tools` passes no files.

1. **Send files and folders to a device:**

   ```sh
   cbb send -on DEVICE photo.jpg notes/
   ```

   **Result:** The command prints `Delivered to DEVICE.` once the device has them all, or the reason why not. When
   the connection breaks for a moment, the transfer goes on where it stopped.

2. **Save them on a device without a desktop:**

   ```sh
   cbb paste -o ~/Downloads
   ```

   **Result:** `cbb` writes the files that other devices sent here, or with none the images or files of this computer's
   clipboard, by their names (or `image.png`, `image.jpg`, `image.gif`, or `clipboard.html` for clipboard data),
   and prints each top-level path it created. It never overwrites existing files and makes nothing
   executable.

3. **Send a text with formatting to the group:**

   ```sh
   cbb copy -type html -text "Hello" hello.html
   ```

## Change size limits

The device that takes the files decides: 100 MiB at once by default, from 1 MiB to 1 GiB.

```sh
cbb config
```

This shows the limit. To change it, for example to 250 MiB:

```sh
cbb config max-copy 250MiB
```

**Result:** The device applies the new limit immediately. Whoever sends more hears that the files are too large for this
device.

For all copy size and part limits (including the limit of 10,000 files at once), see [Limits and lifetimes](../reference/limits.md#copies).

## Safety

- **Private temporary storage:** On desktop computers, the clipboard agent unpacks received files
  into a private folder inside your user cache (`~/.cache/cbb/received` on Linux and FreeBSD,
  `~/Library/Caches/cbb/received` on macOS, `%LocalAppData%\cbb\received` on Windows) readable
  only by your user, and deletes older copy folders 10 minutes after a newer copy arrives.
- **Download warnings:** Received files are never marked executable. macOS adds the
  `com.apple.quarantine` attribute and Windows adds the Mark of the Web (`Zone.Identifier`) so the
  operating system warns before opening a received program.
- **Safe filenames:** Connect Beyond Borders sanitizes filenames across operating systems and
  skips symbolic links and special files inside copied folders.
- **Hidden texts:** Formatting is never read for a password or another hidden text; it travels as plain text
  only.
- **Service cache:** The background service keeps files on their way encrypted in its state directory, under a key that
  is only in memory. It removes them once they are saved, and on every restart.
