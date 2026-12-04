module github.com/HunterEwok/cbb/apps/desktop

go 1.27.3

toolchain go1.27.4

require (
	github.com/HunterEwok/cbb v0.0.0
	github.com/coder/websocket v1.8.15
	github.com/godbus/dbus/v5 v5.2.2
	github.com/wailsapp/wails/v3 v3.2.0-nightly.20261123
	golang.org/x/sys v0.50.0
	rsc.io/qr v0.2.0
)

require (
	git.sr.ht/~jackmordaunt/go-toast/v2 v2.0.3 // indirect
	github.com/cloudflare/circl v1.6.5 // indirect
	github.com/ebitengine/purego v0.11.1 // indirect
	github.com/go-ole/go-ole v1.3.0 // indirect
	golang.org/x/crypto v0.59.0 // indirect
	golang.org/x/term v0.48.0 // indirect
)

// The app speaks the service's control socket with the service's own code.
replace github.com/HunterEwok/cbb => ../..

// Wails asks for godbus 5.2.2, and godbus 5.2.0 to 5.2.4 stop the program
// on a message with an array of file descriptors, which any peer on the
// session bus may send (.github/dependabot.yml); 5.1.0, as the service
// uses, has the same API. Drop this once a fixed 5.2 is out.
replace github.com/godbus/dbus/v5 => github.com/godbus/dbus/v5 v5.1.0
