// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Says when the phone is on another network (docs/mailbox-client.md, "Another network"):
// the engine then looks whether its connections still live. The system tells
// the app about the network at other changes too, so only another network,
// other addresses and another gateway count, and that the system lets the app
// on the network again.
import { connection } from '@kit.NetworkKit';
import { BusinessError } from '@kit.BasicServicesKit';
import { Errors } from './Errors';

export class NetworkChanges {
  private told: () => void;
  private system: connection.NetConnection | null = null;
  // Where the phone's connections go out; '' without a network.
  private way: string = '';
  private net: number = -1;
  private blocked: boolean = false;

  constructor(told: () => void) {
    this.told = told;
  }

  // Asks the system for the changes from now on, for as long as the app runs.
  follow(): void {
    try {
      // The system calls at once with the network that is there: no change.
      const at = connection.getDefaultNetSync();
      if (at.netId > 0) {
        this.net = at.netId;
        this.way = NetworkChanges.wayOf(at.netId, connection.getConnectionPropertiesSync(at));
      }
    } catch (e) {
      Errors.log(`network: where the phone is: ${(e as BusinessError).code}`);
    }
    try {
      const system = connection.createNetConnection();
      this.system = system;
      system.register((e: BusinessError) => {
        if (e) {
          this.silent(e);
        }
      });
      system.on('netConnectionPropertiesChange', (i: connection.NetConnectionPropertyInfo) => {
        this.net = i.netHandle.netId;
        this.now(NetworkChanges.wayOf(this.net, i.connectionProperties));
      });
      system.on('netLost', (at: connection.NetHandle) => {
        // The next one may be there already.
        if (at.netId === this.net) {
          this.net = -1;
          this.now('');
        }
      });
      system.on('netBlockStatusChange', (i: connection.NetBlockStatusInfo) => {
        const again = this.blocked && !i.blocked;
        this.blocked = i.blocked;
        if (again) {
          this.told();
        }
      });
    } catch (e) {
      this.silent(e as BusinessError);
    }
  }

  // Without it the engine finds a dead connection later.
  private silent(e: BusinessError): void {
    Errors.log(`network: the system does not say when it changes: ${e.code} ${e.message}`);
  }

  private now(way: string): void {
    if (way !== this.way) {
      this.way = way;
      this.told();
    }
  }

  private static wayOf(net: number, p: connection.ConnectionProperties): string {
    const far = (a: string): boolean => !a.toLowerCase().startsWith('fe80') && !a.startsWith('169.254.');
    const own = p.linkAddresses.map((l: connection.LinkAddress): string => l.address.address).filter(far);
    const out = p.routes.filter((r: connection.RouteInfo): boolean => r.isDefaultRoute)
      .map((r: connection.RouteInfo): string => `${r.interface} ${r.gateway.address}`);
    return `${net} | ${own.sort().join(' ')} | ${out.sort().join(', ')}`;
  }
}
