// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package pasteboard

import (
	"bytes"
	"compress/zlib"
	"encoding/binary"
	"hash/crc32"
	"image"
	"image/color"
	"image/gif"
	"image/jpeg"
	"image/png"
	"os"
	"path/filepath"
	"runtime"
	"testing"

	"github.com/HunterEwok/cbb/internal/clip"
)

// testImage is 3 by 2 pixels with a transparent and a half-transparent one.
func testImage() *image.NRGBA {
	img := image.NewNRGBA(image.Rect(0, 0, 3, 2))
	img.SetNRGBA(0, 0, color.NRGBA{R: 255, A: 255})
	img.SetNRGBA(1, 0, color.NRGBA{G: 255, A: 255})
	img.SetNRGBA(2, 0, color.NRGBA{B: 255, A: 128})
	img.SetNRGBA(0, 1, color.NRGBA{R: 10, G: 20, B: 30, A: 0})
	img.SetNRGBA(1, 1, color.NRGBA{R: 255, G: 255, B: 255, A: 255})
	img.SetNRGBA(2, 1, color.NRGBA{R: 1, G: 2, B: 3, A: 255})
	return img
}

func samePixels(t *testing.T, got image.Image, want *image.NRGBA) {
	t.Helper()
	if got.Bounds() != want.Bounds() {
		t.Fatalf("bounds %v, want %v", got.Bounds(), want.Bounds())
	}
	for y := range want.Rect.Dy() {
		for x := range want.Rect.Dx() {
			g := color.NRGBAModel.Convert(got.At(x, y)).(color.NRGBA)
			if w := want.NRGBAAt(x, y); g != w {
				t.Errorf("pixel %d,%d = %v, want %v", x, y, g, w)
			}
		}
	}
}

func TestDIBV5RoundTrip(t *testing.T) {
	want := testImage()
	dib := imageDIBV5(want)
	if len(dib) != v5HeaderSize+4*6 {
		t.Fatalf("a DIB of %d bytes", len(dib))
	}
	p, err := dibToPNG(dib)
	if err != nil {
		t.Fatal(err)
	}
	got, err := png.Decode(bytes.NewReader(p))
	if err != nil {
		t.Fatal(err)
	}
	samePixels(t, got, want)
}

// header makes a BITMAPINFOHEADER.
func header(w, h int32, bpp uint16, comp uint32) []byte {
	b := make([]byte, 40)
	le := binary.LittleEndian
	le.PutUint32(b, 40)
	le.PutUint32(b[4:], uint32(w)) //nolint:gosec // G115: test images of a few pixels
	le.PutUint32(b[8:], uint32(h)) //nolint:gosec // G115: test images of a few pixels
	le.PutUint16(b[12:], 1)
	le.PutUint16(b[14:], bpp)
	le.PutUint32(b[16:], comp)
	return b
}

func TestDecodeDIB(t *testing.T) {
	opaque := testImage()
	for i := 3; i < len(opaque.Pix); i += 4 {
		opaque.Pix[i] = 255
	}
	// 24 bits, bottom-up: each row padded to 4 bytes.
	dib := header(3, 2, 24, biRGB)
	for _, y := range []int{1, 0} {
		for x := range 3 {
			c := opaque.NRGBAAt(x, y)
			dib = append(dib, c.B, c.G, c.R)
		}
		dib = append(dib, 0, 0, 0)
	}
	got, err := decodeDIB(dib)
	if err != nil {
		t.Fatal(err)
	}
	samePixels(t, got, opaque)

	// 32 bits, top-down, the fourth byte all zero: opaque.
	dib = header(3, -2, 32, biRGB)
	for y := range 2 {
		for x := range 3 {
			c := opaque.NRGBAAt(x, y)
			dib = append(dib, c.B, c.G, c.R, 0)
		}
	}
	if got, err = decodeDIB(dib); err != nil {
		t.Fatal(err)
	}
	samePixels(t, got, opaque)

	// 32 bits with masks after a plain header, RGBA in that order.
	dib = header(3, -2, 32, biBitfields)
	dib = binary.LittleEndian.AppendUint32(dib, 0x000000FF)
	dib = binary.LittleEndian.AppendUint32(dib, 0x0000FF00)
	dib = binary.LittleEndian.AppendUint32(dib, 0x00FF0000)
	for y := range 2 {
		for x := range 3 {
			c := opaque.NRGBAAt(x, y)
			dib = append(dib, c.R, c.G, c.B, 0)
		}
	}
	if got, err = decodeDIB(dib); err != nil {
		t.Fatal(err)
	}
	samePixels(t, got, opaque)

	// 8 bits with a palette of two colors.
	dib = header(2, 1, 8, biRGB)
	binary.LittleEndian.PutUint32(dib[32:], 2)
	dib = append(dib, 0, 0, 255, 0, 255, 0, 0, 0) // red, blue
	dib = append(dib, 1, 0, 0, 0)
	if got, err = decodeDIB(dib); err != nil {
		t.Fatal(err)
	}
	if c := color.NRGBAModel.Convert(got.At(0, 0)).(color.NRGBA); c != (color.NRGBA{B: 255, A: 255}) {
		t.Errorf("the first palette pixel is %v", c)
	}

	for name, bad := range map[string][]byte{
		"short":      dib[:20],
		"no rows":    header(3, 2, 24, biRGB),
		"compressed": append(header(1, 1, 8, 1), make([]byte, 1024+4)...),
		"too large":  header(1<<16, 1<<16, 32, biRGB),
		"2 bits":     append(header(1, 1, 2, biRGB), make([]byte, 64)...),
	} {
		if _, err := decodeDIB(bad); err == nil {
			t.Errorf("%s: decoded", name)
		}
	}
}

func TestDecodeImage(t *testing.T) {
	var b bytes.Buffer
	_ = png.Encode(&b, testImage())
	img, err := decodeImage(clip.TypePNG, b.Bytes())
	if err != nil {
		t.Fatal(err)
	}
	samePixels(t, img, testImage())
	if _, err := decodeImage(clip.TypeJPEG, b.Bytes()); err == nil {
		t.Error("a PNG decoded as a JPEG")
	}
	if _, err := decodeImage(clip.TypeGIF, b.Bytes()); err == nil {
		t.Error("a PNG decoded as a GIF")
	}
	if _, err := decodeImage("image/webp", b.Bytes()); err == nil {
		t.Error("a WebP decoded")
	}
	b.Reset()
	if err := gif.Encode(&b, testImage(), nil); err != nil {
		t.Fatal(err)
	}
	if img, err = decodeImage(clip.TypeGIF, b.Bytes()); err != nil {
		t.Fatal(err)
	} else if img.Bounds() != testImage().Bounds() {
		t.Errorf("the GIF's frame is %v", img.Bounds())
	}
}

// A header of 41 to 55 bytes cannot hold color masks: it is refused, not
// read past its end.
func TestDecodeDIBShortHeaderWithMasks(t *testing.T) {
	for _, comp := range []uint32{biBitfields, biAlphaBitfields} {
		for hs := 41; hs < 56; hs++ {
			for _, extra := range []int{0, 4, 16} {
				dib := make([]byte, hs+extra)
				le := binary.LittleEndian
				le.PutUint32(dib, uint32(hs))
				le.PutUint32(dib[4:], 1)
				le.PutUint32(dib[8:], 1)
				le.PutUint16(dib[14:], 32)
				le.PutUint32(dib[16:], comp)
				// The masks are three words, four with alpha, and lie inside the header.
				n := 3
				if comp == biAlphaBitfields {
					n = 4
				}
				_, err := decodeDIB(dib)
				if short := hs < 40+4*n; short && err == nil {
					t.Errorf("comp %d, header %d, %d more bytes: decoded", comp, hs, extra)
				}
			}
		}
	}
}

func FuzzDecodeDIB(f *testing.F) {
	f.Add(imageDIBV5(testImage()))
	f.Add(header(1, 1, 32, biBitfields))
	f.Fuzz(func(t *testing.T, dib []byte) {
		if len(dib) > 1<<16 {
			return
		}
		_, _ = decodeDIB(dib)
	})
}

// An image is refused by its size before it is decoded, whatever its file's
// size: a solid PNG of a few hundred KB can hold billions of pixels.
func TestDecodeImageBudget(t *testing.T) {
	// A palette image of one color, one bit a pixel: its rows compress to
	// almost nothing. Written row by row, not encoded from an image of
	// 16384 by 16384 pixels in memory.
	big := func(w, h int) []byte { return rawPNG(t, w, h, 1, 3, nil) }
	for name, d := range map[string][2]int{"16384 square": {16384, 16384}, "wide": {1 << 18, 1 << 10}} {
		data := big(d[0], d[1])
		if len(data) > 1<<20 {
			t.Fatalf("%s: the PNG has %d bytes", name, len(data))
		}
		if _, err := decodeImage(clip.TypePNG, data); err == nil {
			t.Errorf("%s: decoded", name)
		}
	}
	if _, err := decodeImage(clip.TypePNG, big(4096, 2160)); err != nil {
		t.Errorf("a 4K screenshot: %v", err)
	}
	// A photo of 48 megapixels fits.
	var photo bytes.Buffer
	if err := jpeg.Encode(&photo, image.NewYCbCr(image.Rect(0, 0, 8000, 6000), image.YCbCrSubsampleRatio444), nil); err != nil {
		t.Fatal(err)
	}
	if _, err := decodeImage(clip.TypeJPEG, photo.Bytes()); err != nil {
		t.Errorf("a 48-megapixel photo: %v", err)
	}
}

// rawPNG is a PNG of w by h zero pixels of the given bit depth and color
// type, with a tRNS chunk when trns is not nil.
func rawPNG(t *testing.T, w, h int, depth, colorType byte, trns []byte) []byte {
	chunk := func(b *bytes.Buffer, typ string, d []byte) {
		_ = binary.Write(b, binary.BigEndian, uint32(len(d))) //nolint:gosec // G115: test images of a few pixels
		b.WriteString(typ)
		b.Write(d)
		_ = binary.Write(b, binary.BigEndian, crc32.ChecksumIEEE(append([]byte(typ), d...)))
	}
	var out bytes.Buffer
	out.WriteString("\x89PNG\r\n\x1a\n")
	ihdr := make([]byte, 13)
	binary.BigEndian.PutUint32(ihdr, uint32(w))     //nolint:gosec // G115: test images of a few pixels
	binary.BigEndian.PutUint32(ihdr[4:], uint32(h)) //nolint:gosec // G115: test images of a few pixels
	ihdr[8], ihdr[9] = depth, colorType
	chunk(&out, "IHDR", ihdr)
	if colorType == 3 {
		chunk(&out, "PLTE", []byte{0, 0, 0})
	}
	if trns != nil {
		chunk(&out, "tRNS", trns)
	}
	channels := map[byte]int{0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[colorType]
	var z bytes.Buffer
	zw := zlib.NewWriter(&z)
	row := make([]byte, 1+w*channels*int(depth)/8)
	for range h {
		_, _ = zw.Write(row)
	}
	if err := zw.Close(); err != nil {
		t.Fatal(err)
	}
	chunk(&out, "IDAT", z.Bytes())
	chunk(&out, "IEND", nil)
	return out.Bytes()
}

// pixBytes is what a decoded image's pixels take.
func pixBytes(t *testing.T, img image.Image) int64 {
	switch m := img.(type) {
	case *image.Gray:
		return int64(len(m.Pix))
	case *image.Gray16:
		return int64(len(m.Pix))
	case *image.NRGBA:
		return int64(len(m.Pix))
	case *image.NRGBA64:
		return int64(len(m.Pix))
	case *image.RGBA:
		return int64(len(m.Pix))
	case *image.RGBA64:
		return int64(len(m.Pix))
	case *image.Paletted:
		return int64(len(m.Pix))
	case *image.YCbCr:
		return int64(len(m.Y) + len(m.Cb) + len(m.Cr))
	case *image.CMYK:
		return int64(len(m.Pix))
	}
	t.Fatalf("an image of type %T", img)
	return 0
}

// What an image is counted as before it is decoded is at least what it
// takes decoded and as the DIB, for every kind of PNG and JPEG, a PNG's
// transparency included: a gray PNG with it decodes to 4 times its gray.
func TestImageBytesCoverDecoding(t *testing.T) {
	const w, h = 64, 48
	pngs := map[string][]byte{
		"gray":                      rawPNG(t, w, h, 8, 0, nil),
		"gray with transparency":    rawPNG(t, w, h, 8, 0, []byte{0, 1}),
		"gray16":                    rawPNG(t, w, h, 16, 0, nil),
		"gray16 with transparency":  rawPNG(t, w, h, 16, 0, []byte{0, 1}),
		"gray and alpha":            rawPNG(t, w, h, 8, 4, nil),
		"gray16 and alpha":          rawPNG(t, w, h, 16, 4, nil),
		"RGB":                       rawPNG(t, w, h, 8, 2, nil),
		"RGB with transparency":     rawPNG(t, w, h, 8, 2, []byte{0, 1, 0, 1, 0, 1}),
		"RGB16":                     rawPNG(t, w, h, 16, 2, nil),
		"RGB16 with transparency":   rawPNG(t, w, h, 16, 2, []byte{0, 1, 0, 1, 0, 1}),
		"RGBA16":                    rawPNG(t, w, h, 16, 6, nil),
		"palette":                   rawPNG(t, w, h, 8, 3, nil),
		"palette with transparency": rawPNG(t, w, h, 8, 3, []byte{0}),
	}
	for name, data := range pngs {
		checkImageBytes(t, name, clip.TypePNG, data)
	}
	for _, r := range []image.YCbCrSubsampleRatio{image.YCbCrSubsampleRatio444, image.YCbCrSubsampleRatio420} {
		var b bytes.Buffer
		if err := jpeg.Encode(&b, image.NewYCbCr(image.Rect(0, 0, w, h), r), nil); err != nil {
			t.Fatal(err)
		}
		checkImageBytes(t, "JPEG "+r.String(), clip.TypeJPEG, b.Bytes())
	}
	var b bytes.Buffer
	if err := jpeg.Encode(&b, image.NewGray(image.Rect(0, 0, w, h)), nil); err != nil {
		t.Fatal(err)
	}
	checkImageBytes(t, "gray JPEG", clip.TypeJPEG, b.Bytes())
	// Large enough that a plane left out of the count is more than the
	// readers' other buffers.
	b.Reset()
	if err := jpeg.Encode(&b, image.NewGray(image.Rect(0, 0, 640, 480)), nil); err != nil {
		t.Fatal(err)
	}
	checkImageBytes(t, "large gray JPEG", clip.TypeJPEG, b.Bytes())
	// image/jpeg keeps every block's coefficients of a progressive JPEG, and
	// converts the planes of an unusual layout or of four components.
	files, err := filepath.Glob("testdata/*.jpg")
	if err != nil || len(files) == 0 {
		t.Fatalf("the JPEG files: %v", err)
	}
	for _, f := range files {
		data, err := os.ReadFile(f)
		if err != nil {
			t.Fatal(err)
		}
		checkImageBytes(t, filepath.Base(f), clip.TypeJPEG, data)
	}
	// A PNG cut short before its image data counts as transparent.
	if !pngTransparent(rawPNG(t, w, h, 8, 0, nil)[:20]) {
		t.Error("a PNG cut short counts as opaque")
	}
}

// checkImageBytes checks that what decoding the image allocates, measured,
// and its DIB are not more than imageBytes counts. (Making the DIB of some
// kinds of image boxes each pixel's color, garbage that is not held.)
func checkImageBytes(t *testing.T, name, typ string, data []byte) {
	t.Helper()
	cfg, err := decodeConfig(typ, data)
	if err != nil {
		t.Fatalf("%s: %v", name, err)
	}
	counted, err := imageBytes(typ, data, cfg)
	if err != nil {
		t.Fatalf("%s: %v", name, err)
	}
	var before, after runtime.MemStats
	runtime.GC()
	runtime.ReadMemStats(&before)
	img, err := decodeImage(typ, data)
	if err != nil {
		t.Fatalf("%s: %v", name, err)
	}
	runtime.ReadMemStats(&after)
	dib := imageDIBV5(img)
	// What the readers take besides the pixels: buffers, tables, zlib.
	const besides = 128 << 10
	if took := int64(after.TotalAlloc-before.TotalAlloc) + int64(len(dib)); took > counted+besides { //nolint:gosec // G115: test images of a few pixels
		t.Errorf("%s (%T): counted %d bytes, decoding took %d", name, img, counted, took)
	}
	if want := pixBytes(t, img) + int64(len(dib)-v5HeaderSize); counted < want {
		t.Errorf("%s (%T): counted %d bytes, it takes %d", name, img, counted, want)
	}
}

// TestDecodeProgressiveJPEGBudget: a progressive JPEG's frame and first
// scan header, a few hundred bytes, make image/jpeg allocate its
// coefficients before any data; one too large for the budget is refused
// before it allocates them.
func TestDecodeProgressiveJPEGBudget(t *testing.T) {
	for _, f := range []string{"gray-progressive.jpg", "ycbcr420-progressive.jpg"} {
		data, err := os.ReadFile(filepath.Join("testdata", f))
		if err != nil {
			t.Fatal(err)
		}
		head := progressiveHead(t, data, 7500, 7600)
		cfg, err := decodeConfig(clip.TypeJPEG, head)
		if err != nil {
			t.Fatalf("%s: %v", f, err)
		}
		if n, err := imageBytes(clip.TypeJPEG, head, cfg); err != nil || n <= maxImageBytes {
			t.Errorf("%s at 7500 by 7600: counted %d bytes, %v", f, n, err)
		}
		var before, after runtime.MemStats
		runtime.ReadMemStats(&before)
		if _, err := decodeImage(clip.TypeJPEG, head); err == nil {
			t.Errorf("%s at 7500 by 7600: decoded", f)
		}
		runtime.ReadMemStats(&after)
		if took := after.TotalAlloc - before.TotalAlloc; took > 1<<20 {
			t.Errorf("%s at 7500 by 7600: refusing it took %d bytes", f, took)
		}
	}
	// One that cannot be read up to its frame is refused.
	for _, data := range [][]byte{{0xFF, 0xD8}, {0xFF, 0xD8, 0xFF, 0xDA, 0, 2}, {0xFF, 0xD8, 0xFF, 0xC2, 0, 40}} {
		if _, err := readJPEGLayout(data); err == nil {
			t.Errorf("% x: read", data)
		}
	}
}

// progressiveHead is data up to the end of its first scan header, with the
// frame's size set to w by h.
func progressiveHead(t *testing.T, data []byte, w, h int) []byte {
	t.Helper()
	out := bytes.Clone(data)
	for i := 2; i+4 <= len(out); {
		m, n := out[i+1], int(binary.BigEndian.Uint16(out[i+2:]))
		switch m {
		case 0xC2:
			binary.BigEndian.PutUint16(out[i+5:], uint16(h)) //nolint:gosec // G115: test images of a few pixels
			binary.BigEndian.PutUint16(out[i+7:], uint16(w)) //nolint:gosec // G115: test images of a few pixels
		case 0xDA:
			return out[:i+2+n]
		}
		i += 2 + n
	}
	t.Fatal("no scan")
	return nil
}

func TestImageDIBV5SubImage(t *testing.T) {
	// The row copy of an NRGBA reads from its own origin.
	img := testImage().SubImage(image.Rect(1, 0, 3, 2)).(*image.NRGBA)
	got, err := decodeDIB(imageDIBV5(img))
	if err != nil {
		t.Fatal(err)
	}
	want := image.NewNRGBA(image.Rect(0, 0, 2, 2))
	for y := range 2 {
		for x := range 2 {
			want.SetNRGBA(x, y, img.NRGBAAt(1+x, y))
		}
	}
	samePixels(t, got, want)
}

// The row copy of an NRGBA64 keeps the high byte of each channel, from the
// image's own origin.
func TestImageDIBV5NRGBA64(t *testing.T) {
	full := image.NewNRGBA64(image.Rect(0, 0, 4, 3))
	for y := range 3 {
		for x := range 4 {
			full.SetNRGBA64(x, y, color.NRGBA64{R: uint16(x*20000 + 5), G: uint16(y*30000 + 7), B: uint16(x*y*5000 + 9), A: uint16(65535 - x*10000)}) //nolint:gosec // G115: test images of a few pixels
		}
	}
	img := full.SubImage(image.Rect(1, 1, 4, 3)).(*image.NRGBA64)
	got, err := decodeDIB(imageDIBV5(img))
	if err != nil {
		t.Fatal(err)
	}
	want := image.NewNRGBA(image.Rect(0, 0, 3, 2))
	for y := range 2 {
		for x := range 3 {
			c := img.NRGBA64At(1+x, 1+y)
			want.SetNRGBA(x, y, color.NRGBA{R: uint8(c.R >> 8), G: uint8(c.G >> 8), B: uint8(c.B >> 8), A: uint8(c.A >> 8)})
		}
	}
	samePixels(t, got, want)
}

// noiseJPEG is a w by h JPEG of random pixels, which deflate cannot make
// smaller.
func noiseJPEG(t *testing.T, w, h int) []byte {
	t.Helper()
	img := image.NewRGBA(image.Rect(0, 0, w, h))
	x := uint32(1)
	for i := range img.Pix {
		x ^= x << 13
		x ^= x >> 17
		x ^= x << 5
		img.Pix[i] = byte(x) //nolint:gosec // G115: test images of a few pixels
		if i%4 == 3 {
			img.Pix[i] = 0xFF
		}
	}
	var b bytes.Buffer
	if err := jpeg.Encode(&b, img, &jpeg.Options{Quality: 95}); err != nil {
		t.Fatal(err)
	}
	return b.Bytes()
}

// A JPEG goes on the clipboard as a PNG too, made from the DIB: it holds the
// same pixels, fits in pngBound, and imageBytes counts the DIB with it.
func TestDIBPNG(t *testing.T) {
	data := noiseJPEG(t, 300, 200)
	img, err := decodeImage(clip.TypeJPEG, data)
	if err != nil {
		t.Fatal(err)
	}
	dib := imageDIBV5(img)
	p, err := dibPNG(dib, 300, 200)
	if err != nil {
		t.Fatal(err)
	}
	if int64(len(p)) > pngBound(300, 200) || int64(cap(p)) > pngBound(300, 200) {
		t.Fatalf("a PNG of %d bytes in %d, bound %d", len(p), cap(p), pngBound(300, 200))
	}
	back, err := png.Decode(bytes.NewReader(p))
	if err != nil {
		t.Fatal(err)
	}
	for y := range 200 {
		for x := range 300 {
			want := color.NRGBAModel.Convert(img.At(x, y))
			if got := color.NRGBAModel.Convert(back.At(x, y)); got != want {
				t.Fatalf("pixel %d,%d: %v, want %v", x, y, got, want)
			}
		}
	}
	cfg, err := decodeConfig(clip.TypeJPEG, data)
	if err != nil {
		t.Fatal(err)
	}
	counted, err := imageBytes(clip.TypeJPEG, data, cfg)
	if err != nil {
		t.Fatal(err)
	}
	if want := int64(len(dib) - v5HeaderSize + len(p)); counted < want {
		t.Fatalf("counted %d bytes, the DIB and the PNG take %d", counted, want)
	}
	// A DIB with transparency is no JPEG's.
	dib[v5HeaderSize+3] = 0x80
	if _, err := dibPNG(dib, 300, 200); err == nil {
		t.Fatal("a PNG of a DIB with transparency")
	}
}

// TestDecodeDIBForms: the other forms the BITMAPINFOHEADER reference
// defines: 16 bits as 5-5-5 without masks and 5-6-5 with them, 1 and 4
// bits with a palette, and a palette that holds every color when the
// header leaves its size at zero; and the refusals of a broken one.
func TestDecodeDIBForms(t *testing.T) {
	le := binary.LittleEndian
	px := func(dib []byte, x, y int) color.NRGBA {
		t.Helper()
		img, err := decodeDIB(dib)
		if err != nil {
			t.Fatal(err)
		}
		return color.NRGBAModel.Convert(img.At(x, y)).(color.NRGBA)
	}
	// 16 bits, no masks: 5 bits each, red the highest; rows of 4 bytes.
	dib := header(2, 1, 16, biRGB)
	dib = le.AppendUint16(dib, 0x7C00)
	dib = le.AppendUint16(dib, 0x001F)
	if c := px(dib, 0, 0); c != (color.NRGBA{R: 255, A: 255}) {
		t.Errorf("5-5-5 red is %v", c)
	}
	if c := px(dib, 1, 0); c != (color.NRGBA{B: 255, A: 255}) {
		t.Errorf("5-5-5 blue is %v", c)
	}
	// 16 bits with masks: 5-6-5.
	dib = header(1, 1, 16, biBitfields)
	dib = le.AppendUint32(dib, 0xF800)
	dib = le.AppendUint32(dib, 0x07E0)
	dib = le.AppendUint32(dib, 0x001F)
	dib = le.AppendUint16(dib, 0x07E0)
	dib = append(dib, 0, 0)
	if c := px(dib, 0, 0); c != (color.NRGBA{G: 255, A: 255}) {
		t.Errorf("5-6-5 green is %v", c)
	}
	// 1 bit: the highest bit is the leftmost pixel.
	dib = header(2, 1, 1, biRGB)
	dib = append(dib, 0, 0, 0, 0, 255, 255, 255, 0) // black, white
	dib = append(dib, 0b0100_0000, 0, 0, 0)
	if c := px(dib, 0, 0); c != (color.NRGBA{A: 255}) {
		t.Errorf("1-bit first pixel is %v", c)
	}
	if c := px(dib, 1, 0); c != (color.NRGBA{R: 255, G: 255, B: 255, A: 255}) {
		t.Errorf("1-bit second pixel is %v", c)
	}
	// 4 bits, palette size zero: all 16 colors follow.
	dib = header(2, 1, 4, biRGB)
	for i := range 16 {
		dib = append(dib, byte(i), 0, 0, 0)
	}
	dib = append(dib, 0x0F, 0, 0, 0)
	if c := px(dib, 1, 0); c != (color.NRGBA{B: 15, A: 255}) {
		t.Errorf("4-bit second pixel is %v", c)
	}

	outside := header(2, 1, 8, biRGB)
	le.PutUint32(outside[32:], 1)
	outside = append(outside, 1, 2, 3, 0, 0, 1, 0, 0)
	bigHeader := header(1, 1, 24, biRGB)
	le.PutUint32(bigHeader, 41)
	smallHeader := append(header(1, 1, 24, biRGB), make([]byte, 8)...)
	le.PutUint32(smallHeader, 39)
	masks24 := header(1, 1, 24, biBitfields)
	masks24 = append(masks24, make([]byte, 16)...)
	noMasks := header(1, 1, 32, biBitfields)
	for name, bad := range map[string][]byte{
		"header larger than the bitmap": bigHeader,
		"header too small":              smallHeader,
		"pixel outside the palette":     outside,
		"no palette":                    header(1, 1, 8, biRGB),
		"24 bits with masks":            masks24,
		"no masks":                      noMasks,
		"zero width":                    append(header(0, 1, 24, biRGB), make([]byte, 4)...),
		"12 bits":                       append(header(1, 1, 12, biRGB), make([]byte, 4)...),
	} {
		if _, err := decodeDIB(bad); err == nil {
			t.Errorf("%s: decoded", name)
		}
	}
	if _, err := dibToPNG(header(1, 1, 24, biRGB)); err == nil {
		t.Error("a bitmap without its rows became a PNG")
	}
}
