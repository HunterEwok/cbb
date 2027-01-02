// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the service makes of a label, as docs/design.md, "Labels on Linux",
//! says it. tools/e2e/labels.sh asks real kernels for theirs.

use super::*;

const ENFORCING: &str = "cbb-service (enforce)";
const COMPLAINING: &str = "cbb-service (complain)";
const SERVICE: &str = "system_u:system_r:cbb_t:s0";
const CLIENT: &str = "unconfined_u:unconfined_r:cbb_client_t:s0-s0:c0.c1023";
const WINDOW: &str = "unconfined_u:unconfined_r:cbb_desktop_t:s0-s0:c0.c1023";
const USER: &str = "unconfined_u:unconfined_r:unconfined_t:s0-s0:c0.c1023";

/// Labels that are not CBB's own, whatever part of the name they have.
const OTHERS: [&str; 20] = [
    "unconfined",
    "cbb//&unconfined (enforce)",
    "unconfined//&cbb (enforce)",
    "cbb//&firefox (enforce)",
    "cbb//&firefox (mixed)",
    "cbb//child (enforce)",
    ":other:cbb (enforce)",
    "cbb-service (enforce)",
    "cbb2 (enforce)",
    "cbb-desktop",
    "cbb-desktop2 (enforce)",
    "acbb-desktop (enforce)",
    "cbb-desktop//&unconfined (enforce)",
    "cbb//&cbb-desktop (enforce)",
    "/usr/local/bin/cbb-desktop (enforce)",
    "acbb (enforce)",
    "CBB (enforce)",
    "/usr/local/bin/cbb (enforce)",
    "firefox (enforce)",
    "cbb",
];

#[test]
fn without_a_label_of_its_own_the_service_goes_by_the_socket() {
    for own in [
        "",
        "unconfined",
        "cbb (enforce)",
        "docker-default (enforce)",
        "cbb-service//&docker-default (enforce)",
        USER,
        "system_u:system_r:unconfined_service_t:s0",
        "system_u:system_r:cbb_test_t:s0",
    ] {
        for peer in [None, Some("unconfined"), Some("cbb (enforce)"), Some(USER), Some(CLIENT)] {
            for switch in [false, true] {
                assert_eq!(judge(own, switch, peer), Verdict::None, "{own:?} {peer:?}");
            }
        }
    }
}

#[test]
fn a_kernel_that_does_not_say_the_other_label_refuses_nobody() {
    for (own, switch) in [(ENFORCING, false), (COMPLAINING, false), (SERVICE, false), (SERVICE, true)] {
        assert_eq!(judge(own, switch, None), Verdict::Unknown, "{own} {switch}");
    }
}

#[test]
fn an_enforcing_service_takes_only_the_enforced_labels() {
    for own in ["cbb", "cbb-desktop"] {
        assert_eq!(judge(ENFORCING, false, Some(&format!("{own} (enforce)"))), Verdict::Own, "{own}");
        for mode in ["complain", "kill", "unconfined", "mixed"] {
            let l = format!("{own} ({mode})");
            assert_eq!(judge(ENFORCING, false, Some(&l)), Verdict::Refused(l.clone()));
        }
    }
    for l in OTHERS.into_iter().chain([""]) {
        assert_eq!(judge(ENFORCING, false, Some(l)), Verdict::Refused(l.into()));
    }
}

/// Where the system keeps programs without a profile from taking one whole,
/// as Ubuntu since 25.04, systemd starts the service under both.
#[test]
fn the_service_goes_by_its_profile_also_beside_none() {
    let (enforcing, complaining) = ("cbb-service//&unconfined (enforce)", "cbb-service//&unconfined (complain)");
    assert_eq!(judge(enforcing, false, Some("cbb (enforce)")), Verdict::Own);
    for l in ["unconfined", "cbb//&unconfined (enforce)", "cbb (complain)"] {
        assert_eq!(judge(enforcing, false, Some(l)), Verdict::Refused(l.into()));
    }
    assert_eq!(judge(enforcing, false, None), Verdict::Unknown);
    assert_eq!(judge(complaining, false, Some("cbb (complain)")), Verdict::Own);
    assert_eq!(judge(complaining, false, Some("unconfined")), Verdict::Observed("unconfined".into()));
}

#[test]
fn a_complaining_service_only_logs_the_others() {
    for l in ["cbb (complain)", "cbb (enforce)", "cbb-desktop (complain)", "cbb-desktop (enforce)"] {
        assert_eq!(judge(COMPLAINING, false, Some(l)), Verdict::Own, "{l}");
    }
    for l in OTHERS {
        assert_eq!(judge(COMPLAINING, false, Some(l)), Verdict::Observed(l.into()));
    }
}

#[test]
fn the_switch_of_selinux_is_not_asked_under_apparmor() {
    assert_eq!(judge(ENFORCING, true, Some("unconfined")), Verdict::Refused("unconfined".into()));
    assert_eq!(judge(COMPLAINING, true, Some("unconfined")), Verdict::Observed("unconfined".into()));
}

#[test]
fn selinux_goes_by_the_domain_alone() {
    for l in [
        CLIENT,
        WINDOW,
        "staff_u:staff_r:cbb_client_t:s0",
        "system_u:system_r:cbb_client_t:s0",
        "system_u:system_r:cbb_desktop_t:s0",
    ] {
        assert_eq!(judge(SERVICE, true, Some(l)), Verdict::Own, "{l}");
        assert_eq!(judge(SERVICE, false, Some(l)), Verdict::Own, "{l}");
    }
    for l in [
        USER,
        SERVICE,
        "system_u:system_r:cbb_label_t:s0",
        "unconfined_u:unconfined_r:cbb_client_t2:s0",
        "unconfined_u:unconfined_r:cbb_desktop_t2:s0",
        "unconfined_u:object_r:cbb_desktop_exec_t:s0",
        "unconfined_u:unconfined_r:xcbb_client_t:s0",
        // The name in another place of the context says nothing.
        "cbb_client_t:unconfined_r:unconfined_t:s0",
        "unconfined_u:cbb_client_t:unconfined_t:s0",
        "unconfined_u:unconfined_r:unconfined_t:cbb_client_t",
        "unconfined_u:unconfined_r:unconfined_t:s0:cbb_client_t:s0",
        "cbb_client_t",
        "",
    ] {
        assert_eq!(judge(SERVICE, true, Some(l)), Verdict::Refused(l.into()));
        assert_eq!(judge(SERVICE, false, Some(l)), Verdict::Observed(l.into()));
    }
    // A label of the other system is none of this one's.
    assert_eq!(judge(SERVICE, true, Some("cbb (enforce)")), Verdict::Refused("cbb (enforce)".into()));
    assert_eq!(judge(ENFORCING, true, Some(CLIENT)), Verdict::Refused(CLIENT.into()));
}

#[test]
fn a_connection_without_cbb_profiles_is_decided_by_the_socket() {
    let (_a, b) = UnixStream::pair().unwrap();
    assert_eq!(of(&b), Verdict::None);
}
