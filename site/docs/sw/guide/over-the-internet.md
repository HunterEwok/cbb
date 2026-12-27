<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: e79996fc56c4 -->
# Kupitia intaneti

Kwa yeyote anayetaka vifaa vyake viendelee kusawazisha nje ya mtandao wake wa karibu. Kwenye ukurasa huu, unaifanya mojawapo ya kompyuta zako kuwa **kitovu** na unawasha usawazishaji kupitia intaneti kwenye vifaa vyako vingine.

> Kwa toleo la 0.6.3 kikundi hufikia kitovu chake kwa njia nyingine, na toleo hilo haliwezi kukutana na toleo lililo kwenye ukurasa huu. Hatua zake ziko katika [mwongozo wake wenyewe](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/over-the-internet.md).

Kwenye mtandao wa karibu, vifaa vyako huunganishwa moja kwa moja. Kupitia intaneti, hukutana kwenye kitovu: hicho hupitisha kile ambacho vifaa vyako hutumiana na hukihifadhi kwa kifaa kilicholala. Seva ya kitovu haiwezi kusoma chochote kati ya hivyo. Tazama [Jinsi inavyofanya kazi](how-it-works.md#over-the-internet-the-hub) na [Faragha: nani anaona nini](privacy.md).

## 1. Chagua kitovu

**Kitovu** ni kompyuta, kipanga njia au bodi ndogo ya kikundi chako inayoendesha Linux, OpenWrt, macOS au FreeBSD. Kompyuta ya Windows, simu, saa na [usakinishaji wa Linux bila root](install.md#without-sudo-rootless) kamwe si kitovu.

- **Hubaki kimewashwa.** Chagua seva ya nyumbani, NAS, kipanga njia au Raspberry Pi. Wakati kitovu cha kikundi kimezimwa, vifaa vyako husawazisha kwenye mtandao wa karibu pekee.
- **Intaneti inakifikia.** Kitovu kinahitaji anwani yake yenyewe ya umma ya IPv4, au kipanga njia chenye anwani kama hiyo kinachoelekeza mlango wa TCP kwake.
- **Vinaweza kuwa kadhaa.** Kitovu kisipojibu kwa dakika moja, kifaa huenda kwenye kitovu kinachofuata kinachokijua.

## 2. Kiwashe kwenye kitovu

Endesha amri hizi kwenye kitovu. Kwenye kipanga njia cha OpenWrt tayari wewe ni `root`, kwa hiyo acha `sudo`.

1. Washa usawazishaji kupitia intaneti na uukubali:

   ```sh
   sudo cbb global on
   ```

   **Matokeo:** Kompyuta yenye anwani yake yenyewe ya umma sasa ni kitovu, na unaweza kuruka hatua mbili zinazofuata.

2. Nyuma ya kipanga njia, taja anwani ambayo intaneti hufikia mtandao wako, pamoja na mlango:

   ```sh
   sudo cbb global hub 203.0.113.7:8765
   ```

   Jina la kikoa linaloelekeza kwenye mtandao wako linafanya kazi pia. Amri huuliza kama ifungue mlango huo kwenye ngome ya kompyuta hii.

3. Katika mipangilio ya kipanga njia chako, elekeza **mlango huo wa TCP** kwenda kwenye kitovu. Tafuta **Port Forwarding** au **Virtual Server**.

Programu zina swichi ileile: washa **Intaneti** katika programu ya Mac au programu ya trei. Kwenye ukurasa wa kompyuta yako nyingine, **Kifanye kitovu** huifanya kuwa kitovu, mara tu mtumiaji wake mwenyewe anapowasha **Intaneti** huko na anwani inapoelekeza kwake.

## 3. Kiwashe kwenye vifaa vingine

Kifaa hujua kuhusu kitovu kinapokutana na kikundi chako kwenye mtandao wa karibu, kwa hiyo fanya hivi ukiwa huko.

- **Kompyuta na vifaa vidogo:** Endesha `sudo cbb global on`, au `cbb global on` katika terminal ya msimamizi wa mfumo kwenye Windows. Katika programu ya Mac au programu ya trei, washa **Intaneti**.
- **Simu:** Fungua **CBB** na uwashe **Intaneti** (dunia) kutoka **Mwanzo**. Simu husawazisha kupitia intaneti wakati programu yake inaruhusiwa kuendeshwa: kwenye Android pia chinichini, kwenye simu nyingine programu ikiwa wazi.

## 4. Kikague

1. Endesha hii kwenye kila kompyuta. Inasema kama usawazishaji kupitia intaneti umewashwa, kifaa kinatumia kitovu kipi, na hitilafu yoyote iliyopo:

   ```sh
   cbb global
   ```

2. Zima Wi-Fi kwenye simu, ili itumie data ya simu, na unakili mstari wa maandishi.

   **Matokeo:** Maandishi yanafika kwenye vifaa vyako vingine.

Yasipofika, tazama [Utatuzi wa matatizo: kusawazisha kupitia intaneti](troubleshooting.md#sync-over-the-internet).

## Intaneti isipoweza kufikia mtandao wako

Watoa huduma wengi wa intaneti huweka nyumba kadhaa nyuma ya anwani moja ya umma (carrier-grade NAT). Hakuna uelekezaji wa milango unaosaidia hapo: muombe mtoa huduma anwani ya umma ya IPv4. Hadi wakati huo vifaa vyako husawazisha kwenye mtandao wa karibu pekee.

## Hakuna kompyuta ya kuwa kitovu

Kikundi cha simu pekee husawazisha kwenye mtandao mmoja wa karibu, programu zikiwa wazi. Ili kusawazisha kupitia intaneti, ongeza kompyuta, kipanga njia au bodi ndogo inayoweza kuwa kitovu.

## Kinachopitia kwenye kitovu

Nakala, ubandikaji wa mbali, vitendo vya haraka na faili hupitia kwenye kitovu kama zinavyofanya kwenye mtandao wa karibu. Kifaa kilicholala hupata nakala kinapoamka, maadamu nakala bado inaishi; faili zinahitaji vifaa vyote viwili vikiwa macho.

## Kompyuta isiyo kwenye mtandao wa karibu: mwaliko

Kifaa kipya hujiunga kwenye mtandao wa karibu wa kifaa kikuu au wa msimamizi. Bado hakiwezi kualikwa kutoka mtandao mwingine.

## Kuzima

- **Kompyuta iache kuwa kitovu:** Endesha `sudo cbb global hub off` juu yake, au `sudo cbb global hub off -on NAME` kwenye kompyuta yako nyingine. Katika programu, fungua ukurasa wake na uchague **Acha kuwa kitovu**. Vifaa vyako huenda kwenye kitovu kinachofuata. Wakati hakuna kingine, amri hukataa hadi uongeze `-yes`, kwa sababu usawazishaji kupitia intaneti huisha nayo.
- **Kuzima kwenye kifaa:** Endesha `sudo cbb global off`, au zima **Intaneti** katika programu yake. Kifaa husawazisha kwenye mtandao wa karibu pekee, na kitovu huacha kuwa kitovu.
