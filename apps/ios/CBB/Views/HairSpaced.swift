// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import SwiftUI

extension Text {
    /// The text with a hair space (U+200A) on each side, read by VoiceOver
    /// without them. At a larger text size some letters draw a little past
    /// the text's own width (vowel signs in Hindi, a closing quote in
    /// Chinese), which Xcode's accessibility audit reports as clipped text
    /// although the whole text shows; a padding does not help, the spaces
    /// inside the text do. Only for a text the audit marks so
    /// (docs/testing.md, `ReadersUITests`), never ahead of it.
    static func hairSpaced(_ text: Text) -> Text {
        (Text(verbatim: "\u{200A}") + text + Text(verbatim: "\u{200A}")).accessibilityLabel(text)
    }
}
