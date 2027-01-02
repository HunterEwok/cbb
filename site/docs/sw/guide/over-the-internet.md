<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 731429d70a22 -->
# Kupitia intaneti

Kwa yeyote anayetaka vifaa vyake viendelee kusawazisha nje ya mtandao wake wa karibu. Kwenye ukurasa huu, unawasha **Intaneti** kwenye vifaa vyako na unachagua seva ambako vinakutana.

> Kwa toleo la 0.6.3 kikundi hutumia intaneti kwa njia nyingine, na toleo hilo haliwezi kukutana na toleo lililo kwenye ukurasa huu. Hatua zake ziko katika [mwongozo wake wenyewe](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/README.md).

Kwenye mtandao wa karibu, vifaa vyako huunganishwa moja kwa moja. Kupitia intaneti, hukutana kwenye **seva**: hiyo hupitisha kile ambacho vifaa vyako hutumiana, na hukihifadhi hadi saa moja kwa kifaa kilicholala. Seva haiwezi kusoma chochote kati ya hivyo. Tazama [Jinsi inavyofanya kazi](how-it-works.md#over-the-internet-the-server) na [Faragha: nani anaona nini](privacy.md).

## 1. Kiwashe kwenye kila kifaa

Kila kifaa kina swichi yake mwenyewe, na mtumiaji wake mwenyewe pekee ndiye anayeiwasha. Kwenye kifaa kinachojiunga na kikundi chako tayari imewashwa; iwashe kwenye kifaa ulikoundia kikundi, na popote ulipoizima. Hakuna kingine kinachohitaji kuwekwa.

- **Simu:** Fungua **CBB** na uwashe **Intaneti** (dunia) kutoka **Mwanzo**. Simu husawazisha kupitia intaneti wakati programu yake inaruhusiwa kuendeshwa: kwenye Android pia chinichini, kwenye simu nyingine programu ikiwa wazi.
- **Programu ya Mac na programu ya trei:** Washa **Intaneti**.
- **Terminal:** Endesha `sudo cbb global on`. Kwenye Windows, endesha `cbb global on` katika terminal ya msimamizi wa mfumo. Kwenye kipanga njia cha OpenWrt tayari wewe ni `root`, kwa hiyo acha `sudo`.

Washa **Intaneti** wakati vifaa vyako viko pamoja kwenye mtandao wa karibu: huko huambiana mahali vinapofikika. Vifaa viwili ambavyo havijakutana huko tangu wakati huo hupatana kwa mojawapo ya njia hizi:

- **Kifaa kikuu huviambia.** Kila unapobadilisha kikundi huko, kwa mfano unapoongeza kifaa, vifaa vyote husikia mahali vilipo vile vinavyotumia intaneti kufikia wakati huo. Baada ya hapo, vifaa hivyo viwili havihitaji kifaa kikuu wala mtandao wa karibu.
- **Kimojawapo kiliwasha Intaneti baadaye.** Hupata kingine mara moja, ikiwa kikundi tayari kilijua mahali kilipo. Ikiwa vyote viwili viliiwasha baada ya badiliko la mwisho la kikundi, hupatana baada ya badiliko linalofuata.

Kifaa kilichokuwa kimezimwa au kimelala wakati kingine kilipojiunga husikia kuhusu kipya kutoka kwenye kifaa kikuu, kwa hiyo kifaa kikuu kinapaswa kuwashwa mara moja.

## 2. Kikague

1. Endesha hii kwenye kompyuta. Inasema kama usawazishaji kupitia intaneti umewashwa, kikundi chako kina seva ipi, kama kifaa hiki kimeunganishwa nayo, na hitilafu yoyote iliyopo:

   ```sh
   cbb global
   ```

2. Zima Wi-Fi kwenye simu, ili itumie data ya simu, na unakili mstari wa maandishi.

   **Matokeo:** Maandishi yanafika kwenye vifaa vyako vingine.

Yasipofika, tazama [Utatuzi wa matatizo: kusawazisha kupitia intaneti](troubleshooting.md#sync-over-the-internet).

## Seva ipi

Kikundi hutumia seva moja, na vifaa vyake vyote hutumia hiyohiyo. Kuna aina mbili, na zote mbili hufanya jambo lilelile:

| | `cbb.tools` | Seva yako mwenyewe |
|---|---|---|
| Nani anaiendesha | Mradi | Wewe |
| Kikundi chako kinayo | Tangu mwanzo | Mara tu unapokipa kikundi kiungo chake |
| Maandishi, kubandika kwa mbali na vitendo vya haraka | Ndiyo | Ndiyo |
| Picha na faili | Hapana | Ndiyo |
| Maandishi marefu zaidi yanayosubiri kifaa kilicholala | Takriban KB 64 | Takriban KB 128 |
| Inaweza kusoma nakala zako | Hapana | Hapana |

## Seva yako mwenyewe

Weka moja unapotaka kutuma picha na faili kupitia intaneti, au unapotaka kusiwe na seva ya mtu mwingine njiani. Inahitaji kompyuta, kipanga njia au mashine ya kukodi inayobaki imewashwa kila wakati, inayoendesha Linux, macOS, FreeBSD au OpenWrt, na inayoweza kufikiwa kutoka intaneti. Si lazima iwe kifaa cha kikundi chako.

1. Sakinisha seva na uchapishe kiungo chake: [Seva yako mwenyewe](../admin/server.md) ina hatua zake.
2. Kwenye kifaa kikuu cha kikundi chako, endesha amri hii, bandika kiungo, na uthibitishe:

   ```sh
   sudo cbb global server -
   ```

   **Matokeo:** Amri hujaribu seva kwanza. Kisha vifaa vyote vya kikundi huenda kwenye seva hiyo vyenyewe.

3. Ikiwa kompyuta ya Linux au Windows inasema mfumo wake hauiruhusu kufikia seva mpya, endesha `sudo cbb global allow` juu yake. Kwenye Windows, tumia terminal ya msimamizi wa mfumo, bila `sudo`.

Unachopaswa kujua kuhusu hilo:

- **Kiungo ni siri.** Yeyote aliye nacho anaweza kutumia nafasi ya seva yako, lakini hasomi chochote humo.
- **Seva yako ikiwa imezimwa,** vifaa vyako husawazisha kwenye mtandao wa karibu pekee, na kila kimoja husema kwamba seva haijibu. Haviendi kwenye `cbb.tools` vyenyewe.
- **Ndani ya nyumba yako,** anwani ya umma ya seva huenda isifanye kazi: baadhi ya vipanga njia havielekezi muunganisho kurudi ndani. Vifaa vilivyo kwenye mtandao uleule havihitaji seva.
- **Kifaa kikuu ambacho ni simu** bado hakiwezi kupokea kiungo hicho.
- **Kurudi kwenye `cbb.tools`:** Endesha `sudo cbb global server default` kwenye kifaa kikuu.

## Kinachopitia kwenye seva

Maandishi, kubandika kwa mbali na vitendo vya haraka hupitia kwenye seva kama vinavyofanya kwenye mtandao wa karibu. Kifaa kilicholala hupata nakala kinapoamka, maadamu nakala bado inaishi. Kitendo cha haraka au kubandika kwa mbali husubiri sekunde 10 pekee.

Picha na faili hupitia kwenye seva yako mwenyewe pekee, na tu wakati vifaa vyote viwili vimewashwa. Kwa `cbb.tools`, leta vifaa vyote viwili kwenye mtandao mmoja.

## Kompyuta isiyo kwenye mtandao wa karibu: mwaliko

Kifaa kipya kwa kawaida hujiunga kwenye mtandao wa karibu wa kifaa kikuu. Kinapokuwa mahali pengine, iwe simu au kompyuta, kifaa kikuu hukialika. **Intaneti** lazima iwe imewashwa hapo.

1. Kwenye kifaa kikuu, unda mwaliko:

   - **Simu:** gusa **+**, kisha **Tuma mwaliko**. Kwenye Aurora OS iko kwenye menyu ya kuvuta chini.
   - **Programu ya Mac na programu ya trei:** fungua **Ongeza kifaa**, kisha **Tuma mwaliko**.
   - **Terminal:** endesha `sudo cbb invite`. Huandika mwaliko kwenye faili `cbb.cbbinvite` na kusubiri; iache wazi.

2. Tuma msimbo wa QR, maandishi au faili kwa mtu aliye na kifaa kipya, kwa njia ambayo yeye pekee ndiye anayesoma.
3. Kwenye kifaa kipya, fungua mwaliko:

   - **Simu:** chagua **Jiunge kwa mwaliko**, kisha changanua msimbo wake wa QR au bandika maandishi yake. Kwenye iPhone na Android unaweza pia kufungua faili yake.
   - **Programu ya Mac na programu ya trei:** chagua **Jiunge kwa mwaliko** na ubandike maandishi yake. Programu ya Mac hufungua faili lake pia.
   - **Terminal:** endesha `sudo cbb pair -invite cbb.cbbinvite`.

   **Matokeo:** Kifaa kipya huonyesha alama ya ufunguo, makundi sita ya tarakimu tano.

4. Kifaa kikuu huuliza kuhusu kifaa kipya na huonyesha alama ya ufunguo pia. Linganisha zote mbili, kwa mfano kwa simu, na ukubali tu wakati tarakimu zote zinalingana.

   **Matokeo:** Kifaa kipya kiko kwenye kikundi na kinasawazisha kupitia intaneti.

Unachopaswa kujua kuhusu hilo:

- **Mwaliko ni siri,** halali kwa kifaa kimoja na saa moja. `cbb invite -for 24h` huunda mmoja wa siku moja. Ikiwa kikundi chako kina seva yake mwenyewe, mwaliko una njia yake ya siri ndani yake.
- **Ukikataa,** au kifaa kingine kilikuja na mwaliko huo kwanza, umeisha. Unda mpya.
- **Kifaa kikuu kinaweza kulala** katikati. Kifaa kipya hujaribu tena chenyewe, kwa nadra zaidi na zaidi, hadi tofauti ya saa moja. Acha skrini yake au amri yake wazi.
- **Kifaa kikuu kinapowashwa upya** au ukifunga mwaliko hapo, umeisha.

## Kuzima

Zima **Intaneti** katika programu, au endesha `sudo cbb global off`. Kisha kifaa husawazisha kwenye mtandao wa karibu pekee. Vifaa vyako vingine hubaki na swichi zake zenyewe.
