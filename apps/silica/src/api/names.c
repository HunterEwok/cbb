/* SPDX-License-Identifier: AGPL-3.0-only */
/* Copyright (C) 2026 HunterEwok */
/* Written by apps/silica/api/gen.sh from api/proto; do not edit. */
#include "../names.h"

#include "cbb/api/v1/away.pb.h"
#include "cbb/api/v1/clip.pb.h"
#include "cbb/api/v1/commands.pb.h"
#include "cbb/api/v1/common.pb.h"
#include "cbb/api/v1/computer.pb.h"
#include "cbb/api/v1/devices.pb.h"
#include "cbb/api/v1/engine.pb.h"
#include "cbb/api/v1/envelope.pb.h"
#include "cbb/api/v1/group.pb.h"
#include "cbb/api/v1/host.pb.h"
#include "cbb/api/v1/process.pb.h"
#include "cbb/api/v1/screen.pb.h"
#include "cbb/api/v1/state.pb.h"

static const api_value values_cbb_api_v1_Command_Name[] = {{0, "NAME_UNSPECIFIED"}, {1, "MUTE"}, {2, "UNMUTE"}, {3, "SYNC_OFF"}, {4, "PASTE"}, {5, "PASTE_OFF"}, {6, "ACTIONS_OFF"}, {7, "AWAY_OFF"}, {9, "ATTEST"}, {10, "SYNC_ON"}, {11, "ACTION"}, {0, NULL}};
static const api_value values_cbb_api_v1_CopiesScreen_State[] = {{0, "STATE_UNSPECIFIED"}, {1, "NONE"}, {2, "OLD"}, {3, "PRESENT"}, {0, NULL}};
static const api_value values_cbb_api_v1_CopyKind[] = {{0, "COPY_KIND_UNSPECIFIED"}, {1, "TEXT"}, {2, "MEDIA"}, {3, "FILES"}, {4, "SECRET"}, {5, "SECRET_HIDDEN"}, {0, NULL}};
static const api_value values_cbb_api_v1_CreateScreen_Step[] = {{0, "STEP_UNSPECIFIED"}, {1, "BEGIN"}, {2, "KEYS_IN_FILE"}, {3, "KEY"}, {4, "DONE"}, {5, "OVER"}, {0, NULL}};
static const api_value values_cbb_api_v1_DeviceKind[] = {{0, "DEVICE_KIND_UNSPECIFIED"}, {1, "COMPUTER"}, {2, "PHONE"}, {3, "WATCH"}, {4, "SMALL"}, {0, NULL}};
static const api_value values_cbb_api_v1_EngineHelloResult_Role[] = {{0, "ROLE_UNSPECIFIED"}, {1, "ROOT"}, {2, "ADMIN"}, {3, "MEMBER"}, {0, NULL}};
static const api_value values_cbb_api_v1_ErrorMode[] = {{0, "ERROR_MODE_UNSPECIFIED"}, {1, "DEBUG"}, {2, "RELEASE"}, {0, NULL}};
static const api_value values_cbb_api_v1_Error_Kind[] = {{0, "KIND_UNSPECIFIED"}, {1, "REFUSED"}, {2, "FAILED"}, {3, "UNAVAILABLE"}, {4, "BUG"}, {0, NULL}};
static const api_value values_cbb_api_v1_HomeScreen_Mark[] = {{0, "MARK_UNSPECIFIED"}, {1, "GOOD"}, {2, "LOCAL"}, {3, "OFF"}, {4, "TROUBLE"}, {0, NULL}};
static const api_value values_cbb_api_v1_HostRequestAnswer_Why[] = {{0, "WHY_DONE"}, {1, "WHY_UNREACHABLE"}, {2, "WHY_CUT"}, {3, "WHY_SYSTEM"}, {0, NULL}};
static const api_value values_cbb_api_v1_HostWireOpen_Dials[] = {{0, "DIALS_NO"}, {1, "DIALS_GROUP"}, {2, "DIALS_NEW"}, {0, NULL}};
static const api_value values_cbb_api_v1_JoiningScreen_Step[] = {{0, "STEP_UNSPECIFIED"}, {1, "WAITS"}, {2, "TAKE"}, {3, "SHOW"}, {4, "INVITATION"}, {5, "SEND"}, {6, "ASKS"}, {7, "FINGERPRINT"}, {8, "DONE"}, {9, "OVER"}, {10, "CLOSED"}, {0, NULL}};
static const api_value values_cbb_api_v1_KeyLevel[] = {{0, "KEY_LEVEL_UNSPECIFIED"}, {1, "KEY_FILES"}, {2, "KEY_HARDWARE"}, {3, "KEY_PROVEN"}, {0, NULL}};
static const api_value values_cbb_api_v1_LeaveScreen_Step[] = {{0, "STEP_UNSPECIFIED"}, {1, "LEAVE"}, {2, "CLOSE"}, {3, "BEHIND"}, {4, "LEFT"}, {5, "CLOSED"}, {0, NULL}};
static const api_value values_cbb_api_v1_MoveScreen_Step[] = {{0, "STEP_UNSPECIFIED"}, {1, "BEGIN"}, {2, "KEYS_IN_FILE"}, {3, "KEY"}, {4, "DEVICES"}, {5, "NEW_KEY"}, {6, "DONE"}, {0, NULL}};
static const api_value values_cbb_api_v1_Pending_Stage[] = {{0, "STAGE_UNSPECIFIED"}, {1, "SENT"}, {2, "WAITING_DEVICE"}, {3, "CANCELLING"}, {0, NULL}};
static const api_value values_cbb_api_v1_ProcessState_Carried_Stage[] = {{0, "STAGE_UNSPECIFIED"}, {1, "WAITS"}, {2, "LOOKS"}, {3, "ASKS"}, {0, NULL}};
static const api_value values_cbb_api_v1_ScreenOpen_Camera[] = {{0, "CAMERA_UNSPECIFIED"}, {1, "THERE"}, {2, "FIRST"}, {0, NULL}};
static const api_value values_cbb_api_v1_Screen_Wait_What[] = {{0, "WHAT_UNSPECIFIED"}, {1, "MOMENT"}, {2, "COPY"}, {3, "CARD"}, {4, "MOVE"}, {5, "ENGINE"}, {6, "LOOKS"}, {7, "ADDS"}, {8, "SERVER"}, {9, "MAIN_AWAY"}, {10, "MAIN_LOOKS"}, {11, "MAIN_ASKS"}, {12, "LEAVES"}, {13, "CLOSES"}, {14, "DEVICE"}, {0, NULL}};
static const api_value values_cbb_api_v1_SendScreen_Step[] = {{0, "STEP_UNSPECIFIED"}, {1, "CHOOSE"}, {2, "GOES"}, {0, NULL}};
static const api_value values_cbb_api_v1_Why_Level[] = {{0, "LEVEL_UNSPECIFIED"}, {1, "STOP"}, {2, "WARN"}, {3, "INFO"}, {0, NULL}};

static const api_field fields_cbb_api_v1_ActionInfo[] = {
    {1, "id", NULL, NULL},
    {2, "name", NULL, NULL},
    {3, "on", NULL, NULL},
    {4, "preset", NULL, NULL},
    {5, "by", NULL, NULL},
    {6, "anyDevice", NULL, NULL},
    {7, "command", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ActionsList[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ActionsListResult[] = {
    {1, "actions", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ActionsRemove[] = {
    {1, "id", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ActionsSet[] = {
    {1, "action", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AdminsAlone[] = {
    {1, "on", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AdminsAloneResult[] = {
    {1, "on", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AdminsAskAgain[] = {
    {1, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AdminsAskAgainResult[] = {
    {1, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AdminsMake[] = {
    {1, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AdminsMakeResult[] = {
    {1, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AdminsTake[] = {
    {1, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AdminsTakeResult[] = {
    {1, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Allowed[] = {
    {1, "action", NULL, NULL},
    {2, "allowed", NULL, NULL},
    {3, "why", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AppState[] = {
    {1, "revision", NULL, NULL},
    {2, "epoch", NULL, NULL},
    {3, "group", NULL, NULL},
    {4, "devices", NULL, NULL},
    {5, "view", NULL, NULL},
    {6, "standing", NULL, NULL},
    {7, "internet", NULL, NULL},
    {8, "engine", NULL, NULL},
    {9, "notices", NULL, NULL},
    {10, "pending", NULL, NULL},
    {11, "can", NULL, NULL},
    {12, "capabilities", NULL, NULL},
    {13, "why", NULL, NULL},
    {15, "enteredUntilMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Away[] = {
    {1, "on", NULL, NULL},
    {15, "server", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AwayServer[] = {
    {1, "link", NULL, NULL},
    {2, "consent", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AwaySet[] = {
    {1, "on", NULL, NULL},
    {2, "consent", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_AwayStatus[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Can[] = {
    {1, "devices", NULL, NULL},
    {2, "group", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Capabilities[] = {
    {1, "kind", NULL, values_cbb_api_v1_DeviceKind},
    {2, "form", NULL, NULL},
    {3, "hardwareKey", NULL, NULL},
    {5, "camera", NULL, NULL},
    {6, "push", NULL, NULL},
    {7, "pushAllowed", NULL, NULL},
    {8, "pairedWatch", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipButton[] = {
    {1, "board", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipButtonResult[] = {
    {1, "sends", NULL, NULL},
    {2, "copy", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipCurrent[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipCurrentResult[] = {
    {1, "copy", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipFiles[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipFilesMoving[] = {
    {1, "moving", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipFilesResult[] = {
    {1, "files", NULL, NULL},
    {2, "moving", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipFilesTook[] = {
    {1, "id", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipMedia[] = {
    {1, "copy", NULL, NULL},
    {2, "into", NULL, NULL},
    {3, "max", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipMediaResult[] = {
    {1, "parts", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipOpened[] = {
    {1, "board", NULL, NULL},
    {2, "changed", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipSend[] = {
    {1, "text", NULL, NULL},
    {2, "secret", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipSendMedia[] = {
    {1, "text", NULL, NULL},
    {2, "parts", NULL, NULL},
    {3, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipSendMediaResult[] = {
    {1, "copy", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipSendResult[] = {
    {1, "copy", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipStanding[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipSync[] = {
    {1, "on", NULL, NULL},
    {2, "forMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipTook[] = {
    {1, "copy", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ClipTookResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Collection[] = {
    {1, "id", NULL, NULL},
    {2, "name", NULL, NULL},
    {3, "devices", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Command[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_CommandSend[] = {
    {1, "device", NULL, NULL},
    {2, "mute", "command", NULL},
    {3, "unmute", "command", NULL},
    {4, "syncOff", "command", NULL},
    {5, "syncOn", "command", NULL},
    {6, "paste", "command", NULL},
    {7, "pasteOff", "command", NULL},
    {8, "actionsOff", "command", NULL},
    {9, "awayOff", "command", NULL},
    {10, "action", "command", NULL},
    {11, "attest", "command", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_CommandSend_Action[] = {
    {1, "id", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_CommandSend_Empty[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_CommandSend_Mute[] = {
    {1, "forMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_CommandSend_Paste[] = {
    {1, "text", "what", NULL},
    {2, "copy", "what", NULL},
    {3, "secret", NULL, NULL},
    {4, "type", NULL, NULL},
    {5, "enter", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerKeyboard[] = {
    {1, "status", "op", NULL},
    {2, "on", "op", NULL},
    {3, "off", "op", NULL},
    {4, "pair", "op", NULL},
    {5, "type", "op", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerKeyboardResult[] = {
    {1, "on", NULL, NULL},
    {2, "paired", NULL, NULL},
    {3, "connected", NULL, NULL},
    {4, "settings", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerKeyboard_Empty[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerKeyboard_Settings[] = {
    {1, "layout", NULL, NULL},
    {2, "rate", NULL, NULL},
    {3, "pastes", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerPasteReceive[] = {
    {1, "on", NULL, NULL},
    {2, "enter", NULL, NULL},
    {3, "console", NULL, NULL},
    {4, "noLockCheck", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerPasteReceiveResult[] = {
    {1, "state", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerTv[] = {
    {1, "list", "op", NULL},
    {2, "add", "op", NULL},
    {3, "code", "op", NULL},
    {4, "cancel", "op", NULL},
    {5, "remove", "op", NULL},
    {6, "pastes", "op", NULL},
    {7, "type", "op", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerTvResult[] = {
    {1, "tvs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerTvResult_Tv[] = {
    {1, "name", NULL, NULL},
    {2, "kind", NULL, NULL},
    {3, "host", NULL, NULL},
    {4, "pastes", NULL, NULL},
    {5, "pairing", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerTv_Add[] = {
    {1, "address", NULL, NULL},
    {2, "kind", NULL, NULL},
    {3, "name", NULL, NULL},
    {4, "consent", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerTv_Empty[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerTv_Pastes[] = {
    {1, "name", NULL, NULL},
    {2, "on", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ComputerTv_Type[] = {
    {1, "name", NULL, NULL},
    {2, "text", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_CopiesScreen[] = {
    {1, "devices", NULL, NULL},
    {2, "alone", NULL, NULL},
    {3, "recovery", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_CopiesScreen_Row[] = {
    {1, "device", NULL, NULL},
    {2, "state", NULL, values_cbb_api_v1_CopiesScreen_State},
    {3, "keeps", NULL, NULL},
    {4, "can", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Copy[] = {
    {1, "id", NULL, NULL},
    {2, "origin", NULL, NULL},
    {3, "ageMs", NULL, NULL},
    {4, "kind", NULL, values_cbb_api_v1_CopyKind},
    {5, "text", NULL, NULL},
    {6, "media", NULL, NULL},
    {7, "unread", NULL, NULL},
    {8, "ttlMs", NULL, NULL},
    {9, "place", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_CreateScreen[] = {
    {1, "step", NULL, values_cbb_api_v1_CreateScreen_Step},
    {2, "key", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Device[] = {
    {1, "id", NULL, NULL},
    {2, "name", NULL, NULL},
    {3, "displayName", NULL, NULL},
    {4, "kind", NULL, values_cbb_api_v1_DeviceKind},
    {5, "os", NULL, NULL},
    {6, "osVersion", NULL, NULL},
    {7, "version", NULL, NULL},
    {8, "online", NULL, NULL},
    {9, "lastSeenMs", NULL, NULL},
    {10, "root", NULL, NULL},
    {11, "admin", NULL, NULL},
    {15, "rights", NULL, NULL},
    {16, "standing", NULL, NULL},
    {17, "key", NULL, values_cbb_api_v1_KeyLevel},
    {18, "self", NULL, NULL},
    {19, "unlisted", NULL, NULL},
    {20, "leaving", NULL, NULL},
    {23, "rootless", NULL, NULL},
    {26, "mode", NULL, NULL},
    {27, "mac", NULL, NULL},
    {28, "caps", NULL, NULL},
    {29, "form", NULL, NULL},
    {30, "actions", NULL, NULL},
    {31, "near", NULL, NULL},
    {33, "groupCopy", NULL, NULL},
    {34, "addsAlone", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DeviceCan[] = {
    {1, "device", NULL, NULL},
    {2, "actions", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DeviceRef[] = {
    {1, "id", NULL, NULL},
    {2, "name", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DeviceScreen[] = {
    {1, "device", NULL, NULL},
    {2, "left", NULL, NULL},
    {3, "waits", NULL, NULL},
    {4, "grey", NULL, NULL},
    {5, "actions", NULL, NULL},
    {6, "done", NULL, NULL},
    {7, "stays", NULL, NULL},
    {8, "manages", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DeviceScreen_Action[] = {
    {1, "id", NULL, NULL},
    {2, "twice", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DeviceScreen_Grey[] = {
    {1, "button", NULL, NULL},
    {2, "why", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesArrange[] = {
    {1, "move", "op", NULL},
    {2, "into", "op", NULL},
    {3, "out", "op", NULL},
    {4, "new", "op", NULL},
    {5, "rename", "op", NULL},
    {6, "ungroup", "op", NULL},
    {7, "reset", "op", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesArrange_Into[] = {
    {1, "device", NULL, NULL},
    {2, "collection", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesArrange_Move[] = {
    {1, "item", NULL, NULL},
    {2, "before", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesArrange_New[] = {
    {1, "name", NULL, NULL},
    {2, "devices", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesArrange_Out[] = {
    {1, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesArrange_Rename[] = {
    {1, "collection", NULL, NULL},
    {2, "name", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesArrange_Reset[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesArrange_Ungroup[] = {
    {1, "collection", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesDisplayName[] = {
    {1, "device", NULL, NULL},
    {2, "name", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesDisplayNameResult[] = {
    {1, "previous", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesList[] = {
    {1, "offline", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesListResult[] = {
    {1, "devices", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesView[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesViewResult[] = {
    {1, "tiles", NULL, NULL},
    {2, "online", NULL, NULL},
    {3, "others", NULL, NULL},
    {4, "custom", NULL, NULL},
    {5, "warnings", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesWhy[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_DevicesWhyResult[] = {
    {1, "why", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Done[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Endpoint[] = {
    {1, "endpoint", NULL, NULL},
    {2, "connected", NULL, NULL},
    {7, "error", NULL, NULL},
    {8, "detail", NULL, NULL},
    {9, "project", NULL, NULL},
    {10, "mostText", NULL, NULL},
    {11, "secretPath", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineBug[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineBugAnswer[] = {
    {1, "allow", NULL, NULL},
    {2, "always", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineBugReport[] = {
    {1, "kind", NULL, NULL},
    {2, "error", NULL, NULL},
    {3, "build", NULL, NULL},
    {4, "model", NULL, NULL},
    {5, "arch", NULL, NULL},
    {7, "app", NULL, NULL},
    {8, "names", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineBugResult[] = {
    {1, "report", NULL, NULL},
    {2, "details", NULL, NULL},
    {3, "action", NULL, NULL},
    {4, "offerAlways", NULL, NULL},
    {5, "fixedIn", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineConfig[] = {
    {1, "dir", NULL, NULL},
    {2, "name", NULL, NULL},
    {3, "os", NULL, NULL},
    {4, "osVersion", NULL, NULL},
    {5, "version", NULL, NULL},
    {6, "errors", NULL, values_cbb_api_v1_ErrorMode},
    {9, "host", NULL, NULL},
    {10, "peers", NULL, NULL},
    {11, "noMdns", NULL, NULL},
    {12, "fake", NULL, NULL},
    {13, "keysInFile", NULL, NULL},
    {14, "folderKey", NULL, NULL},
    {15, "emulator", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineConfig_Fake[] = {
    {1, "scenario", NULL, NULL},
    {2, "stepMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineHello[] = {
    {1, "app", NULL, NULL},
    {2, "appVersion", NULL, NULL},
    {3, "lang", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineHelloResult[] = {
    {1, "api", NULL, NULL},
    {2, "core", NULL, NULL},
    {3, "place", NULL, NULL},
    {4, "version", NULL, NULL},
    {5, "coreVersion", NULL, NULL},
    {6, "errors", NULL, values_cbb_api_v1_ErrorMode},
    {7, "capabilities", NULL, NULL},
    {8, "inGroup", NULL, NULL},
    {9, "role", NULL, values_cbb_api_v1_EngineHelloResult_Role},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineStatus[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EngineStatusResult[] = {
    {1, "device", NULL, NULL},
    {2, "role", NULL, values_cbb_api_v1_EngineHelloResult_Role},
    {3, "group", NULL, NULL},
    {4, "standing", NULL, NULL},
    {5, "awayOn", NULL, NULL},
    {6, "why", NULL, NULL},
    {7, "update", NULL, NULL},
    {8, "bug", NULL, NULL},
    {9, "updateCommand", NULL, NULL},
    {10, "paste", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Error[] = {
    {1, "code", NULL, NULL},
    {2, "kind", NULL, values_cbb_api_v1_Error_Kind},
    {3, "message", NULL, NULL},
    {4, "details", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Event[] = {
    {1, "engineLog", "event", NULL},
    {2, "engineBug", "event", NULL},
    {20, "clipArrived", "event", NULL},
    {21, "clipStanding", "event", NULL},
    {23, "clipFilesArrived", "event", NULL},
    {24, "clipFilesMoving", "event", NULL},
    {60, "groupChanged", "event", NULL},
    {61, "groupNotice", "event", NULL},
    {62, "groupRootChanged", "event", NULL},
    {63, "groupHalted", "event", NULL},
    {64, "groupJoinRequest", "event", NULL},
    {110, "process", "event", NULL},
    {130, "stateChanged", "event", NULL},
    {200, "hostWire", "event", NULL},
    {201, "hostRequest", "event", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Event_Halted[] = {
    {1, "advice", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Event_JoinRequest[] = {
    {1, "request", NULL, NULL},
    {2, "name", NULL, NULL},
    {3, "acceptedBy", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Event_RootChanged[] = {
    {1, "from", NULL, NULL},
    {2, "to", NULL, NULL},
    {3, "rootGeneration", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EventsSubscribe[] = {
    {1, "kinds", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_EventsSubscribeResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Files[] = {
    {1, "id", NULL, NULL},
    {2, "origin", NULL, NULL},
    {3, "parts", NULL, NULL},
    {4, "timeMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_FilesMoving[] = {
    {1, "id", NULL, NULL},
    {2, "device", NULL, NULL},
    {3, "incoming", NULL, NULL},
    {4, "done", NULL, NULL},
    {5, "total", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_FilesScreen[] = {
    {1, "came", NULL, NULL},
    {2, "coming", NULL, NULL},
    {3, "going", NULL, NULL},
    {4, "opened", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_FilesScreen_Came[] = {
    {1, "id", NULL, NULL},
    {2, "origin", NULL, NULL},
    {3, "sum", NULL, NULL},
    {4, "timeMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_FilesScreen_Going[] = {
    {1, "number", NULL, NULL},
    {2, "lot", NULL, NULL},
    {3, "device", NULL, NULL},
    {4, "sum", NULL, NULL},
    {5, "done", NULL, NULL},
    {6, "total", NULL, NULL},
    {7, "problem", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_FilesScreen_Opened[] = {
    {1, "id", NULL, NULL},
    {2, "parts", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_FilesScreen_Sum[] = {
    {1, "names", NULL, NULL},
    {2, "files", NULL, NULL},
    {3, "size", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupDismiss[] = {
    {1, "id", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupKeyLevel[] = {
    {1, "level", NULL, values_cbb_api_v1_KeyLevel},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupKeyLevelResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupLeave[] = {
    {3, "close", NULL, NULL},
    {4, "withoutClosing", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupLeaveResult[] = {
    {3, "closed", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupLifetimes[] = {
    {1, "copyMs", NULL, NULL},
    {2, "secretMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupLifetimesResult[] = {
    {1, "copyMs", NULL, NULL},
    {2, "secretMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupNotices[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupNoticesResult[] = {
    {1, "notices", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupRootChangeSeen[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupSnapshot[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_GroupSnapshotResult[] = {
    {1, "group", NULL, NULL},
    {2, "root", NULL, NULL},
    {3, "rootGeneration", NULL, NULL},
    {4, "role", NULL, values_cbb_api_v1_EngineHelloResult_Role},
    {5, "rights", NULL, NULL},
    {8, "halted", NULL, NULL},
    {9, "updateNeeded", NULL, NULL},
    {10, "copyTtlMs", NULL, NULL},
    {11, "secretTtlMs", NULL, NULL},
    {12, "keyLevel", NULL, values_cbb_api_v1_KeyLevel},
    {14, "changeArriving", NULL, NULL},
    {16, "adminsAlone", NULL, NULL},
    {17, "ownerKey", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HomeScreen[] = {
    {1, "mark", NULL, values_cbb_api_v1_HomeScreen_Mark},
    {2, "on", NULL, NULL},
    {3, "offUntilMs", NULL, NULL},
    {4, "internet", NULL, NULL},
    {5, "asks", NULL, NULL},
    {6, "agreed", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAbilities[] = {
    {1, "camera", NULL, NULL},
    {2, "push", NULL, NULL},
    {3, "pushAllowed", NULL, NULL},
    {4, "pairedWatch", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAdminConfirm[] = {
    {1, "request", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAdminConfirmResult[] = {
    {1, "answer", NULL, NULL},
    {2, "challenge", NULL, NULL},
    {3, "right", NULL, NULL},
    {4, "prompt", NULL, NULL},
    {5, "action", NULL, NULL},
    {6, "message", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAdminRegisterKey[] = {
    {1, "user", NULL, NULL},
    {2, "key", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAttestEvidence[] = {
    {1, "evidence", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAttestStatus[] = {
    {1, "keys", NULL, NULL},
    {2, "status", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAttestStatusResult[] = {
    {1, "revoked", NULL, NULL},
    {2, "pending", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAttestVerify[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostAttestVerifyResult[] = {
    {1, "recorded", NULL, NULL},
    {2, "pending", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostBugOutbox[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostBugOutboxResult[] = {
    {1, "posts", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostBugOutboxResult_Post[] = {
    {1, "fingerprint", NULL, NULL},
    {2, "version", NULL, NULL},
    {3, "url", NULL, NULL},
    {4, "body", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostBugSent[] = {
    {1, "fingerprint", NULL, NULL},
    {2, "ok", NULL, NULL},
    {3, "fixedIn", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostCard[] = {
    {1, "seal", "op", NULL},
    {2, "open", "op", NULL},
    {3, "transport", NULL, NULL},
    {4, "group", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostCardResult[] = {
    {1, "slot", NULL, NULL},
    {2, "defaultKey", NULL, NULL},
    {3, "secret", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostCard_Open[] = {
    {1, "pin", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostCard_Seal[] = {
    {1, "pin", NULL, NULL},
    {2, "recovery", NULL, NULL},
    {3, "management", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostEntered[] = {
    {1, "untilMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostFound[] = {
    {1, "key", NULL, NULL},
    {2, "addrs", NULL, NULL},
    {3, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostListen[] = {
    {1, "port", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostListenResult[] = {
    {1, "port", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostLost[] = {
    {1, "key", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostNear[] = {
    {1, "devices", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostNetwork[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostNewDeviceKey[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostNewDeviceKeyResult[] = {
    {1, "pkcs8", NULL, NULL},
    {2, "public", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostPause[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostPush[] = {
    {1, "apple", "token", NULL},
    {2, "appleSandbox", "token", NULL},
    {3, "google", "token", NULL},
    {4, "unifiedpush", "token", NULL},
    {5, "huawei", "token", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostPush_Huawei[] = {
    {1, "token", NULL, NULL},
    {2, "language", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostPush_UnifiedPush[] = {
    {1, "url", NULL, NULL},
    {2, "p256dh", NULL, NULL},
    {3, "auth", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostQrRead[] = {
    {1, "gray", NULL, NULL},
    {2, "width", NULL, NULL},
    {3, "height", NULL, NULL},
    {4, "stride", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostQrReadResult[] = {
    {1, "texts", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseCheck[] = {
    {1, "release", "what", NULL},
    {2, "status", "what", NULL},
    {4, "keys", NULL, NULL},
    {5, "channel", NULL, NULL},
    {6, "name", NULL, NULL},
    {7, "nowMs", NULL, NULL},
    {8, "seen", NULL, NULL},
    {9, "roots", NULL, NULL},
    {10, "vapid", "what", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseCheckResult[] = {
    {1, "value", NULL, NULL},
    {2, "seen", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseCheck_Root[] = {
    {1, "alg", NULL, NULL},
    {2, "key", NULL, NULL},
    {3, "name", NULL, NULL},
    {4, "use", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseGet[] = {
    {1, "sha256", NULL, NULL},
    {2, "into", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseHeld[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseHeldResult[] = {
    {1, "file", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseNamed[] = {
    {1, "channel", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseNamedResult[] = {
    {1, "release", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseOffer[] = {
    {1, "release", "what", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseStore[] = {
    {1, "sha256", NULL, NULL},
    {2, "file", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseWanted[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostReleaseWantedResult[] = {
    {1, "names", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostRequest[] = {
    {1, "request", NULL, NULL},
    {2, "send", "does", NULL},
    {3, "over", "does", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostRequestAnswer[] = {
    {1, "request", NULL, NULL},
    {2, "sent", "says", NULL},
    {3, "head", "says", NULL},
    {4, "bytes", "says", NULL},
    {5, "end", "says", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostRequestAnswer_End[] = {
    {1, "why", NULL, values_cbb_api_v1_HostRequestAnswer_Why},
    {2, "details", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostRequestAnswer_Head[] = {
    {1, "status", NULL, NULL},
    {2, "retryAfter", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostRequestServer[] = {
    {1, "request", NULL, NULL},
    {2, "certificates", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostRequest_Field[] = {
    {1, "name", NULL, NULL},
    {2, "value", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostRequest_Send[] = {
    {1, "url", NULL, NULL},
    {2, "method", NULL, NULL},
    {3, "fields", NULL, NULL},
    {4, "body", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostResume[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostSignDigest[] = {
    {1, "pkcs8", NULL, NULL},
    {2, "digest", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostSignDigestResult[] = {
    {1, "sig", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostWait[] = {
    {1, "timeoutMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostWaitResult[] = {
    {1, "connected", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostWire[] = {
    {1, "wire", NULL, NULL},
    {2, "bytes", "says", NULL},
    {3, "over", "says", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostWireCame[] = {
    {1, "wire", NULL, NULL},
    {2, "bytes", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostWireClose[] = {
    {1, "wire", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostWireOpen[] = {
    {1, "wire", NULL, NULL},
    {2, "dials", NULL, values_cbb_api_v1_HostWireOpen_Dials},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_HostWireTook[] = {
    {1, "wire", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_IntentCancel[] = {
    {1, "id", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_JoiningScreen[] = {
    {1, "step", NULL, values_cbb_api_v1_JoiningScreen_Step},
    {2, "camera", NULL, NULL},
    {3, "admin", NULL, NULL},
    {4, "main", NULL, NULL},
    {5, "name", NULL, NULL},
    {6, "code", NULL, NULL},
    {7, "asks", NULL, NULL},
    {8, "fingerprint", NULL, NULL},
    {9, "secretPath", NULL, NULL},
    {10, "strange", NULL, NULL},
    {11, "carries", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_LeaveScreen[] = {
    {1, "step", NULL, values_cbb_api_v1_LeaveScreen_Step},
    {2, "others", NULL, NULL},
    {3, "closed", NULL, NULL},
    {4, "recovery", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MediaPart[] = {
    {1, "type", NULL, NULL},
    {2, "path", NULL, NULL},
    {3, "dir", NULL, NULL},
    {4, "size", NULL, NULL},
    {5, "file", NULL, NULL},
    {6, "data", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersCommands[] = {
    {1, "device", NULL, NULL},
    {2, "commander", NULL, NULL},
    {3, "automatic", NULL, values_cbb_api_v1_Command_Name},
    {4, "confirmed", NULL, values_cbb_api_v1_Command_Name},
    {5, "actionSlots", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersCommandsResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersKeepCopy[] = {
    {1, "device", NULL, NULL},
    {2, "on", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersKeepCopyResult[] = {
    {1, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersRemove[] = {
    {1, "device", NULL, NULL},
    {2, "others", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersRemoveResult[] = {
    {1, "device", NULL, NULL},
    {2, "others", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersRights[] = {
    {1, "device", NULL, NULL},
    {2, "rights", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersRightsResult[] = {
    {1, "rights", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersSecrets[] = {
    {1, "device", NULL, NULL},
    {2, "on", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MembersSecretsResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MoveScreen[] = {
    {1, "step", NULL, values_cbb_api_v1_MoveScreen_Step},
    {2, "restores", NULL, NULL},
    {3, "devices", NULL, NULL},
    {4, "madeMs", NULL, NULL},
    {5, "from", NULL, NULL},
    {6, "older", NULL, NULL},
    {7, "alone", NULL, NULL},
    {8, "again", NULL, NULL},
    {9, "kept", NULL, NULL},
    {10, "key", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_MoveScreen_Row[] = {
    {1, "device", NULL, NULL},
    {2, "stays", NULL, NULL},
    {3, "me", NULL, NULL},
    {4, "main", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_NetworkHome[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Notice[] = {
    {1, "id", NULL, NULL},
    {2, "kind", NULL, NULL},
    {3, "args", NULL, NULL},
    {4, "dismissable", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Notice_ArgsEntry[] = {
    {1, "key", NULL, NULL},
    {2, "value", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_NoticesScreen[] = {
    {1, "notices", NULL, NULL},
    {2, "closed", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_NoticesScreen_Row[] = {
    {1, "notice", NULL, NULL},
    {2, "device", NULL, NULL},
    {3, "buttons", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_PasteScreen[] = {
    {1, "device", NULL, NULL},
    {2, "done", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Pending[] = {
    {1, "id", NULL, NULL},
    {2, "action", NULL, NULL},
    {3, "device", NULL, NULL},
    {4, "sinceMs", NULL, NULL},
    {5, "untilMs", NULL, NULL},
    {6, "stage", NULL, values_cbb_api_v1_Pending_Stage},
    {7, "canCancel", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessAnswer[] = {
    {1, "process", NULL, NULL},
    {2, "confirm", "answer", NULL},
    {3, "saved", "answer", NULL},
    {4, "sheet", "answer", NULL},
    {5, "card", "answer", NULL},
    {6, "skip", "answer", NULL},
    {7, "leaveOut", "answer", NULL},
    {8, "version", NULL, NULL},
    {10, "found", "answer", NULL},
    {11, "digits", "answer", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessAnswerResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessAnswer_Card[] = {
    {1, "pin", NULL, NULL},
    {2, "management", NULL, NULL},
    {3, "transport", NULL, NULL},
    {4, "slot", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessAnswer_Found[] = {
    {1, "addrs", NULL, NULL},
    {2, "fingerprint", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessAnswer_LeaveOut[] = {
    {1, "devices", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessAnswer_Sheet[] = {
    {1, "text", "sheet", NULL},
    {2, "qr", "sheet", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessClose[] = {
    {1, "process", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessCloseResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessNext[] = {
    {1, "process", NULL, NULL},
    {2, "version", NULL, NULL},
    {3, "timeoutMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpen[] = {
    {1, "addDevice", "kind", NULL},
    {2, "join", "kind", NULL},
    {3, "invite", "kind", NULL},
    {4, "admitRequest", "kind", NULL},
    {5, "createGroup", "kind", NULL},
    {6, "changeRoot", "kind", NULL},
    {8, "replaces", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpenResult[] = {
    {1, "process", NULL, NULL},
    {2, "state", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpen_AddDevice[] = {
    {1, "expiresS", NULL, NULL},
    {2, "addrs", NULL, NULL},
    {4, "joiner", NULL, NULL},
    {5, "digits", NULL, NULL},
    {6, "carries", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpen_AdmitRequest[] = {
    {1, "request", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpen_ChangeRoot[] = {
    {1, "keysInFile", NULL, NULL},
    {2, "ownerKeySealed", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpen_CreateGroup[] = {
    {1, "name", NULL, NULL},
    {2, "keysInFile", NULL, NULL},
    {3, "ownerKeySealed", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpen_Invite[] = {
    {1, "expiresS", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpen_Join[] = {
    {1, "qr", "code", NULL},
    {2, "digits", "code", NULL},
    {3, "invite", "code", NULL},
    {4, "name", NULL, NULL},
    {5, "consent", NULL, NULL},
    {6, "ownCode", "code", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessOpen_Join_OwnCode[] = {
    {1, "carried", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessReadInvite[] = {
    {1, "invite", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessReadInviteResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState[] = {
    {1, "process", NULL, NULL},
    {2, "version", NULL, NULL},
    {3, "starting", "state", NULL},
    {4, "showCode", "state", NULL},
    {5, "connecting", "state", NULL},
    {6, "confirm", "state", NULL},
    {7, "sentToRoot", "state", NULL},
    {8, "showFingerprint", "state", NULL},
    {9, "showRecovery", "state", NULL},
    {10, "needKey", "state", NULL},
    {11, "touchCard", "state", NULL},
    {12, "preview", "state", NULL},
    {13, "done", "state", NULL},
    {14, "failed", "state", NULL},
    {15, "closed", "state", NULL},
    {17, "needCode", "state", NULL},
    {18, "carried", "state", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Carried[] = {
    {1, "main", NULL, NULL},
    {2, "stage", NULL, values_cbb_api_v1_ProcessState_Carried_Stage},
    {3, "name", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Closed[] = {
    {1, "reason", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Confirm[] = {
    {1, "name", NULL, NULL},
    {3, "fingerprint", NULL, NULL},
    {4, "acceptedBy", NULL, NULL},
    {5, "key", NULL, values_cbb_api_v1_KeyLevel},
    {6, "kind", NULL, values_cbb_api_v1_DeviceKind},
    {7, "thenAlone", NULL, NULL},
    {8, "agreed", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Connecting[] = {
    {1, "name", NULL, NULL},
    {3, "carried", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Done[] = {
    {1, "device", NULL, NULL},
    {2, "group", NULL, NULL},
    {3, "admittedBy", NULL, NULL},
    {4, "rootGeneration", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Failed[] = {
    {1, "error", NULL, NULL},
    {2, "retry", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_NeedCode[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_NeedKey[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Preview[] = {
    {1, "rows", NULL, NULL},
    {3, "madeMs", NULL, NULL},
    {4, "from", NULL, NULL},
    {5, "older", NULL, NULL},
    {6, "again", NULL, NULL},
    {7, "alone", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Preview_Row[] = {
    {1, "device", NULL, NULL},
    {2, "os", NULL, NULL},
    {3, "outcome", NULL, NULL},
    {4, "main", NULL, NULL},
    {5, "me", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_SentToRoot[] = {
    {1, "name", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_ShowCode[] = {
    {1, "qr", NULL, NULL},
    {2, "digits", NULL, NULL},
    {3, "invite", NULL, NULL},
    {4, "expiresMs", NULL, NULL},
    {5, "modules", NULL, NULL},
    {6, "announce", NULL, NULL},
    {7, "digitsError", NULL, NULL},
    {8, "strange", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_ShowCode_Announce[] = {
    {1, "port", NULL, NULL},
    {2, "window", NULL, NULL},
    {3, "fingerprint", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_ShowFingerprint[] = {
    {1, "fingerprint", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_ShowRecovery[] = {
    {1, "text", NULL, NULL},
    {2, "qr", NULL, NULL},
    {3, "modules", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_Starting[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ProcessState_TouchCard[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_RecoveryErase[] = {
    {1, "id", NULL, NULL},
    {2, "card", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_RecoveryEraseResult[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Request[] = {
    {1, "api", NULL, NULL},
    {2, "id", NULL, NULL},
    {3, "engineHello", "op", NULL},
    {4, "engineStatus", "op", NULL},
    {5, "eventsSubscribe", "op", NULL},
    {6, "settingsGet", "op", NULL},
    {7, "settingsSet", "op", NULL},
    {8, "engineBug", "op", NULL},
    {9, "engineBugAnswer", "op", NULL},
    {10, "engineBugReport", "op", NULL},
    {20, "clipSend", "op", NULL},
    {21, "clipSendMedia", "op", NULL},
    {22, "clipCurrent", "op", NULL},
    {23, "clipMedia", "op", NULL},
    {24, "clipButton", "op", NULL},
    {25, "clipOpened", "op", NULL},
    {26, "clipTook", "op", NULL},
    {27, "clipSync", "op", NULL},
    {28, "clipStanding", "op", NULL},
    {29, "clipFiles", "op", NULL},
    {30, "clipFilesTook", "op", NULL},
    {40, "devicesList", "op", NULL},
    {41, "devicesView", "op", NULL},
    {42, "devicesArrange", "op", NULL},
    {44, "devicesDisplayName", "op", NULL},
    {45, "devicesWhy", "op", NULL},
    {60, "groupSnapshot", "op", NULL},
    {61, "groupNotices", "op", NULL},
    {62, "groupDismiss", "op", NULL},
    {63, "groupRootChangeSeen", "op", NULL},
    {64, "groupLeave", "op", NULL},
    {65, "groupLifetimes", "op", NULL},
    {66, "groupKeyLevel", "op", NULL},
    {68, "recoveryErase", "op", NULL},
    {70, "membersRemove", "op", NULL},
    {71, "membersRights", "op", NULL},
    {72, "membersSecrets", "op", NULL},
    {73, "membersCommands", "op", NULL},
    {74, "membersKeepCopy", "op", NULL},
    {80, "adminsMake", "op", NULL},
    {84, "adminsTake", "op", NULL},
    {85, "adminsAlone", "op", NULL},
    {86, "adminsAskAgain", "op", NULL},
    {90, "commandSend", "op", NULL},
    {91, "actionsList", "op", NULL},
    {92, "actionsSet", "op", NULL},
    {93, "actionsRemove", "op", NULL},
    {100, "awayStatus", "op", NULL},
    {101, "awaySet", "op", NULL},
    {105, "networkHome", "op", NULL},
    {106, "awayServer", "op", NULL},
    {110, "processOpen", "op", NULL},
    {111, "processAnswer", "op", NULL},
    {112, "processNext", "op", NULL},
    {113, "processClose", "op", NULL},
    {114, "processReadInvite", "op", NULL},
    {120, "computerPasteReceive", "op", NULL},
    {121, "computerKeyboard", "op", NULL},
    {122, "computerTv", "op", NULL},
    {130, "stateWatch", "op", NULL},
    {131, "stateGet", "op", NULL},
    {132, "intentCancel", "op", NULL},
    {200, "hostFound", "op", NULL},
    {201, "hostLost", "op", NULL},
    {202, "hostListen", "op", NULL},
    {204, "hostPause", "op", NULL},
    {205, "hostResume", "op", NULL},
    {206, "hostWait", "op", NULL},
    {207, "hostNear", "op", NULL},
    {208, "hostAbilities", "op", NULL},
    {209, "hostEntered", "op", NULL},
    {210, "hostNewDeviceKey", "op", NULL},
    {211, "hostSignDigest", "op", NULL},
    {212, "hostQrRead", "op", NULL},
    {213, "hostCard", "op", NULL},
    {215, "hostNetwork", "op", NULL},
    {216, "hostWireOpen", "op", NULL},
    {217, "hostWireCame", "op", NULL},
    {218, "hostWireTook", "op", NULL},
    {219, "hostWireClose", "op", NULL},
    {220, "hostAttestEvidence", "op", NULL},
    {221, "hostAttestStatus", "op", NULL},
    {222, "hostAttestVerify", "op", NULL},
    {230, "hostPush", "op", NULL},
    {231, "hostRequestServer", "op", NULL},
    {232, "hostRequestAnswer", "op", NULL},
    {240, "hostBugOutbox", "op", NULL},
    {241, "hostBugSent", "op", NULL},
    {250, "hostReleaseCheck", "op", NULL},
    {251, "hostReleaseNamed", "op", NULL},
    {252, "hostReleaseOffer", "op", NULL},
    {253, "hostReleaseHeld", "op", NULL},
    {254, "hostReleaseStore", "op", NULL},
    {255, "hostReleaseGet", "op", NULL},
    {256, "hostReleaseWanted", "op", NULL},
    {260, "hostAdminConfirm", "op", NULL},
    {261, "hostAdminRegisterKey", "op", NULL},
    {300, "auth", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Response[] = {
    {1, "id", NULL, NULL},
    {2, "error", "result", NULL},
    {3, "done", "result", NULL},
    {4, "engineHello", "result", NULL},
    {5, "engineStatus", "result", NULL},
    {6, "settings", "result", NULL},
    {7, "engineBug", "result", NULL},
    {20, "clipSend", "result", NULL},
    {21, "clipSendMedia", "result", NULL},
    {22, "clipCurrent", "result", NULL},
    {23, "clipMedia", "result", NULL},
    {24, "clipButton", "result", NULL},
    {25, "standing", "result", NULL},
    {26, "clipFiles", "result", NULL},
    {40, "devicesList", "result", NULL},
    {41, "devicesView", "result", NULL},
    {43, "devicesDisplayName", "result", NULL},
    {44, "devicesWhy", "result", NULL},
    {60, "groupSnapshot", "result", NULL},
    {61, "groupNotices", "result", NULL},
    {62, "groupLifetimes", "result", NULL},
    {63, "groupKeyLevel", "result", NULL},
    {65, "groupLeave", "result", NULL},
    {68, "recoveryErase", "result", NULL},
    {70, "membersRemove", "result", NULL},
    {71, "membersRights", "result", NULL},
    {74, "membersKeepCopy", "result", NULL},
    {80, "adminsMake", "result", NULL},
    {83, "adminsTake", "result", NULL},
    {85, "adminsAlone", "result", NULL},
    {86, "adminsAskAgain", "result", NULL},
    {91, "actionsList", "result", NULL},
    {100, "away", "result", NULL},
    {110, "processOpen", "result", NULL},
    {111, "processState", "result", NULL},
    {112, "processReadInvite", "result", NULL},
    {120, "computerPasteReceive", "result", NULL},
    {121, "computerKeyboard", "result", NULL},
    {122, "computerTv", "result", NULL},
    {130, "state", "result", NULL},
    {200, "hostListen", "result", NULL},
    {201, "hostWait", "result", NULL},
    {210, "hostNewDeviceKey", "result", NULL},
    {211, "hostSignDigest", "result", NULL},
    {212, "hostQrRead", "result", NULL},
    {213, "hostCard", "result", NULL},
    {221, "hostAttestStatus", "result", NULL},
    {222, "hostAttestVerify", "result", NULL},
    {240, "hostBugOutbox", "result", NULL},
    {250, "hostReleaseCheck", "result", NULL},
    {251, "hostReleaseNamed", "result", NULL},
    {253, "hostReleaseHeld", "result", NULL},
    {256, "hostReleaseWanted", "result", NULL},
    {260, "hostAdminConfirm", "result", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Rights[] = {
    {1, "read", NULL, NULL},
    {2, "publish", NULL, NULL},
    {4, "secrets", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Screen[] = {
    {1, "name", NULL, NULL},
    {2, "version", NULL, NULL},
    {3, "buttons", NULL, NULL},
    {4, "problem", NULL, NULL},
    {5, "wait", NULL, NULL},
    {6, "now", NULL, NULL},
    {10, "move", "content", NULL},
    {11, "joining", "content", NULL},
    {12, "create", "content", NULL},
    {13, "leave", "content", NULL},
    {14, "files", "content", NULL},
    {15, "send", "content", NULL},
    {16, "device", "content", NULL},
    {17, "paste", "content", NULL},
    {18, "copies", "content", NULL},
    {19, "notices", "content", NULL},
    {20, "home", "content", NULL},
    {21, "why", "content", NULL},
    {22, "server", "content", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenClose[] = {
    {1, "screen", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenFiles[] = {
    {1, "lot", NULL, NULL},
    {2, "parts", NULL, NULL},
    {3, "device", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenInput[] = {
    {1, "open", "input", NULL},
    {2, "press", "input", NULL},
    {3, "close", "input", NULL},
    {4, "answer", "input", NULL},
    {5, "event", "input", NULL},
    {6, "engineGone", "input", NULL},
    {7, "engineBack", "input", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenInput_EngineBack[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenInput_EngineGone[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenOpen[] = {
    {1, "screen", NULL, NULL},
    {2, "camera", NULL, values_cbb_api_v1_ScreenOpen_Camera},
    {3, "name", NULL, NULL},
    {4, "request", NULL, NULL},
    {5, "files", NULL, NULL},
    {6, "device", NULL, NULL},
    {7, "closed", NULL, NULL},
    {8, "agreed", NULL, NULL},
    {9, "link", NULL, NULL},
    {10, "carries", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenOutput[] = {
    {1, "requests", NULL, NULL},
    {2, "screens", NULL, NULL},
    {3, "bug", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenPress[] = {
    {1, "screen", NULL, NULL},
    {2, "version", NULL, NULL},
    {3, "button", NULL, NULL},
    {4, "sheet", "with", NULL},
    {5, "card", "with", NULL},
    {6, "device", "with", NULL},
    {7, "code", "with", NULL},
    {8, "media", "with", NULL},
    {9, "files", "with", NULL},
    {10, "going", "with", NULL},
    {11, "name", "with", NULL},
    {12, "forMs", "with", NULL},
    {13, "action", "with", NULL},
    {14, "paste", "with", NULL},
    {15, "mute", "with", NULL},
    {16, "notice", "with", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenPress_DeviceChoice[] = {
    {1, "device", NULL, NULL},
    {2, "stays", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenPress_Mute[] = {
    {1, "device", NULL, NULL},
    {2, "on", NULL, NULL},
    {3, "forMs", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenPress_OfNotice[] = {
    {1, "id", NULL, NULL},
    {2, "card", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ScreenPress_Paste[] = {
    {1, "text", NULL, NULL},
    {2, "parts", NULL, NULL},
    {3, "secret", NULL, NULL},
    {4, "enter", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Screen_Button[] = {
    {1, "name", NULL, NULL},
    {2, "can", NULL, NULL},
    {3, "confirm", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Screen_Wait[] = {
    {1, "what", NULL, values_cbb_api_v1_Screen_Wait_What},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_SendScreen[] = {
    {1, "step", NULL, values_cbb_api_v1_SendScreen_Step},
    {2, "lot", NULL, NULL},
    {3, "sum", NULL, NULL},
    {4, "devices", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_SendScreen_Row[] = {
    {1, "device", NULL, NULL},
    {2, "can", NULL, NULL},
    {3, "why", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ServerScreen[] = {
    {1, "server", NULL, NULL},
    {2, "main", NULL, NULL},
    {3, "next", NULL, NULL},
    {4, "changed", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_ServerScreen_Next[] = {
    {1, "address", NULL, NULL},
    {2, "project", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Settings[] = {
    {1, "maxCopy", NULL, NULL},
    {2, "maxCopyAway", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_SettingsGet[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_SettingsSet[] = {
    {1, "maxCopy", NULL, NULL},
    {2, "maxCopyAway", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Standing[] = {
    {1, "syncOff", NULL, NULL},
    {2, "syncOffUntilMs", NULL, NULL},
    {3, "muted", NULL, NULL},
    {4, "mutedUntilMs", NULL, NULL},
    {5, "by", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_StateGet[] = {
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_StateWatch[] = {
    {1, "haveEpoch", NULL, NULL},
    {2, "haveRevision", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Tile[] = {
    {1, "device", "tile", NULL},
    {2, "collection", "tile", NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_Why[] = {
    {1, "code", NULL, NULL},
    {2, "level", NULL, values_cbb_api_v1_Why_Level},
    {3, "untilMs", NULL, NULL},
    {4, "device", NULL, NULL},
    {5, "devices", NULL, NULL},
    {6, "value", NULL, NULL},
    {7, "detail", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_WhyScreen[] = {
    {1, "reasons", NULL, NULL},
    {2, "over", NULL, NULL},
    {0, NULL, NULL, NULL}
};
static const api_field fields_cbb_api_v1_WhyScreen_Row[] = {
    {1, "why", NULL, NULL},
    {2, "button", NULL, NULL},
    {0, NULL, NULL, NULL}
};

const api_message api_messages[] = {
    {&cbb_api_v1_ActionInfo_msg, fields_cbb_api_v1_ActionInfo},
    {&cbb_api_v1_ActionsList_msg, fields_cbb_api_v1_ActionsList},
    {&cbb_api_v1_ActionsListResult_msg, fields_cbb_api_v1_ActionsListResult},
    {&cbb_api_v1_ActionsRemove_msg, fields_cbb_api_v1_ActionsRemove},
    {&cbb_api_v1_ActionsSet_msg, fields_cbb_api_v1_ActionsSet},
    {&cbb_api_v1_AdminsAlone_msg, fields_cbb_api_v1_AdminsAlone},
    {&cbb_api_v1_AdminsAloneResult_msg, fields_cbb_api_v1_AdminsAloneResult},
    {&cbb_api_v1_AdminsAskAgain_msg, fields_cbb_api_v1_AdminsAskAgain},
    {&cbb_api_v1_AdminsAskAgainResult_msg, fields_cbb_api_v1_AdminsAskAgainResult},
    {&cbb_api_v1_AdminsMake_msg, fields_cbb_api_v1_AdminsMake},
    {&cbb_api_v1_AdminsMakeResult_msg, fields_cbb_api_v1_AdminsMakeResult},
    {&cbb_api_v1_AdminsTake_msg, fields_cbb_api_v1_AdminsTake},
    {&cbb_api_v1_AdminsTakeResult_msg, fields_cbb_api_v1_AdminsTakeResult},
    {&cbb_api_v1_Allowed_msg, fields_cbb_api_v1_Allowed},
    {&cbb_api_v1_AppState_msg, fields_cbb_api_v1_AppState},
    {&cbb_api_v1_Away_msg, fields_cbb_api_v1_Away},
    {&cbb_api_v1_AwayServer_msg, fields_cbb_api_v1_AwayServer},
    {&cbb_api_v1_AwaySet_msg, fields_cbb_api_v1_AwaySet},
    {&cbb_api_v1_AwayStatus_msg, fields_cbb_api_v1_AwayStatus},
    {&cbb_api_v1_Can_msg, fields_cbb_api_v1_Can},
    {&cbb_api_v1_Capabilities_msg, fields_cbb_api_v1_Capabilities},
    {&cbb_api_v1_ClipButton_msg, fields_cbb_api_v1_ClipButton},
    {&cbb_api_v1_ClipButtonResult_msg, fields_cbb_api_v1_ClipButtonResult},
    {&cbb_api_v1_ClipCurrent_msg, fields_cbb_api_v1_ClipCurrent},
    {&cbb_api_v1_ClipCurrentResult_msg, fields_cbb_api_v1_ClipCurrentResult},
    {&cbb_api_v1_ClipFiles_msg, fields_cbb_api_v1_ClipFiles},
    {&cbb_api_v1_ClipFilesMoving_msg, fields_cbb_api_v1_ClipFilesMoving},
    {&cbb_api_v1_ClipFilesResult_msg, fields_cbb_api_v1_ClipFilesResult},
    {&cbb_api_v1_ClipFilesTook_msg, fields_cbb_api_v1_ClipFilesTook},
    {&cbb_api_v1_ClipMedia_msg, fields_cbb_api_v1_ClipMedia},
    {&cbb_api_v1_ClipMediaResult_msg, fields_cbb_api_v1_ClipMediaResult},
    {&cbb_api_v1_ClipOpened_msg, fields_cbb_api_v1_ClipOpened},
    {&cbb_api_v1_ClipSend_msg, fields_cbb_api_v1_ClipSend},
    {&cbb_api_v1_ClipSendMedia_msg, fields_cbb_api_v1_ClipSendMedia},
    {&cbb_api_v1_ClipSendMediaResult_msg, fields_cbb_api_v1_ClipSendMediaResult},
    {&cbb_api_v1_ClipSendResult_msg, fields_cbb_api_v1_ClipSendResult},
    {&cbb_api_v1_ClipStanding_msg, fields_cbb_api_v1_ClipStanding},
    {&cbb_api_v1_ClipSync_msg, fields_cbb_api_v1_ClipSync},
    {&cbb_api_v1_ClipTook_msg, fields_cbb_api_v1_ClipTook},
    {&cbb_api_v1_ClipTookResult_msg, fields_cbb_api_v1_ClipTookResult},
    {&cbb_api_v1_Collection_msg, fields_cbb_api_v1_Collection},
    {&cbb_api_v1_Command_msg, fields_cbb_api_v1_Command},
    {&cbb_api_v1_CommandSend_msg, fields_cbb_api_v1_CommandSend},
    {&cbb_api_v1_CommandSend_Action_msg, fields_cbb_api_v1_CommandSend_Action},
    {&cbb_api_v1_CommandSend_Empty_msg, fields_cbb_api_v1_CommandSend_Empty},
    {&cbb_api_v1_CommandSend_Mute_msg, fields_cbb_api_v1_CommandSend_Mute},
    {&cbb_api_v1_CommandSend_Paste_msg, fields_cbb_api_v1_CommandSend_Paste},
    {&cbb_api_v1_ComputerKeyboard_msg, fields_cbb_api_v1_ComputerKeyboard},
    {&cbb_api_v1_ComputerKeyboardResult_msg, fields_cbb_api_v1_ComputerKeyboardResult},
    {&cbb_api_v1_ComputerKeyboard_Empty_msg, fields_cbb_api_v1_ComputerKeyboard_Empty},
    {&cbb_api_v1_ComputerKeyboard_Settings_msg, fields_cbb_api_v1_ComputerKeyboard_Settings},
    {&cbb_api_v1_ComputerPasteReceive_msg, fields_cbb_api_v1_ComputerPasteReceive},
    {&cbb_api_v1_ComputerPasteReceiveResult_msg, fields_cbb_api_v1_ComputerPasteReceiveResult},
    {&cbb_api_v1_ComputerTv_msg, fields_cbb_api_v1_ComputerTv},
    {&cbb_api_v1_ComputerTvResult_msg, fields_cbb_api_v1_ComputerTvResult},
    {&cbb_api_v1_ComputerTvResult_Tv_msg, fields_cbb_api_v1_ComputerTvResult_Tv},
    {&cbb_api_v1_ComputerTv_Add_msg, fields_cbb_api_v1_ComputerTv_Add},
    {&cbb_api_v1_ComputerTv_Empty_msg, fields_cbb_api_v1_ComputerTv_Empty},
    {&cbb_api_v1_ComputerTv_Pastes_msg, fields_cbb_api_v1_ComputerTv_Pastes},
    {&cbb_api_v1_ComputerTv_Type_msg, fields_cbb_api_v1_ComputerTv_Type},
    {&cbb_api_v1_CopiesScreen_msg, fields_cbb_api_v1_CopiesScreen},
    {&cbb_api_v1_CopiesScreen_Row_msg, fields_cbb_api_v1_CopiesScreen_Row},
    {&cbb_api_v1_Copy_msg, fields_cbb_api_v1_Copy},
    {&cbb_api_v1_CreateScreen_msg, fields_cbb_api_v1_CreateScreen},
    {&cbb_api_v1_Device_msg, fields_cbb_api_v1_Device},
    {&cbb_api_v1_DeviceCan_msg, fields_cbb_api_v1_DeviceCan},
    {&cbb_api_v1_DeviceRef_msg, fields_cbb_api_v1_DeviceRef},
    {&cbb_api_v1_DeviceScreen_msg, fields_cbb_api_v1_DeviceScreen},
    {&cbb_api_v1_DeviceScreen_Action_msg, fields_cbb_api_v1_DeviceScreen_Action},
    {&cbb_api_v1_DeviceScreen_Grey_msg, fields_cbb_api_v1_DeviceScreen_Grey},
    {&cbb_api_v1_DevicesArrange_msg, fields_cbb_api_v1_DevicesArrange},
    {&cbb_api_v1_DevicesArrange_Into_msg, fields_cbb_api_v1_DevicesArrange_Into},
    {&cbb_api_v1_DevicesArrange_Move_msg, fields_cbb_api_v1_DevicesArrange_Move},
    {&cbb_api_v1_DevicesArrange_New_msg, fields_cbb_api_v1_DevicesArrange_New},
    {&cbb_api_v1_DevicesArrange_Out_msg, fields_cbb_api_v1_DevicesArrange_Out},
    {&cbb_api_v1_DevicesArrange_Rename_msg, fields_cbb_api_v1_DevicesArrange_Rename},
    {&cbb_api_v1_DevicesArrange_Reset_msg, fields_cbb_api_v1_DevicesArrange_Reset},
    {&cbb_api_v1_DevicesArrange_Ungroup_msg, fields_cbb_api_v1_DevicesArrange_Ungroup},
    {&cbb_api_v1_DevicesDisplayName_msg, fields_cbb_api_v1_DevicesDisplayName},
    {&cbb_api_v1_DevicesDisplayNameResult_msg, fields_cbb_api_v1_DevicesDisplayNameResult},
    {&cbb_api_v1_DevicesList_msg, fields_cbb_api_v1_DevicesList},
    {&cbb_api_v1_DevicesListResult_msg, fields_cbb_api_v1_DevicesListResult},
    {&cbb_api_v1_DevicesView_msg, fields_cbb_api_v1_DevicesView},
    {&cbb_api_v1_DevicesViewResult_msg, fields_cbb_api_v1_DevicesViewResult},
    {&cbb_api_v1_DevicesWhy_msg, fields_cbb_api_v1_DevicesWhy},
    {&cbb_api_v1_DevicesWhyResult_msg, fields_cbb_api_v1_DevicesWhyResult},
    {&cbb_api_v1_Done_msg, fields_cbb_api_v1_Done},
    {&cbb_api_v1_Endpoint_msg, fields_cbb_api_v1_Endpoint},
    {&cbb_api_v1_EngineBug_msg, fields_cbb_api_v1_EngineBug},
    {&cbb_api_v1_EngineBugAnswer_msg, fields_cbb_api_v1_EngineBugAnswer},
    {&cbb_api_v1_EngineBugReport_msg, fields_cbb_api_v1_EngineBugReport},
    {&cbb_api_v1_EngineBugResult_msg, fields_cbb_api_v1_EngineBugResult},
    {&cbb_api_v1_EngineConfig_msg, fields_cbb_api_v1_EngineConfig},
    {&cbb_api_v1_EngineConfig_Fake_msg, fields_cbb_api_v1_EngineConfig_Fake},
    {&cbb_api_v1_EngineHello_msg, fields_cbb_api_v1_EngineHello},
    {&cbb_api_v1_EngineHelloResult_msg, fields_cbb_api_v1_EngineHelloResult},
    {&cbb_api_v1_EngineStatus_msg, fields_cbb_api_v1_EngineStatus},
    {&cbb_api_v1_EngineStatusResult_msg, fields_cbb_api_v1_EngineStatusResult},
    {&cbb_api_v1_Error_msg, fields_cbb_api_v1_Error},
    {&cbb_api_v1_Event_msg, fields_cbb_api_v1_Event},
    {&cbb_api_v1_Event_Halted_msg, fields_cbb_api_v1_Event_Halted},
    {&cbb_api_v1_Event_JoinRequest_msg, fields_cbb_api_v1_Event_JoinRequest},
    {&cbb_api_v1_Event_RootChanged_msg, fields_cbb_api_v1_Event_RootChanged},
    {&cbb_api_v1_EventsSubscribe_msg, fields_cbb_api_v1_EventsSubscribe},
    {&cbb_api_v1_EventsSubscribeResult_msg, fields_cbb_api_v1_EventsSubscribeResult},
    {&cbb_api_v1_Files_msg, fields_cbb_api_v1_Files},
    {&cbb_api_v1_FilesMoving_msg, fields_cbb_api_v1_FilesMoving},
    {&cbb_api_v1_FilesScreen_msg, fields_cbb_api_v1_FilesScreen},
    {&cbb_api_v1_FilesScreen_Came_msg, fields_cbb_api_v1_FilesScreen_Came},
    {&cbb_api_v1_FilesScreen_Going_msg, fields_cbb_api_v1_FilesScreen_Going},
    {&cbb_api_v1_FilesScreen_Opened_msg, fields_cbb_api_v1_FilesScreen_Opened},
    {&cbb_api_v1_FilesScreen_Sum_msg, fields_cbb_api_v1_FilesScreen_Sum},
    {&cbb_api_v1_GroupDismiss_msg, fields_cbb_api_v1_GroupDismiss},
    {&cbb_api_v1_GroupKeyLevel_msg, fields_cbb_api_v1_GroupKeyLevel},
    {&cbb_api_v1_GroupKeyLevelResult_msg, fields_cbb_api_v1_GroupKeyLevelResult},
    {&cbb_api_v1_GroupLeave_msg, fields_cbb_api_v1_GroupLeave},
    {&cbb_api_v1_GroupLeaveResult_msg, fields_cbb_api_v1_GroupLeaveResult},
    {&cbb_api_v1_GroupLifetimes_msg, fields_cbb_api_v1_GroupLifetimes},
    {&cbb_api_v1_GroupLifetimesResult_msg, fields_cbb_api_v1_GroupLifetimesResult},
    {&cbb_api_v1_GroupNotices_msg, fields_cbb_api_v1_GroupNotices},
    {&cbb_api_v1_GroupNoticesResult_msg, fields_cbb_api_v1_GroupNoticesResult},
    {&cbb_api_v1_GroupRootChangeSeen_msg, fields_cbb_api_v1_GroupRootChangeSeen},
    {&cbb_api_v1_GroupSnapshot_msg, fields_cbb_api_v1_GroupSnapshot},
    {&cbb_api_v1_GroupSnapshotResult_msg, fields_cbb_api_v1_GroupSnapshotResult},
    {&cbb_api_v1_HomeScreen_msg, fields_cbb_api_v1_HomeScreen},
    {&cbb_api_v1_HostAbilities_msg, fields_cbb_api_v1_HostAbilities},
    {&cbb_api_v1_HostAdminConfirm_msg, fields_cbb_api_v1_HostAdminConfirm},
    {&cbb_api_v1_HostAdminConfirmResult_msg, fields_cbb_api_v1_HostAdminConfirmResult},
    {&cbb_api_v1_HostAdminRegisterKey_msg, fields_cbb_api_v1_HostAdminRegisterKey},
    {&cbb_api_v1_HostAttestEvidence_msg, fields_cbb_api_v1_HostAttestEvidence},
    {&cbb_api_v1_HostAttestStatus_msg, fields_cbb_api_v1_HostAttestStatus},
    {&cbb_api_v1_HostAttestStatusResult_msg, fields_cbb_api_v1_HostAttestStatusResult},
    {&cbb_api_v1_HostAttestVerify_msg, fields_cbb_api_v1_HostAttestVerify},
    {&cbb_api_v1_HostAttestVerifyResult_msg, fields_cbb_api_v1_HostAttestVerifyResult},
    {&cbb_api_v1_HostBugOutbox_msg, fields_cbb_api_v1_HostBugOutbox},
    {&cbb_api_v1_HostBugOutboxResult_msg, fields_cbb_api_v1_HostBugOutboxResult},
    {&cbb_api_v1_HostBugOutboxResult_Post_msg, fields_cbb_api_v1_HostBugOutboxResult_Post},
    {&cbb_api_v1_HostBugSent_msg, fields_cbb_api_v1_HostBugSent},
    {&cbb_api_v1_HostCard_msg, fields_cbb_api_v1_HostCard},
    {&cbb_api_v1_HostCardResult_msg, fields_cbb_api_v1_HostCardResult},
    {&cbb_api_v1_HostCard_Open_msg, fields_cbb_api_v1_HostCard_Open},
    {&cbb_api_v1_HostCard_Seal_msg, fields_cbb_api_v1_HostCard_Seal},
    {&cbb_api_v1_HostEntered_msg, fields_cbb_api_v1_HostEntered},
    {&cbb_api_v1_HostFound_msg, fields_cbb_api_v1_HostFound},
    {&cbb_api_v1_HostListen_msg, fields_cbb_api_v1_HostListen},
    {&cbb_api_v1_HostListenResult_msg, fields_cbb_api_v1_HostListenResult},
    {&cbb_api_v1_HostLost_msg, fields_cbb_api_v1_HostLost},
    {&cbb_api_v1_HostNear_msg, fields_cbb_api_v1_HostNear},
    {&cbb_api_v1_HostNetwork_msg, fields_cbb_api_v1_HostNetwork},
    {&cbb_api_v1_HostNewDeviceKey_msg, fields_cbb_api_v1_HostNewDeviceKey},
    {&cbb_api_v1_HostNewDeviceKeyResult_msg, fields_cbb_api_v1_HostNewDeviceKeyResult},
    {&cbb_api_v1_HostPause_msg, fields_cbb_api_v1_HostPause},
    {&cbb_api_v1_HostPush_msg, fields_cbb_api_v1_HostPush},
    {&cbb_api_v1_HostPush_Huawei_msg, fields_cbb_api_v1_HostPush_Huawei},
    {&cbb_api_v1_HostPush_UnifiedPush_msg, fields_cbb_api_v1_HostPush_UnifiedPush},
    {&cbb_api_v1_HostQrRead_msg, fields_cbb_api_v1_HostQrRead},
    {&cbb_api_v1_HostQrReadResult_msg, fields_cbb_api_v1_HostQrReadResult},
    {&cbb_api_v1_HostReleaseCheck_msg, fields_cbb_api_v1_HostReleaseCheck},
    {&cbb_api_v1_HostReleaseCheckResult_msg, fields_cbb_api_v1_HostReleaseCheckResult},
    {&cbb_api_v1_HostReleaseCheck_Root_msg, fields_cbb_api_v1_HostReleaseCheck_Root},
    {&cbb_api_v1_HostReleaseGet_msg, fields_cbb_api_v1_HostReleaseGet},
    {&cbb_api_v1_HostReleaseHeld_msg, fields_cbb_api_v1_HostReleaseHeld},
    {&cbb_api_v1_HostReleaseHeldResult_msg, fields_cbb_api_v1_HostReleaseHeldResult},
    {&cbb_api_v1_HostReleaseNamed_msg, fields_cbb_api_v1_HostReleaseNamed},
    {&cbb_api_v1_HostReleaseNamedResult_msg, fields_cbb_api_v1_HostReleaseNamedResult},
    {&cbb_api_v1_HostReleaseOffer_msg, fields_cbb_api_v1_HostReleaseOffer},
    {&cbb_api_v1_HostReleaseStore_msg, fields_cbb_api_v1_HostReleaseStore},
    {&cbb_api_v1_HostReleaseWanted_msg, fields_cbb_api_v1_HostReleaseWanted},
    {&cbb_api_v1_HostReleaseWantedResult_msg, fields_cbb_api_v1_HostReleaseWantedResult},
    {&cbb_api_v1_HostRequest_msg, fields_cbb_api_v1_HostRequest},
    {&cbb_api_v1_HostRequestAnswer_msg, fields_cbb_api_v1_HostRequestAnswer},
    {&cbb_api_v1_HostRequestAnswer_End_msg, fields_cbb_api_v1_HostRequestAnswer_End},
    {&cbb_api_v1_HostRequestAnswer_Head_msg, fields_cbb_api_v1_HostRequestAnswer_Head},
    {&cbb_api_v1_HostRequestServer_msg, fields_cbb_api_v1_HostRequestServer},
    {&cbb_api_v1_HostRequest_Field_msg, fields_cbb_api_v1_HostRequest_Field},
    {&cbb_api_v1_HostRequest_Send_msg, fields_cbb_api_v1_HostRequest_Send},
    {&cbb_api_v1_HostResume_msg, fields_cbb_api_v1_HostResume},
    {&cbb_api_v1_HostSignDigest_msg, fields_cbb_api_v1_HostSignDigest},
    {&cbb_api_v1_HostSignDigestResult_msg, fields_cbb_api_v1_HostSignDigestResult},
    {&cbb_api_v1_HostWait_msg, fields_cbb_api_v1_HostWait},
    {&cbb_api_v1_HostWaitResult_msg, fields_cbb_api_v1_HostWaitResult},
    {&cbb_api_v1_HostWire_msg, fields_cbb_api_v1_HostWire},
    {&cbb_api_v1_HostWireCame_msg, fields_cbb_api_v1_HostWireCame},
    {&cbb_api_v1_HostWireClose_msg, fields_cbb_api_v1_HostWireClose},
    {&cbb_api_v1_HostWireOpen_msg, fields_cbb_api_v1_HostWireOpen},
    {&cbb_api_v1_HostWireTook_msg, fields_cbb_api_v1_HostWireTook},
    {&cbb_api_v1_IntentCancel_msg, fields_cbb_api_v1_IntentCancel},
    {&cbb_api_v1_JoiningScreen_msg, fields_cbb_api_v1_JoiningScreen},
    {&cbb_api_v1_LeaveScreen_msg, fields_cbb_api_v1_LeaveScreen},
    {&cbb_api_v1_MediaPart_msg, fields_cbb_api_v1_MediaPart},
    {&cbb_api_v1_MembersCommands_msg, fields_cbb_api_v1_MembersCommands},
    {&cbb_api_v1_MembersCommandsResult_msg, fields_cbb_api_v1_MembersCommandsResult},
    {&cbb_api_v1_MembersKeepCopy_msg, fields_cbb_api_v1_MembersKeepCopy},
    {&cbb_api_v1_MembersKeepCopyResult_msg, fields_cbb_api_v1_MembersKeepCopyResult},
    {&cbb_api_v1_MembersRemove_msg, fields_cbb_api_v1_MembersRemove},
    {&cbb_api_v1_MembersRemoveResult_msg, fields_cbb_api_v1_MembersRemoveResult},
    {&cbb_api_v1_MembersRights_msg, fields_cbb_api_v1_MembersRights},
    {&cbb_api_v1_MembersRightsResult_msg, fields_cbb_api_v1_MembersRightsResult},
    {&cbb_api_v1_MembersSecrets_msg, fields_cbb_api_v1_MembersSecrets},
    {&cbb_api_v1_MembersSecretsResult_msg, fields_cbb_api_v1_MembersSecretsResult},
    {&cbb_api_v1_MoveScreen_msg, fields_cbb_api_v1_MoveScreen},
    {&cbb_api_v1_MoveScreen_Row_msg, fields_cbb_api_v1_MoveScreen_Row},
    {&cbb_api_v1_NetworkHome_msg, fields_cbb_api_v1_NetworkHome},
    {&cbb_api_v1_Notice_msg, fields_cbb_api_v1_Notice},
    {&cbb_api_v1_Notice_ArgsEntry_msg, fields_cbb_api_v1_Notice_ArgsEntry},
    {&cbb_api_v1_NoticesScreen_msg, fields_cbb_api_v1_NoticesScreen},
    {&cbb_api_v1_NoticesScreen_Row_msg, fields_cbb_api_v1_NoticesScreen_Row},
    {&cbb_api_v1_PasteScreen_msg, fields_cbb_api_v1_PasteScreen},
    {&cbb_api_v1_Pending_msg, fields_cbb_api_v1_Pending},
    {&cbb_api_v1_ProcessAnswer_msg, fields_cbb_api_v1_ProcessAnswer},
    {&cbb_api_v1_ProcessAnswerResult_msg, fields_cbb_api_v1_ProcessAnswerResult},
    {&cbb_api_v1_ProcessAnswer_Card_msg, fields_cbb_api_v1_ProcessAnswer_Card},
    {&cbb_api_v1_ProcessAnswer_Found_msg, fields_cbb_api_v1_ProcessAnswer_Found},
    {&cbb_api_v1_ProcessAnswer_LeaveOut_msg, fields_cbb_api_v1_ProcessAnswer_LeaveOut},
    {&cbb_api_v1_ProcessAnswer_Sheet_msg, fields_cbb_api_v1_ProcessAnswer_Sheet},
    {&cbb_api_v1_ProcessClose_msg, fields_cbb_api_v1_ProcessClose},
    {&cbb_api_v1_ProcessCloseResult_msg, fields_cbb_api_v1_ProcessCloseResult},
    {&cbb_api_v1_ProcessNext_msg, fields_cbb_api_v1_ProcessNext},
    {&cbb_api_v1_ProcessOpen_msg, fields_cbb_api_v1_ProcessOpen},
    {&cbb_api_v1_ProcessOpenResult_msg, fields_cbb_api_v1_ProcessOpenResult},
    {&cbb_api_v1_ProcessOpen_AddDevice_msg, fields_cbb_api_v1_ProcessOpen_AddDevice},
    {&cbb_api_v1_ProcessOpen_AdmitRequest_msg, fields_cbb_api_v1_ProcessOpen_AdmitRequest},
    {&cbb_api_v1_ProcessOpen_ChangeRoot_msg, fields_cbb_api_v1_ProcessOpen_ChangeRoot},
    {&cbb_api_v1_ProcessOpen_CreateGroup_msg, fields_cbb_api_v1_ProcessOpen_CreateGroup},
    {&cbb_api_v1_ProcessOpen_Invite_msg, fields_cbb_api_v1_ProcessOpen_Invite},
    {&cbb_api_v1_ProcessOpen_Join_msg, fields_cbb_api_v1_ProcessOpen_Join},
    {&cbb_api_v1_ProcessOpen_Join_OwnCode_msg, fields_cbb_api_v1_ProcessOpen_Join_OwnCode},
    {&cbb_api_v1_ProcessReadInvite_msg, fields_cbb_api_v1_ProcessReadInvite},
    {&cbb_api_v1_ProcessReadInviteResult_msg, fields_cbb_api_v1_ProcessReadInviteResult},
    {&cbb_api_v1_ProcessState_msg, fields_cbb_api_v1_ProcessState},
    {&cbb_api_v1_ProcessState_Carried_msg, fields_cbb_api_v1_ProcessState_Carried},
    {&cbb_api_v1_ProcessState_Closed_msg, fields_cbb_api_v1_ProcessState_Closed},
    {&cbb_api_v1_ProcessState_Confirm_msg, fields_cbb_api_v1_ProcessState_Confirm},
    {&cbb_api_v1_ProcessState_Connecting_msg, fields_cbb_api_v1_ProcessState_Connecting},
    {&cbb_api_v1_ProcessState_Done_msg, fields_cbb_api_v1_ProcessState_Done},
    {&cbb_api_v1_ProcessState_Failed_msg, fields_cbb_api_v1_ProcessState_Failed},
    {&cbb_api_v1_ProcessState_NeedCode_msg, fields_cbb_api_v1_ProcessState_NeedCode},
    {&cbb_api_v1_ProcessState_NeedKey_msg, fields_cbb_api_v1_ProcessState_NeedKey},
    {&cbb_api_v1_ProcessState_Preview_msg, fields_cbb_api_v1_ProcessState_Preview},
    {&cbb_api_v1_ProcessState_Preview_Row_msg, fields_cbb_api_v1_ProcessState_Preview_Row},
    {&cbb_api_v1_ProcessState_SentToRoot_msg, fields_cbb_api_v1_ProcessState_SentToRoot},
    {&cbb_api_v1_ProcessState_ShowCode_msg, fields_cbb_api_v1_ProcessState_ShowCode},
    {&cbb_api_v1_ProcessState_ShowCode_Announce_msg, fields_cbb_api_v1_ProcessState_ShowCode_Announce},
    {&cbb_api_v1_ProcessState_ShowFingerprint_msg, fields_cbb_api_v1_ProcessState_ShowFingerprint},
    {&cbb_api_v1_ProcessState_ShowRecovery_msg, fields_cbb_api_v1_ProcessState_ShowRecovery},
    {&cbb_api_v1_ProcessState_Starting_msg, fields_cbb_api_v1_ProcessState_Starting},
    {&cbb_api_v1_ProcessState_TouchCard_msg, fields_cbb_api_v1_ProcessState_TouchCard},
    {&cbb_api_v1_RecoveryErase_msg, fields_cbb_api_v1_RecoveryErase},
    {&cbb_api_v1_RecoveryEraseResult_msg, fields_cbb_api_v1_RecoveryEraseResult},
    {&cbb_api_v1_Request_msg, fields_cbb_api_v1_Request},
    {&cbb_api_v1_Response_msg, fields_cbb_api_v1_Response},
    {&cbb_api_v1_Rights_msg, fields_cbb_api_v1_Rights},
    {&cbb_api_v1_Screen_msg, fields_cbb_api_v1_Screen},
    {&cbb_api_v1_ScreenClose_msg, fields_cbb_api_v1_ScreenClose},
    {&cbb_api_v1_ScreenFiles_msg, fields_cbb_api_v1_ScreenFiles},
    {&cbb_api_v1_ScreenInput_msg, fields_cbb_api_v1_ScreenInput},
    {&cbb_api_v1_ScreenInput_EngineBack_msg, fields_cbb_api_v1_ScreenInput_EngineBack},
    {&cbb_api_v1_ScreenInput_EngineGone_msg, fields_cbb_api_v1_ScreenInput_EngineGone},
    {&cbb_api_v1_ScreenOpen_msg, fields_cbb_api_v1_ScreenOpen},
    {&cbb_api_v1_ScreenOutput_msg, fields_cbb_api_v1_ScreenOutput},
    {&cbb_api_v1_ScreenPress_msg, fields_cbb_api_v1_ScreenPress},
    {&cbb_api_v1_ScreenPress_DeviceChoice_msg, fields_cbb_api_v1_ScreenPress_DeviceChoice},
    {&cbb_api_v1_ScreenPress_Mute_msg, fields_cbb_api_v1_ScreenPress_Mute},
    {&cbb_api_v1_ScreenPress_OfNotice_msg, fields_cbb_api_v1_ScreenPress_OfNotice},
    {&cbb_api_v1_ScreenPress_Paste_msg, fields_cbb_api_v1_ScreenPress_Paste},
    {&cbb_api_v1_Screen_Button_msg, fields_cbb_api_v1_Screen_Button},
    {&cbb_api_v1_Screen_Wait_msg, fields_cbb_api_v1_Screen_Wait},
    {&cbb_api_v1_SendScreen_msg, fields_cbb_api_v1_SendScreen},
    {&cbb_api_v1_SendScreen_Row_msg, fields_cbb_api_v1_SendScreen_Row},
    {&cbb_api_v1_ServerScreen_msg, fields_cbb_api_v1_ServerScreen},
    {&cbb_api_v1_ServerScreen_Next_msg, fields_cbb_api_v1_ServerScreen_Next},
    {&cbb_api_v1_Settings_msg, fields_cbb_api_v1_Settings},
    {&cbb_api_v1_SettingsGet_msg, fields_cbb_api_v1_SettingsGet},
    {&cbb_api_v1_SettingsSet_msg, fields_cbb_api_v1_SettingsSet},
    {&cbb_api_v1_Standing_msg, fields_cbb_api_v1_Standing},
    {&cbb_api_v1_StateGet_msg, fields_cbb_api_v1_StateGet},
    {&cbb_api_v1_StateWatch_msg, fields_cbb_api_v1_StateWatch},
    {&cbb_api_v1_Tile_msg, fields_cbb_api_v1_Tile},
    {&cbb_api_v1_Why_msg, fields_cbb_api_v1_Why},
    {&cbb_api_v1_WhyScreen_msg, fields_cbb_api_v1_WhyScreen},
    {&cbb_api_v1_WhyScreen_Row_msg, fields_cbb_api_v1_WhyScreen_Row},
    {NULL, NULL}
};
