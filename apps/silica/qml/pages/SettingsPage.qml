// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "screens.js" as S
import "text.js" as T

// Settings (docs/apps.md, Settings): the language and the notifications first,
// then the group's server, the switch for the advanced ones, leaving the group
// and about. The colours follow the phone's ambience, as every Silica app's do.
Page {
    id: page
    property int taps: 0
    // How the last change of the admin PIN went.
    property string pinNote
    readonly property var group: app.member.state.group || {}
    readonly property var server: (app.member.state.internet || {}).server || {}
    readonly property bool more: app.flows.home && app.advanced
    readonly property bool owner: more && app.member.root
    // The keys of the group owner lie in the chip of this phone, which asks the
    // person each time.
    readonly property bool chip: group.ownerKey === "chip"
    readonly property double mega: 1024 * 1024

    Component.onCompleted: app.readLimits()

    // A lifetime as the settings show it: whole minutes, else seconds.
    function lifetime(ms) {
        var s = Math.round(ms / 1000)
        return s >= 60 && s % 60 === 0 ? T.t("ttl_minutes", s / 60) : T.t("ttl_seconds", s)
    }
    function size(bytes) {
        return T.size(bytes)
    }
    function copies() {
        var names = app.member.devices.filter(function(d) { return d.groupCopy === true }).map(function(d) { return d.name })
        return names.length > 0 ? app.listed(names) : T.t("only_device")
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width

            PageHeader { title: T.t("settings_title") }

            ComboBox {
                id: language
                objectName: "language"
                label: T.t("settings_language")
                description: app.languagePending ? T.t("settings_language_later") : ""
                property var codes: ["", "en", "zh", "es", "ru", "ar", "sw", "he", "hi"]
                currentIndex: Math.max(codes.indexOf(app.language), 0)
                // The languages by their own names, which no translation changes.
                menu: ContextMenu {
                    Repeater {
                        model: language.codes
                        MenuItem {
                            text: modelData === "" ? T.t("settings_language_phone") : app.languageName(modelData)
                            onClicked: app.language = modelData
                        }
                    }
                }
            }

            Column {
                visible: app.flows.home
                width: parent.width
                SectionHeader { text: T.t("settings_notifications") }
                Repeater {
                    model: ["devices", "admins", "takeover"]
                    TextSwitch {
                        objectName: "notify." + modelData
                        text: T.t("notify_kind_" + modelData)
                        automaticCheck: false
                        checked: app.events.isOn(modelData)
                        onClicked: {
                            app.events.setOn(modelData, !checked)
                            checked = app.events.isOn(modelData)
                        }
                    }
                }
            }

            // What the last change made here said, a refusal above all.
            Note {}
            WideButton {
                objectName: "note.close"
                visible: app.message !== ""
                text: T.t("close")
                onClicked: app.say("")
            }

            ActionRow {
                objectName: S.SV.screen
                visible: app.flows.home && app.member.state.internet !== undefined
                text: T.t("kind_server")
                value: page.server.project || !page.server.endpoint ? "cbb.tools" : page.server.endpoint
                onClicked: app.flows.openServer()
            }
            TextSwitch {
                objectName: "advanced"
                visible: app.flows.home
                text: T.t("advanced_settings")
                automaticCheck: false
                checked: app.advanced
                onClicked: app.advanced = !app.advanced
            }

            Loader {
                active: page.more
                visible: active
                width: parent.width
                sourceComponent: Component {
                    Column {
                        SectionHeader { text: T.t("why_screen") }
                        WhySection {}
                    }
                }
            }

            // How large the files may be that this phone sends or takes at
            // once.
            Column {
                visible: page.more && app.limits.maxCopy !== undefined
                width: parent.width
                SectionHeader { text: T.t("size_files") }
                ChoiceRow {
                    objectName: "max-copy"
                    label: T.t("local_network")
                    choices: [25, 50, 100, 250, 500, 1024].map(function(n) { return n * page.mega })
                    current: app.limits.maxCopy || 0
                    shown: page.size
                    onChosen: app.setLimits({ maxCopy: value })
                }
                ChoiceRow {
                    objectName: "max-copy-away"
                    label: T.t("over_internet")
                    choices: [25, 50, 100, 250, 500, 1024].map(function(n) { return n * page.mega })
                    current: app.limits.maxCopyAway || 0
                    shown: page.size
                    onChosen: app.setLimits({ maxCopyAway: value })
                }
                Para {
                    kind: "hint"
                    text: T.t("most_device_sends")
                }
            }

            // The settings of the main device. How long a copy and a secret
            // live has the engine's bounds: 1 min to 1 h, and 5 s to 1 min.
            Column {
                visible: page.owner
                width: parent.width
                SectionHeader { text: T.t("settings_group") }
                ChoiceRow {
                    objectName: "ttl"
                    label: T.t("settings_ttl_copies")
                    choices: [60000, 300000, 900000, 1800000, 3600000]
                    current: page.group.copyTtlMs || 300000
                    shown: page.lifetime
                    onChosen: app.setTtl(value, 0)
                }
                ChoiceRow {
                    objectName: "ttl-secret"
                    label: T.t("settings_ttl_secrets")
                    choices: [5000, 15000, 30000, 60000]
                    current: page.group.secretTtlMs || 60000
                    shown: page.lifetime
                    onChosen: app.setTtl(0, value)
                }
                ActionRow {
                    objectName: S.GC.screen
                    text: T.t("copy_group")
                    value: page.copies()
                    onClicked: pageStack.push(Qt.resolvedUrl("CopiesPage.qml"))
                }
                TextSwitch {
                    objectName: "key-level"
                    text: T.t("settings_require_attestation")
                    description: T.t("settings_require_attestation_note")
                    automaticCheck: false
                    checked: page.group.keyLevel === "KEY_PROVEN"
                    enabled: !app.busy
                    onClicked: app.setKeyLevel(checked ? "hardware" : "proven")
                }
                SectionHeader { text: T.t("admins") }
                TextSwitch {
                    objectName: "admins-alone"
                    text: T.t("add_without_asking")
                    description: T.t(page.chip ? "available_groups_key" : "cbb_asks_you")
                    automaticCheck: false
                    checked: page.group.adminsAlone === true
                    enabled: !page.chip && !app.busy
                    onClicked: app.setAdminsAlone(!checked)
                }
            }

            // A rare step, for a lost main device: the group moves to this
            // phone with the recovery key (MV).
            Column {
                visible: page.more && !app.member.root
                width: parent.width
                spacing: Theme.paddingMedium
                SectionHeader { text: T.t("change_root") }
                Para {
                    kind: "hint"
                    text: T.t("change_root_tip")
                }
                WideButton {
                    objectName: S.MV.screen
                    enabled: !app.flows.busy
                    text: T.t("change_root")
                    onClicked: app.flows.openMove()
                }
            }

            // What works but is no promise of 1.0 (docs/apps.md, "The lab").
            Column {
                visible: page.more
                width: parent.width
                SectionHeader { text: T.t("lab") }
                ActionRow {
                    objectName: "keyboard"
                    text: T.t("keyboard_switch")
                    value: T.t(!app.keyboard.on ? "lab_off" : app.keyboard.state === "connected" ? "lab_connected"
                             : app.keyboard.state === "failed" ? "lab_failed" : "lab_on")
                    onClicked: pageStack.push(Qt.resolvedUrl("KeyboardPage.qml"))
                }
            }

            // The admin PIN, which the TEE checks.
            Column {
                visible: app.adminPin === "set" || app.adminPin === "locked" || page.pinNote !== ""
                width: parent.width
                spacing: Theme.paddingMedium
                SectionHeader { text: T.t("pin_title") }
                Para {
                    objectName: "pin.note"
                    kind: app.adminPin === "locked" ? "error" : ""
                    text: app.adminPin === "locked" ? T.t("pin_locked_settings") : page.pinNote
                }
                WideButton {
                    objectName: "pin.change"
                    visible: app.adminPin === "set"
                    text: T.t("pin_change")
                    onClicked: pageStack.push(Qt.resolvedUrl("ChangePinDialog.qml"))
                }
            }
            Connections {
                target: app
                onPinChanged: page.pinNote = ok ? T.t("pin_changed")
                                           : locked ? ""
                                           : triesLeft > 0 ? T.t("pin_tries", triesLeft)
                                           : triesLeft === 0 ? T.t("pin_some_used")
                                           : T.t("pin_not_changed")
            }

            Column {
                visible: app.flows.home
                width: parent.width
                spacing: Theme.paddingMedium
                SectionHeader { text: T.t("settings_leave") }
                Para {
                    kind: "hint"
                    text: T.t(app.member.root ? "leave_footer_root" : app.member.closed ? "why_group_closed_d" : "leave_footer")
                }
                LeaveButton {}
            }

            SectionHeader { text: T.t("settings_about") }
            // Seven taps show the switch for the error details, as the build
            // number shows the developer options.
            ActionRow {
                objectName: "version"
                text: T.t("settings_version")
                value: app.version
                onClicked: page.taps++
            }
            TextSwitch {
                objectName: "error-details"
                visible: page.taps >= 7 || app.errorDetails
                text: T.t("settings_error_details")
                description: T.t("settings_error_details_note")
                automaticCheck: false
                checked: app.errorDetails
                onClicked: app.errorDetails = !app.errorDetails
            }
            // Within the app, as the stores ask.
            ActionRow {
                objectName: "privacy"
                text: T.t("privacy_policy")
                onClicked: Qt.openUrlExternally(T.site("privacy.html"))
            }
            ActionRow {
                objectName: "source"
                text: T.t("source")
                onClicked: Qt.openUrlExternally("https://github.com/HunterEwok/cbb")
            }
        }
        VerticalScrollDecorator {}
    }
}
