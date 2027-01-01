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
