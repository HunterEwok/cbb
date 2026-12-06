// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command cbb-desktop is the tray app for Windows and Linux: a tray item and
// a window over the cbb service, in the Glass design of the phone apps
// (docs/apps.md, "The tray app"). The service and its clipboard agent keep
// syncing without it.
package main

import (
	"embed"
	_ "embed"
	"log"
	"runtime"

	"github.com/wailsapp/wails/v3/pkg/application"
	"github.com/wailsapp/wails/v3/pkg/events"
	"github.com/wailsapp/wails/v3/pkg/services/notifications"
)

//go:embed all:frontend
var assets embed.FS

//go:embed icon.png
var icon []byte

func main() {
	desk := NewDesk()
	// Launching cbb-desktop again opens the window of the one running.
	app := newApp(desk, &application.SingleInstanceOptions{
		UniqueID: "tools.cbb.desktop",
		OnSecondInstanceLaunch: func(application.SecondInstanceData) {
			desk.Open()
		},
	})
	go desk.watch()
	if err := app.Run(); err != nil {
		log.Fatal(err)
	}
}

// newApp makes the app around desk: the window, hidden until opened, the
// tray item and the system's notifications; single keeps it to one
// running copy.
func newApp(desk *Desk, single *application.SingleInstanceOptions) *application.App {
	notes := notifications.New()
	app := application.New(application.Options{
		Name:           "CBB",
		Description:    "One clipboard for the devices of your home",
		Icon:           icon,
		Services:       []application.Service{application.NewService(desk), application.NewService(notes)},
		Assets:         application.AssetOptions{Handler: application.BundledAssetFileServer(assets)},
		SingleInstance: single,
	})
	desk.app = app
	desk.notes = systemNotes{notes}
	notes.OnNotificationResponse(func(r notifications.NotificationResult) {
		if r.Error != nil {
			log.Printf("notification: %v", r.Error)
			return
		}
		why, _ := r.Response.UserInfo["why"].(string)
		id, _ := r.Response.UserInfo["notice"].(string)
		if r.Response.ActionIdentifier == refusalAllow {
			go desk.Lift(why, id)
		} else {
			desk.Open()
		}
	})
	app.Event.OnApplicationEvent(events.Common.ApplicationStarted, func(*application.ApplicationEvent) {
		if err := notes.RegisterNotificationCategory(notifications.NotificationCategory{
			ID: refusalCategory, Actions: []notifications.NotificationAction{{ID: refusalAllow, Title: desk.T("Allow")}},
		}); err != nil {
			log.Printf("notifications: %v", err)
		}
	})

	window := app.Window.NewWithOptions(application.WebviewWindowOptions{
		Name:      "main",
		Title:     "CBB",
		Width:     920,
		Height:    640,
		MinWidth:  520,
		MinHeight: 420,
		URL:       "/",
		Hidden:    true,
	})
	// Closing the window keeps the tray item.
	window.RegisterHook(events.Common.WindowClosing, func(e *application.WindowEvent) {
		window.Hide()
		e.Cancel()
	})
	desk.window = window

	tray := app.SystemTray.New()
	setTrayIcon(tray, "tray")
	tray.SetTooltip("CBB")
	if runtime.GOOS == "linux" {
		// Wails names the StatusNotifierItem (its title and tooltip) after
		// the label it has when the tray starts, else "Wails", and does not
		// pass a later tooltip on there yet.
		tray.SetLabel("CBB")
	}
	tray.OnClick(desk.Open)
	desk.tray = tray
	desk.updateTray()
	// The start window, after the install and while this computer is in
	// no group.
	app.Event.OnApplicationEvent(events.Common.ApplicationStarted, func(*application.ApplicationEvent) { go desk.openIfNoGroup() })
	return app
}

// systemNotes are the system's notifications through Wails.
type systemNotes struct {
	s *notifications.NotificationService
}

func (n systemNotes) send(id, body string, allow bool, data map[string]any) error {
	o := notifications.NotificationOptions{ID: id, Title: "CBB", Body: body, Data: data}
	if !allow {
		return n.s.SendNotification(o)
	}
	o.CategoryID = refusalCategory
	return n.s.SendNotificationWithActions(o)
}

func (n systemNotes) remove(id string) {
	if err := n.s.RemoveDeliveredNotification(id); err != nil {
		log.Printf("notification: %v", err)
	}
}
