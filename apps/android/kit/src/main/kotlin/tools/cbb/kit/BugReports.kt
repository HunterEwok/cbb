// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.EngineBug
import cbb.api.v1.EngineBugAnswer
import cbb.api.v1.EngineBugReport
import cbb.api.v1.EngineBugResult
import cbb.api.v1.HostBugOutbox
import cbb.api.v1.HostBugSent
import cbb.api.v1.Request
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

/**
 * Bug reports (docs/api.md, "Bug reports"): the app files a break with the
 * engine, which builds, filters and seals the report and keeps what was
 * sent and what the person allowed in its folder; one report waits for the
 * person's answer. The engine posts nothing itself: this class posts what
 * it hands out with [post], which takes the URL and the body and returns
 * the server's answer, or throws when the report did not go.
 */
class BugReports(
    private val engine: Engine,
    private val post: (url: String, body: ByteArray) -> String,
) {
    /**
     * The report that waits: as "Technical details" shows it, what the app
     * does ([action]: `ask`, `send` or `skip`), whether the dialog offers
     * "Always allow", and the version that fixes this break.
     */
    class Offer(val action: String, val text: String, val details: String, val offerAlways: Boolean, val fixedIn: String)

    /**
     * The break the app tells: [kind] `panic` or `error`, the error's [name]
     * (its code), message and details, the build and device, CBB's [log]
     * (oldest first) and [names] that must not leave the device.
     */
    class Input(
        val kind: String,
        val name: String,
        val message: String,
        val details: String,
        val build: String = "",
        val model: String = "",
        val arch: String = "",
        val log: List<String> = emptyList(),
        val names: List<String> = emptyList(),
    )

    private fun offer(r: EngineBugResult?): Offer? {
        val b = r ?: throw Engine.Mismatch("engine.bug")
        if (b.report.isEmpty()) return null
        return Offer(b.action, b.report, b.details, b.offer_always, b.fixed_in)
    }

    /** Files a break; the report that waits for the person's answer, or null when none does. */
    fun file(i: Input): Offer? {
        val r = EngineBugReport(
            kind = i.kind,
            error = cbb.api.v1.Error(code = i.name, message = i.message, details = i.details),
            build = i.build,
            model = i.model,
            arch = i.arch,
            log = i.log,
            app = "android",
            names = i.names,
        )
        return offer(engine.call(Request(engine_bug_report = r)).engine_bug)
    }

    /** The report that waits for the person's answer, or null. */
    fun waiting(): Offer? = offer(engine.call(Request(engine_bug = EngineBug())).engine_bug)

    /** The person's answer: allow sends the report (and with [always] every later one by itself). */
    fun answer(allow: Boolean, always: Boolean = false) {
        engine.call(Request(engine_bug_answer = EngineBugAnswer(allow = allow, always = always)))
    }

    /**
     * Posts the reports the engine hands out: the allowed ones and those
     * that wait to go again, as when the network is back. Returns how many
     * went.
     */
    fun send(): Int {
        val posts = engine.call(Request(host_bug_outbox = HostBugOutbox())).host_bug_outbox?.posts
            ?: throw Engine.Mismatch("host.bug.outbox")
        return posts.count { p ->
            val fixed = runCatching {
                val answer = post(p.url, p.body.toByteArray())
                runCatching { Json.parseToJsonElement(answer).jsonObject["fixed_in"]?.jsonPrimitive?.content }
                    .getOrNull().orEmpty()
            }.getOrNull()
            engine.call(Request(host_bug_sent = HostBugSent(fingerprint = p.fingerprint, ok = fixed != null, fixed_in = fixed.orEmpty())))
            fixed != null
        }
    }
}
