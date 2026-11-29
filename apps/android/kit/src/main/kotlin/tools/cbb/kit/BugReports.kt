// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.HostBugAllow
import cbb.api.v1.HostBugPending
import cbb.api.v1.HostBugReport
import cbb.api.v1.HostBugResult
import cbb.api.v1.HostBugSent
import cbb.api.v1.Request
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import okio.ByteString.Companion.toByteString

/**
 * The bug report (docs/core-api.md, "Bug reports"): the engine's host.bug
 * operations (docs/api.md) build and seal the report and keep the state;
 * this class keeps that state where [load] and [save] say (the app's
 * settings), posts with [post] and sends again what waits. [post] takes the
 * URL and the body and returns the server's answer, or throws when the
 * report did not go.
 */
class BugReports(
    private val engine: Engine,
    private val load: () -> String?,
    private val save: (String) -> Unit,
    private val post: (url: String, body: ByteArray) -> String,
    private val now: () -> Long = System::currentTimeMillis,
) {
    /**
     * What the core made of a break: the report as "Technical details" shows
     * it, the body to post, what the app does ([action]: `ask`, `send` or
     * `skip`), whether the dialog offers "Always allow", and the version that
     * fixes this break, as the server said.
     */
    class Offer(
        val action: String,
        val report: JsonObject,
        val fingerprint: String,
        val version: String,
        val post: String,
        val url: String,
        val offerAlways: Boolean,
        val fixedIn: String,
    ) {
        /** The report as text, for "Technical details". */
        val text: String get() = report.toString()
    }

    /**
     * The break the app tells: [kind] `panic` or `error`, the error's
     * [name] (its code), message and details, the app and system, CBB's [log]
     * (oldest first) and [names] that must not leave the device.
     */
    class Input(
        val kind: String,
        val name: String,
        val message: String,
        val details: String,
        val app: String,
        val version: String,
        val build: String = "",
        val os: String = "",
        val osVersion: String = "",
        val model: String = "",
        val arch: String = "",
        val log: List<String> = emptyList(),
        val names: List<String> = emptyList(),
    )

    private fun state() = load().orEmpty().toByteArray().toByteString()

    private fun keep(r: HostBugResult?) = save((r ?: throw Engine.Mismatch("host.bug")).state.utf8())

    /** What the core makes of a break, with the state kept. */
    @Synchronized
    fun offer(i: Input): Offer {
        val b = HostBugReport(
            kind = i.kind,
            error = cbb.api.v1.Error(code = i.name, message = i.message, details = i.details),
            app = i.app,
            version = i.version,
            build = i.build,
            os = i.os,
            os_version = i.osVersion,
            model = i.model,
            arch = i.arch,
            log = i.log.joinToString("\n"),
            names = i.names,
            now_ms = now(),
            state = state(),
        )
        val a = engine.call(Request(host_bug_report = b)).host_bug_report ?: throw Engine.Mismatch("host.bug.report")
        val report = Json.parseToJsonElement(a.report).jsonObject
        return Offer(
            action = a.action,
            report = report,
            fingerprint = a.fingerprint,
            version = report["version"]?.jsonPrimitive?.content.orEmpty(),
            post = a.post.utf8(),
            url = a.url,
            offerAlways = a.offer_always,
            fixedIn = a.fixed_in,
        )
    }

    /** The user allowed a report, and maybe always. */
    @Synchronized
    fun allow(always: Boolean) {
        keep(engine.call(Request(host_bug_allow = HostBugAllow(state = state(), always = always))).host_bug)
    }

    /**
     * Posts the report; one that does not go waits and goes with [resend].
     * Returns the version the server says fixes the break, empty when it
     * says none, or null when the report did not go.
     */
    fun send(o: Offer): String? = send(o.fingerprint, o.version, o.post, o.url)

    private fun send(fingerprint: String, version: String, body: String, url: String): String? {
        if (body.isEmpty()) return null
        val fixed = runCatching {
            val answer = post(url, body.toByteArray())
            runCatching { Json.parseToJsonElement(answer).jsonObject["fixed_in"]?.jsonPrimitive?.content }
                .getOrNull().orEmpty()
        }.getOrNull()
        synchronized(this) {
            val sent = HostBugSent(
                state = state(),
                fingerprint = fingerprint,
                version = version,
                post = body.toByteArray().toByteString(),
                ok = fixed != null,
                fixed_in = fixed.orEmpty(),
                now_ms = now(),
            )
            keep(engine.call(Request(host_bug_sent = sent)).host_bug)
        }
        return fixed
    }

    /** Sends the reports that wait, as when the network is back; returns how many went. */
    fun resend(url: String = URL): Int {
        val queue = synchronized(this) {
            val a = engine.call(Request(host_bug_pending = HostBugPending(state = state(), now_ms = now()))).host_bug
                ?: throw Engine.Mismatch("host.bug.pending")
            keep(a)
            a.queue
        }
        return queue.count { q -> send(q.fingerprint, q.version, q.post.utf8(), url) != null }
    }

    companion object {
        /** Where reports go (cbb_core::bug::URL). */
        const val URL = "https://bug.cbb.tools/"
    }
}
