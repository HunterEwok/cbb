// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package winpaste

import (
	"strings"
	"unsafe"

	"golang.org/x/sys/windows"

	"github.com/HunterEwok/cbb/internal/connector"
)

var (
	procGetGUIThreadInfo   = user32.NewProc("GetGUIThreadInfo")
	procGetClassNameW      = user32.NewProc("GetClassNameW")
	procGetWindowLongPtrW  = user32.NewProc("GetWindowLongPtrW")
	procSendMessageTimeout = user32.NewProc("SendMessageTimeoutW")
)

const (
	wmGetText       = 0x000D
	wmGetTextLength = 0x000E
	smtoAbortIfHung = 0x0002
	gwlStyle        = ^uintptr(15) // GWL_STYLE, -16
	esPassword      = 0x0020
	// fieldTimeoutMs is how long a window has to answer a read.
	fieldTimeoutMs = 200
	// maxField is the most text a field is read for: a longer one counts
	// as one that cannot be read.
	maxField = 1 << 20
)

// guiThreadInfo is GUITHREADINFO.
type guiThreadInfo struct {
	size               uint32
	flags              uint32
	active, focus      windows.HWND
	capture, menuOwner windows.HWND
	moveSize, caret    windows.HWND
	caretRect          [4]int32
}

// textClasses are the window classes of the system's own text fields, which
// answer WM_GETTEXT with their text, even to another process. Browsers,
// WinUI and most toolkits draw their fields themselves and are not read.
var textClasses = map[string]bool{
	"edit": true, "richedit20w": true, "richedit50w": true, "richeditd2dpt": true,
}

// field reads the text field with the keyboard's focus in the foreground
// window (connector.Field).
type field struct{}

// Focused returns the focused field's text, where it is one of the system's
// own text fields; a password field's text is never read.
func (field) Focused() (string, bool, bool) {
	fg := windows.GetForegroundWindow()
	if fg == 0 {
		return "", false, false
	}
	tid, _ := windows.GetWindowThreadProcessId(fg, nil)
	gi := guiThreadInfo{}
	gi.size = uint32(unsafe.Sizeof(gi))
	if ok, _, _ := procGetGUIThreadInfo.Call(uintptr(tid), uintptr(unsafe.Pointer(&gi))); ok == 0 || gi.focus == 0 {
		return "", false, false
	}
	var cls [64]uint16
	if n, _, _ := procGetClassNameW.Call(uintptr(gi.focus), uintptr(unsafe.Pointer(&cls[0])), uintptr(len(cls))); n == 0 ||
		!textClasses[strings.ToLower(windows.UTF16ToString(cls[:n]))] {
		return "", false, false
	}
	if style, _, _ := procGetWindowLongPtrW.Call(uintptr(gi.focus), gwlStyle); style&esPassword != 0 {
		return "", false, true
	}
	var n uintptr
	if ok, _, _ := procSendMessageTimeout.Call(uintptr(gi.focus), wmGetTextLength, 0, 0, smtoAbortIfHung, fieldTimeoutMs, uintptr(unsafe.Pointer(&n))); ok == 0 || n > maxField {
		return "", false, false
	}
	buf := make([]uint16, n+1)
	var got uintptr
	if ok, _, _ := procSendMessageTimeout.Call(uintptr(gi.focus), wmGetText, n+1, uintptr(unsafe.Pointer(&buf[0])), smtoAbortIfHung, fieldTimeoutMs, uintptr(unsafe.Pointer(&got))); ok == 0 {
		return "", false, false
	}
	return windows.UTF16ToString(buf[:min(got, n)]), true, false
}

// foregroundRemote reports whether the foreground window belongs to a
// program that shows another computer's screen or a virtual machine.
func foregroundRemote() bool {
	fg := windows.GetForegroundWindow()
	if fg == 0 {
		return false
	}
	var pid uint32
	if _, err := windows.GetWindowThreadProcessId(fg, &pid); err != nil || pid == 0 {
		return false
	}
	p, err := windows.OpenProcess(windows.PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
	if err != nil {
		return false
	}
	defer func() { _ = windows.CloseHandle(p) }()
	var name [windows.MAX_PATH]uint16
	n := uint32(len(name))
	if err := windows.QueryFullProcessImageName(p, 0, &name[0], &n); err != nil {
		return false
	}
	return connector.RemoteApp(windows.UTF16ToString(name[:n]))
}
