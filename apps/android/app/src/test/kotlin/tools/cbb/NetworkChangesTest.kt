// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.net.InetAddresses
import android.net.IpPrefix
import android.net.LinkAddress
import android.net.LinkProperties
import android.net.Network
import android.net.RouteInfo
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode
import org.robolectric.shadows.ShadowNetwork
import org.robolectric.util.ReflectionHelpers
import org.robolectric.util.ReflectionHelpers.ClassParameter
import java.net.InetAddress

/** The engine hears of another network, and of nothing else that the system says of one. */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class NetworkChangesTest {
    private var told = 0
    private val changes = NetworkChanges { told++ }
    private val home = ShadowNetwork.newInstance(1)

    /** Android makes these two only for itself. */
    private fun link(address: String, gateway: String) = LinkProperties().apply {
        val ip = { text: String -> InetAddresses.parseNumericAddress(text) }
        val own = { text: String, bits: Int ->
            ReflectionHelpers.callConstructor(
                LinkAddress::class.java, ClassParameter.from(InetAddress::class.java, ip(text)), ClassParameter.from(Int::class.java, bits),
            )
        }
        interfaceName = "wlan0"
        setLinkAddresses(listOf(own(address, 24), own("fe80::1", 64)))
        addRoute(
            ReflectionHelpers.callConstructor(
                RouteInfo::class.java,
                ClassParameter.from(IpPrefix::class.java, null),
                ClassParameter.from(InetAddress::class.java, ip(gateway)),
                ClassParameter.from(String::class.java, "wlan0"),
            ),
        )
    }

    private fun on(network: Network, address: String = "192.0.2.5", gateway: String = "192.0.2.1"): Int {
        val before = told
        changes.onLinkPropertiesChanged(network, link(address, gateway))
        return told - before
    }

    @Test
    fun onlyAnotherNetworkCounts() {
        assertEquals("the first one", 1, on(home))
        assertEquals("the same again", 0, on(home))
        assertEquals("another address", 1, on(home, address = "192.0.2.6"))
        assertEquals("another gateway", 1, on(home, address = "192.0.2.6", gateway = "192.0.2.9"))
        assertEquals("another network with the same addresses", 1, on(ShadowNetwork.newInstance(2), "192.0.2.6", "192.0.2.9"))
    }

    @Test
    fun aLostNetworkCountsUnlessTheNextIsThere() {
        val mobile = ShadowNetwork.newInstance(2)
        on(home)
        on(mobile)
        changes.onLost(home)
        assertEquals(2, told)
        changes.onLost(mobile)
        assertEquals(3, told)
        assertEquals("it is back", 1, on(home))
    }

    @Test
    fun theEndOfSleepCounts() {
        on(home)
        for (blocked in listOf(false, true, true, false, false)) changes.onBlockedStatusChanged(home, blocked)
        assertEquals(2, told)
    }

    @Test
    fun theSystemTakesIt() {
        changes.follow(ApplicationProvider.getApplicationContext())
        assertEquals(0, told)
    }
}
