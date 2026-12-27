// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.util.Log

/**
 * Calls [told] when the phone is on another network (docs/mailbox-client.md, "Another
 * network"): the engine then looks whether its connections still live. The
 * system tells the app about its default network at every change of the signal
 * too, so [told] runs only when the network, its addresses or its gateways are
 * others, and when the system lets the app on the network again after the phone
 * slept.
 *
 * The calls come on a thread of the system's, one after another.
 */
class NetworkChanges(private val told: () -> Unit) : ConnectivityManager.NetworkCallback() {
    /** Where the phone's connections go out. */
    data class Way(val network: Network, val addresses: Set<String>, val gateways: Set<String>) {
        companion object {
            fun of(network: Network, link: LinkProperties) = Way(
                network,
                link.linkAddresses.filterNot { it.address.isLinkLocalAddress }.map { "$it" }.toSet(),
                link.routes.filter { it.isDefaultRoute }.map { "${it.`interface`} ${it.gateway}" }.toSet(),
            )
        }
    }

    private var way: Way? = null
    private var blocked = false

    /** Asks the system for the changes from now on, for as long as the app runs. */
    fun follow(context: Context) {
        try {
            val system = context.applicationContext.getSystemService(ConnectivityManager::class.java)
            // The system calls at once with the network that is there: no change.
            way = system.activeNetwork?.let { n -> system.getLinkProperties(n)?.let { Way.of(n, it) } }
            system.registerDefaultNetworkCallback(this)
        } catch (e: RuntimeException) {
            // Without it the engine finds a dead connection later.
            Log.w(TAG, "the system does not say when the network changes", e)
        }
    }

    private fun now(on: Way?) {
        if (on == way) return
        way = on
        told()
    }

    override fun onLinkPropertiesChanged(network: Network, link: LinkProperties) = now(Way.of(network, link))

    override fun onLost(network: Network) {
        // The next one may be there already.
        if (network == way?.network) now(null)
    }

    override fun onBlockedStatusChanged(network: Network, blocked: Boolean) {
        val again = this.blocked && !blocked
        this.blocked = blocked
        if (again) told()
    }

    private companion object {
        const val TAG = "cbb"
    }
}
