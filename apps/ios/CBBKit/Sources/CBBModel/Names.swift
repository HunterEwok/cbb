// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI

// The app API's messages under shorter names: the schema's package is
// cbb.api.v1 (api/proto), which Swift spells Cbb_Api_V1_.
public typealias ApiRequest = Cbb_Api_V1_Request
public typealias ApiResponse = Cbb_Api_V1_Response
public typealias ApiEvent = Cbb_Api_V1_Event
public typealias ApiError = Cbb_Api_V1_Error

/// A notice about the group (group.notices and the event group.notice):
/// something the person should know about the group's records, such as a
/// silent admin or a change of root arriving. kind names it, args are its
/// parameters, which the app says in its own words.
public typealias Notice = Cbb_Api_V1_Notice

extension Cbb_Api_V1_Notice: Identifiable {}

/// The list a change of root shows before it is signed ("who stays"): one
/// row per device of the group, with what the change does to it. The core
/// writes the list; the person only unticks devices, each untick a removal
/// the new root signs in the same act.
public typealias ChangePreview = Cbb_Api_V1_ProcessState.Preview

extension Cbb_Api_V1_ProcessState.Preview.Row: Identifiable {
    /// The device's ID in hex.
    public var id: String { device.id.hex }
}
