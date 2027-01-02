// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"image"
	"image/draw"
	"image/png"
	"os"
)

const (
	windowsIcons = "apps/windows/App/Assets/"
	// The Linux app's icon in the menu and in its window.
	linuxIcon = "apps/linux/cbb.png"
)

var (
	// The sizes that Windows shows a program's icon at.
	windowsSizes = []int{16, 20, 24, 32, 40, 48, 64, 256}
	// The images of the app's package at twice the scale, which the system
	// makes smaller itself, and the icon in the window.
	windowsImages = map[string]int{
		"Square150x150Logo.scale-200.png": 300,
		"Square44x44Logo.scale-200.png":   88,
		"StoreLogo.scale-200.png":         100,
		// Without a plate behind it in the taskbar.
		"Square44x44Logo.targetsize-48_altform-unplated.png": 48,
		"cbb.png": 128,
	}
)

// windowsOutputs returns the icons of the Windows app and the Linux one, by path.
func windowsOutputs() (map[string][]byte, error) {
	f, err := os.Open("apps/design/icon/light.png")
	if err != nil {
		return nil, err
	}
	defer func() { _ = f.Close() }() // read only
	drawing, err := png.Decode(f)
	if err != nil {
		return nil, err
	}
	const side = 824
	square := macSquare(compose(drawing, paper, side, 0.78))
	full := image.NewRGBA(image.Rect(0, 0, side, side))
	margin := (square.Bounds().Dx() - side) / 2
	draw.Draw(full, full.Bounds(), square, image.Pt(margin, margin), draw.Src)
	out := map[string][]byte{}
	for name, size := range windowsImages {
		out[windowsIcons+name] = encode(shrink(full, size))
	}
	out[linuxIcon] = encode(shrink(full, 256))
	var images []image.Image
	for _, size := range windowsSizes {
		images = append(images, shrink(full, size))
	}
	out[windowsIcons+"cbb.ico"], err = packICO(images)
	return out, err
}
