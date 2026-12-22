// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.util.Log
import tools.cbb.kit.Discovery
import tools.cbb.kit.FoundMember
import java.net.Inet4Address
import java.net.Inet6Address
import java.net.InetAddress
import java.net.InetSocketAddress

private const val TAG = "cbb"

/**
 * Browses for the Linux members with NsdManager: the services of type
 * _cbb._tcp, resolved one at a time to an address, a port and
 * the TXT record. It holds a multicast lock while it browses, as some Wi-Fi
 * drivers drop mDNS answers without one.
 *
 * onChange gets the members found now, after every change, on NsdManager's
 * thread. On Android 17 and later the app needs ACCESS_LOCAL_NETWORK first.
 */
class NsdBrowser(context: Context, private val onChange: (Set<FoundMember>) -> Unit) {
    private val nsd = context.getSystemService(NsdManager::class.java)
    private val multicast = context.applicationContext.getSystemService(WifiManager::class.java)
        .createMulticastLock("cbb").apply { setReferenceCounted(false) }

    private val lock = Any()
    // Both bounded: anyone on the network may announce _cbb._tcp. Past
    // MAX_KEPT a new member waits until one is lost; the engine prefers the
    // devices the group's records name among those it is handed.
    private val found = mutableMapOf<String, Pair<FoundMember, List<InetSocketAddress>>>()
    private val pending = ArrayDeque<NsdServiceInfo>()
    private var resolving = false
    private var running = false

    private val discovery = object : NsdManager.DiscoveryListener {
        override fun onDiscoveryStarted(serviceType: String) {}
        override fun onDiscoveryStopped(serviceType: String) {}
        override fun onStartDiscoveryFailed(serviceType: String, errorCode: Int) {
            synchronized(lock) { running = false }
        }

        override fun onStopDiscoveryFailed(serviceType: String, errorCode: Int) {}

        override fun onServiceFound(info: NsdServiceInfo) {
            synchronized(lock) {
                if (pending.size >= MAX_KEPT || pending.any { it.serviceName == info.serviceName }) return
                pending.addLast(info)
            }
            resolveNext()
        }

        override fun onServiceLost(info: NsdServiceInfo) {
            val changed = synchronized(lock) { found.remove(info.serviceName) != null }
            if (changed) publish()
        }
    }

    fun start(): Unit = synchronized(lock) {
        if (running) return
        running = true
        multicast.acquire()
        nsd.discoverServices(Discovery.SERVICE_TYPE, NsdManager.PROTOCOL_DNS_SD, discovery)
    }

    fun stop(): Unit = synchronized(lock) {
        if (!running) return
        running = false
        runCatching { nsd.stopServiceDiscovery(discovery) }.onFailure { Log.w(TAG, "stopping the search for devices", it) }
        if (multicast.isHeld) multicast.release()
        pending.clear()
        found.clear()
    }

    /** The best address of a found member, to dial. */
    fun address(device: String): InetSocketAddress? = addresses(device).firstOrNull()

    /** Every address of a found member, best first ([usable]). */
    fun addresses(device: String): List<InetSocketAddress> = synchronized(lock) { found[device]?.second.orEmpty() }

    /** NsdManager resolves one service at a time before Android 14; the found ones wait their turn. */
    private fun resolveNext() {
        val info = synchronized(lock) {
            if (resolving || !running) return
            pending.removeFirstOrNull()?.also { resolving = true } ?: return
        }
        @Suppress("DEPRECATION")
        nsd.resolveService(
            info,
            object : NsdManager.ResolveListener {
                override fun onResolveFailed(serviceInfo: NsdServiceInfo, errorCode: Int) = done()

                override fun onServiceResolved(r: NsdServiceInfo) {
                    val m = Discovery.member(r.serviceName, r.attributes)
                    val hosts = usable(hostsOf(r))
                    if (m != null && hosts.isNotEmpty()) {
                        val kept = synchronized(lock) {
                            if (found.size >= MAX_KEPT && m.device !in found) return@synchronized false
                            found[m.device] = m to hosts.map { InetSocketAddress(it, r.port) }
                            true
                        }
                        if (kept) publish()
                    }
                    done()
                }
            },
        )
    }

    /** Every address NSD resolved: all of them from Android 14, the one it picked before. */
    private fun hostsOf(r: NsdServiceInfo): List<InetAddress> =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            r.hostAddresses
        } else {
            @Suppress("DEPRECATION")
            listOfNotNull(r.host)
        }

    private fun done() {
        synchronized(lock) { resolving = false }
        resolveNext()
    }

    private fun publish() = onChange(synchronized(lock) { found.values.map { it.first }.toSet() })

    companion object {
        /** The most members kept found or waiting to resolve: as many as a group has devices (records::MAX_DEVICES). */
        const val MAX_KEPT = 256

        /**
         * The addresses worth dialing, best first: IPv4, then IPv6 that is
         * not link-local. A link-local IPv6 address (fe80::) reaches nothing
         * without its interface, which the engine's address does not carry,
         * so it stays only when NSD gave nothing else.
         */
        fun usable(hosts: List<InetAddress>): List<InetAddress> {
            val linkLocal = { a: InetAddress -> a is Inet6Address && a.isLinkLocalAddress }
            val good = hosts.filterNot(linkLocal).sortedBy { if (it is Inet4Address) 0 else 1 }
            return good.ifEmpty { hosts }.distinct()
        }
    }
}
