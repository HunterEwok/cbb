<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 70c81a9230d2 -->
# Mitandao inayozuia miunganisho

Kwa yeyote ambaye vifaa vyake husawazisha kupitia intaneti kwenye data ya simu, lakini si kwenye Wi-Fi ya hoteli, ofisi au shule.

> Mipangilio ya toleo la 0.6.3 kwa mitandao kama hiyo iko katika [mwongozo wake wenyewe](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/blocked-networks.md).

## Mtandao unaona nini

Kifaa hufikia [seva ya kikundi chako](over-the-internet.md) kupitia HTTPS yenye TLS 1.3: `cbb.tools` kwenye mlango wa TCP 443, mlango wa kila tovuti, au seva yako mwenyewe kwenye mlango wake, 8765 isipokuwa ulichagua mwingine. Mtandao huona anwani ya seva, mlango, wakati kifaa kinapozungumza na ni kiasi gani. Hauoni nakala zako zozote. Uchunguzi wa karibu unaweza kutofautisha muunganisho huo na ule wa kivinjari, kwa hiyo mtandao unaotaka kuuzuia unaweza.

## Kinachosaidia

| Mtandao | Kinachosaidia |
|---|---|
| unakuomba uingie kwenye ukurasa wa wavuti kwanza | Fungua kivinjari na uingie |
| unazuia mlango wa seva yako mwenyewe | Mlango 443. Weka seva [nyuma ya seva ya wavuti](../admin/server.md#behind-a-web-server) yenye tovuti na cheti, kisha ukipe kikundi kiungo kipya |
| unazuia anwani ya seva | Seva yako mwenyewe kwenye anwani nyingine, data ya simu, au VPN ambayo mfumo wako huendesha na ambayo mtandao unairuhusu |
| unaruhusu orodha ya anwani pekee kupita | Data ya simu, mtandao mwingine, au VPN kama hiyo |

Seva yako mwenyewe huonekana kama tovuti ikiwa nyuma ya tovuti halisi kwenye mlango 443 pekee, ikiwa na cheti cha CA ya umma. Kwa cheti inachotengeneza yenyewe, yeyote anayeunganishwa nayo anaweza kujua kuwa si tovuti. Kisha njia ya siri iliyo kwenye kiungo chake huwazuia wageni na haifichi chochote.

Vifaa viwili kwenye mtandao mmoja havihitaji seva: huunganishwa moja kwa moja pale mtandao unaporuhusu vifaa kufikiana.
