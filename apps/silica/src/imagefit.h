// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#pragma once

// Whether a received image is small enough to decode for the clipboard.

#include <QImageReader>
#include <QSize>
#include <QString>

namespace ImageFit {

// The most pixels of a received image that the app decodes, as the
// computers bound it: 8 bytes a pixel make 384 MiB.
constexpr qint64 maxPixels = qint64(48) << 20;

// Whether the image at path, by its header alone, has at most maxPixels:
// a small file of very many pixels is not decoded, and stays a file.
inline bool fits(const QString &path)
{
    QImageReader r(path);
    const QSize s = r.size();
    return s.isValid() && s.width() > 0 && s.height() > 0 && qint64(s.width()) * s.height() <= maxPixels;
}

} // namespace ImageFit
