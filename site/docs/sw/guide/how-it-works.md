<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 7d42453c372b -->
# Jinsi inavyofanya kazi

Kwa yeyote anayetaka kuelewa kinachotokea kwa nakala zake na jinsi Connect Beyond Borders inavyounganisha vifaa vyake. Connect Beyond Borders hushiriki ubao mmoja wa kunakili kati ya vifaa vyako mwenyewe bila akaunti, huduma ya wingu, wala seva kuu.

Kile ambacho msimbo kwenye `main` bado hauwezi kufanya kiko katika [Kwenye basi](../bus.md#not-built).

Kwa hatua za usanidi, tazama [Kuanza haraka](quickstart.md). Kwa maelezo ya kihandisi na muundo wa data kwenye mtandao, tazama [Muundo](../design.md) na [Itifaki](../protocol.md).

## Kinachotokea unaponakili

Unaponakili maandishi, picha, au faili kwenye kifaa kimoja, Connect Beyond Borders husimba nakala hiyo kwa ajili ya vifaa vyako vingine na kuituma kupitia mtandao wa karibu—au kupitia handaki lililosimbwa la kikundi chako unapokuwa nje ya mtandao wa karibu.

Jinsi kila kifaa kinavyotuma na kupokea nakala inategemea kile mfumo wake wa uendeshaji unachoruhusu:

- **Kompyuta na vifaa vidogo**: Kunakili hutuma nakala kwenye kikundi chako kiotomatiki, na nakala zinazoingia huingia kwenye ubao wako wa kunakili kiotomatiki wakati **Sawazisha** imewashwa.
- **Simu za Android**: Programu hupokea nakala chinichini kiotomatiki. Ili kutuma nakala, unaweza kuwasha huduma yake ya ufikivu kwa utumaji wa kiotomatiki, au uguse kitufe cha kusawazisha cha programu.
- **iPhone, simu za Aurora OS, na HarmonyOS**: Mifumo ya uendeshaji ya simu huzuia ufikiaji wa ubao wa kunakili chinichini. Programu ikiwa wazi kwenye skrini, husikiliza kiotomatiki kama kompyuta. Unapotumia kitufe cha kusawazisha au ishara (kama kitufe cha Kitendo au kugusa mara mbili nyuma kwenye iPhone), simu hubadilisha ubao wake wa kunakili na nakala mpya zaidi ya kikundi. Ikiwa ubao wa kunakili wa simu yako hauna kitu, hupokea nakala ya kikundi bila kuifuta.

Connect Beyond Borders hulinda kila nakala kwa tabaka kadhaa:

- **Usimbaji wa mwisho hadi mwisho**: Kabla nakala haijaondoka kwenye kifaa ulichoinakilia, kifaa hicho huisimba (huifunga) kwa ajili ya vifaa vya kikundi chako vinavyosoma nakala pekee na huitia sahihi kwa ufunguo wake wenyewe. Nakala iliyofungwa husafiri ndani ya muunganisho uliosimbwa (TLS 1.3) ambapo vifaa vyote viwili huthibitisha funguo za kila kimoja. Seva iliyo njiani haiwezi kusoma, kubadilisha, wala kughushi nakala.
- **Maandishi, picha, na faili**: Maandishi unayonakili huenda kwenye kila kifaa cha kikundi chako ambacho kimewashwa. Picha na faili hubaki pale ulipozinakili hadi uzitume kwa kifaa kimoja, kwa mfano kwa `cbb send -on DEVICE FILE`. Tazama [Picha, faili na maandishi yenye muundo](images-and-files.md) na [Mipaka na muda](../reference/limits.md#copies).
- **Nywila na maandishi mengine yaliyofichwa**: Connect Beyond Borders huruka vipengee ambavyo kidhibiti nywila hukiwekea alama ya siri. Maandishi unayotuma kama yaliyofichwa hayaonyeshwi kwenye skrini yoyote, huisha muda wake baada ya muda mfupi (sekunde 60 kwa chaguo-msingi), na hufutwa kutoka kwenye mbao za kunakili muda wake unapokwisha. Kwenye simu, **Tuma kama siri** kwenye menyu ya **Shiriki**, au kwenye menyu inayotokea unapobonyeza na kushikilia aikoni ya programu, hutuma maandishi kama siri.
- **Hakuna historia ya ubao wa kunakili**: Connect Beyond Borders haihifadhi historia ya nakala zilizopita. Kila nakala ina muda wa maisha unaotumika kwenye kikundi kizima (dakika 5 kwa chaguo-msingi kwa nakala za kawaida, na sekunde 60 kwa maandishi yaliyofichwa). Muda huo ukipita, vifaa huacha kuandika nakala hiyo kwenye mbao za kunakili.
- **Kusitisha usawazishaji**: Kila kifaa kina swichi ya **Sawazisha**. Kuzima **Sawazisha** huweka ubao wako wa kunakili kuwa wa faragha kwenye kifaa hicho huku kifaa kikiendelea kuunganishwa na kikundi. Kifaa kingine kinaweza pia kunyamazisha kifaa ambacho ubao wake wa kunakili unafanya kazi vibaya.

## Kikundi

Vifaa vyako huunda **kikundi** kinachoshiriki ubao mmoja wa kunakili. Kila kifaa huhifadhi nakala ya rekodi za vifaa za kikundi zilizotiwa sahihi, zinazoorodhesha kila kifaa kwenye kikundi, jukumu lake, na vifaa vyovyote vilivyoondolewa. Kwa sababu kila kifaa huthibitisha rekodi hizi zilizotiwa sahihi chenyewe, kikundi chako hakihitaji seva kuu.

Kikundi ni cha mtu mmoja. Watu wawili wanaotaka mbao tofauti za kunakili huunda vikundi viwili.

Ni vifaa unavyoviruhusu kwa msimbo wa kuoanisha au msimbo wa QR pekee vinavyoweza kujiunga na kikundi chako. Ukipoteza kifaa, kiondoe kwenye kifaa kikuu, na kila kifaa kingine kitakikataa. Tazama [Kifaa kikipotea](lost-device.md).

Kila kifaa kina jukumu katika kikundi:

| Jukumu | Vifaa vipi | Kinafanya nini |
|---|---|---|
| **Kifaa kikuu** (kinaitwa *root* katika zana za mstari wa amri) | Simu inayounda kikundi, au kompyuta unapoendesha [bila programu](without-app.md) | Hushikilia ufunguo mkuu wa kikundi, huongeza na kuondoa vifaa, huchagua wasimamizi, na kuweka kanuni za kikundi |
| **Msimamizi** | Simu nyingine au kompyuta iliyochaguliwa na kifaa kikuu | Kompyuta huanza kuongeza kifaa kwa `cbb pair`: hupokea msimbo wa kifaa kipya, nawe [unakithibitisha kwenye kifaa kikuu](without-app.md#3-add-a-second-admin-and-keep-your-recovery-sheet-safe). Hutuma vitendo kama [kubandika kwa mbali](remote-paste.md). Haondoi, habadilishi jina wala haaliki yeyote |
| **Mwanachama** | Kila kompyuta, simu, na kifaa kidogo (kama kipanga njia au Raspberry Pi; tazama [vifaa vidogo](../../member/README.md)) | Husawazisha ubao wa kunakili |
| **Mwanachama bila root** | Kompyuta ya Linux iliyosakinishwa bila haki za msimamizi (`sudo`) | Husawazisha kama mwanachama yeyote, lakini haiwezi kuwa kifaa kikuu, msimamizi, wala kitovu ([wanachama bila root](#rootless-members)) |
| **Kitovu** | Kompyuta, kipanga njia, au bodi ndogo kwenye mtandao wa karibu | Huendesha seva ambayo vifaa vyako hukutana kupitia kwayo vikiwa nje ya mtandao wa karibu. Hupata nakala kama mwanachama yeyote |

Apple Watch, saa ya Wear OS, au saa ya HarmonyOS iliyooanishwa hufanya kazi kupitia simu yake kuonyesha vifaa vya kikundi na kuwasha au kuzima usawazishaji kupitia intaneti; tazama [Programu](apps.md).

Mahali kifaa kinapohifadhi funguo zake huamua kile mwizi anachoweza kuchukua kifaa kikiibiwa:

- **Simu** huunda funguo zake ndani ya maunzi ya usalama—Secure Enclave kwenye iPhone, Android Keystore (StrongBox au TEE), kipengele salama kwenye Aurora OS, au HUKS kwenye HarmonyOS—ambapo funguo hizo hubaki. Kutia sahihi mabadiliko ya kikundi kwenye kifaa kikuu huomba uso wako, alama ya kidole, nambari ya siri, au (kwenye Aurora OS) PIN ya programu yenyewe; usawazishaji wa kila siku hufanya kazi bila kuuliza.
- **Kompyuta** huhifadhi ufunguo wake wa mwanachama kwenye maunzi yanapopatikana: Secure Enclave kwenye Mac zenye chipu ya Apple au chipu ya T2, na chipu ya usalama ya maunzi (TPM) kwenye kompyuta za Linux na Windows; kompyuta ambayo ni kifaa kikuu huhifadhi ufunguo wake mkuu humo pia. Kompyuta zisizo na maunzi hayo na vifaa vidogo huhifadhi funguo kwenye faili ambazo Connect Beyond Borders pekee ndiyo inaweza kusoma.

Kwa maelezo kamili kuhusu uhifadhi na uthibitishaji wa funguo, tazama [Funguo na uthibitisho](keys.md).

### Wanachama bila root

Usakinishaji wa kawaida wa Linux huomba haki za msimamizi (`sudo`) mara moja ili Connect Beyond Borders iweze kufanya kazi chini ya akaunti yake ya mfumo ndani ya mazingira finyu yaliyotengwa. Utengaji huo huzuia kivinjari chako, michezo, na programu nyingine kusoma funguo za kifaa chako.

Kwenye kompyuta ya Linux ambapo huna `sudo` (kama kompyuta ya kazini), usakinishaji bila root hufanya kazi chini ya akaunti yako mwenyewe ya mtumiaji. Husawazisha kama mwanachama yeyote, lakini programu yoyote unayoiendesha inaweza kunakili faili zake za funguo na kujifanya kifaa hicho. Kwa sababu hiyo, mwanachama bila root hawezi kamwe kuwa kifaa kikuu, msimamizi, wala kitovu. Orodha ya vifaa humwekea lebo **Mwanachama, bila root**.

Steam Deck inasaidia usakinishaji wa kawaida kwa sababu mtumiaji wake ana `sudo`; tazama [Kusakinisha kwenye SteamOS](install.md#steamos-steam-deck).

## Aina mbili za kikundi

Kikundi kinaweza kujumuisha angalau kompyuta moja au kifaa kidogo, au kinaweza kuwa na simu pekee. Mipangilio yote miwili hufanya kazi, na unaweza kuongeza kompyuta kwenye kikundi cha simu pekee wakati wowote.

| | Na kompyuta au kifaa kidogo | Simu pekee |
|---|---|---|
| Kifaa kikuu | Simu (ndani ya maunzi yake ya usalama), au kompyuta [bila programu](without-app.md) | Simu (ndani ya maunzi yake ya usalama) |
| Usawazishaji kwenye mtandao wa karibu | Miunganisho ya moja kwa moja iliyosimbwa | Miunganisho ya moja kwa moja iliyosimbwa wakati programu ziko wazi |
| Usawazishaji kupitia intaneti | Kupitia kompyuta au kifaa kidogo kinachofanya kazi kama kitovu | Hapana |
| Kifaa cha ziada kinachohitajika | Kompyuta, kipanga njia, au bodi ndogo | Hakuna |

Simu hupokea miunganisho wakati programu yake iko kwenye skrini pekee, kwa sababu mifumo ya uendeshaji ya simu hairuhusu programu kuisubiri chinichini. Kompyuta na vifaa vidogo hupokea miunganisho kila wakati.

Kuongeza kompyuta inayobaki imewashwa—kama kompyuta ya mezani, seva ya nyumbani, kipanga njia, au Raspberry Pi—hukupa kifaa ambacho kipo kila wakati kusawazisha nacho. Unaweza pia kuifanya kompyuta hiyo kuwa kitovu, ili usawazishaji ufanye kazi kupitia intaneti.

## Kwenye mtandao wa karibu

Kwenye mtandao wa karibu, vifaa vyako hupatana kiotomatiki kupitia ugunduzi wa mtandao wa karibu (mDNS) na kuunganishwa moja kwa moja kupitia miunganisho iliyosimbwa ya TLS 1.3. Hakuna kinachotoka nje ya mtandao wako, na hakuna seva katikati ya vifaa vyako. Unaweza kuzima kifaa chochote huku vifaa vilivyobaki vikiendelea kusawazisha.

![Kwenye mtandao wa karibu, simu, kompyuta mpakato, kompyuta ya mezani, na Raspberry Pi huunganishwa moja kwa moja kati yao kwa miunganisho iliyosimbwa inayopatikana kwa mDNS, bila seva kati yao](../images/at-home.svg)

**Mitandao ya karibu inayojulikana**: Kompyuta hukumbuka mitandao ya karibu ambako hukutana na kikundi chako (ikiwa imetambuliwa na mtandao na kipanga njia chake). Kwenye mtandao usiojulikana, kama Wi-Fi ya mkahawa au hoteli, kompyuta hubaki kimya: haijitangazi wala haipokei miunganisho inayoingia, lakini hupata kifaa chako kilicho kwenye mtandao huo na kuunganisha nacho, kama simu yenye programu iliyofunguliwa.

**Mitandao tofauti kwenye mtandao wa karibu**: Ugunduzi wa mtandao wa karibu (mDNS) hauvuki vipanga njia kati ya mitandao tofauti ya karibu, kama mtandao maalum wa vifaa mahiri. Unaweza kuunganisha mitandao miwili ya karibu kwa njia tatu:

- Endesha Connect Beyond Borders kwenye kipanga njia kilichounganishwa na mitandao yote miwili.
- Ipe kompyuta au kifaa kidogo anwani ya kompyuta iliyo kwenye mtandao mwingine ([vifaa vidogo](../../member/README.md#install)).
- Unganisha mitandao yote miwili kupitia kitovu ([kupitia intaneti](#over-the-internet-the-hub)).

## Kupitia intaneti: kitovu

Kompyuta mpakato au simu inapoondoka kwenye mtandao wako wa karibu, haiwezi kupata vifaa vyako vingine kupitia ugunduzi wa ndani. Ili kuendelea kusawazisha, mojawapo ya kompyuta, vipanga njia, au bodi zako ndogo hufanya kazi kama **kitovu**. Huendesha seva ndogo yenye **sanduku la barua** kwa kila kifaa cha kikundi chako.

![Kupitia intaneti, kompyuta mpakato na simu huunganishwa na kitovu kwenye mtandao wa karibu kupitia TLS 1.3, ambacho husawazisha na kompyuta ya mezani na Raspberry Pi kwenye mtandao wa karibu](../images/hub.svg)

1. Kifaa ambacho hakiko kwenye mtandao wa karibu huweka muunganisho mmoja wa HTTPS kwenda kwenye kitovu.
2. Kile ambacho kifaa kingine hukitumia huingia kwenye sanduku lake la barua, kikiwa kimefungwa kwa ajili ya kifaa hiki kimoja tu. Kifaa kikiwa kimeunganishwa, hukipata mara moja.
3. Kifaa kinapolala, nakala hubaki kwenye sanduku la barua hadi kifaa kiamke au muda wa nakala uishe, dakika 5 isipokuwa uubadilishe. Kitendo cha haraka au kubandika kwa mbali husubiri sekunde 10.

- **Seva haiwezi kusoma chochote.** Ni programu yake yenyewe kwenye kitovu, yenye mtumiaji wake mwenyewe na bila funguo za kikundi. Kitovu chenyewe ni kifaa chako na hupata nakala zako kama kifaa kingine chochote.
- **Kufikia kitovu.** Kitovu kinahitaji anwani yake yenyewe ya umma ya IPv4, au kipanga njia kinachoelekeza mlango mmoja wa TCP (8765 kwa chaguo-msingi) kwake.
- **Kitovu kikiwa kimezimwa,** vifaa vilivyo kwenye mtandao wa karibu huendelea kusawazisha moja kwa moja bila hicho.
- **Vitovu kadhaa.** Kitovu kisipojibu kwa dakika moja, kifaa huenda kwenye kitovu kinachofuata kinachokijua.
- **Simu pekee** hazina kitovu: simu hulala, hubadilisha mitandao, na haziwezi kupokea miunganisho chinichini. Husawazisha kwenye mtandao mmoja wa karibu programu zake zikiwa wazi.

Kwa hatua za usanidi, tazama [Kupitia intaneti](over-the-internet.md).

## Seva ya kitovu inaweza kuona nini

| | |
|---|---|
| Nakala zako, faili na amri | Hapana |
| Ni kifaa kipi kilituma kitu | Hapana |
| Majina ya vifaa, kikundi kina vifaa vingapi kwa jina | Hapana |
| Anwani ya mtandao ya kila kifaa, na wakati kimeunganishwa | Ndiyo |
| Wakati kitu kinapofika kwa kifaa, na takriban ni kiasi gani | Ndiyo |

Connect Beyond Borders haitumii akaunti, hifadhi ya wingu, wala telemetria. Usawazishaji kupitia intaneti ukiwa umezimwa, huduma kwenye kompyuta huwasiliana kwenye mtandao wa karibu pekee. Usawazishaji kupitia intaneti ukiwa umewashwa, huduma huwasiliana na mtandao wako wa karibu na vitovu vya kikundi chako pekee. Programu hutekeleza mpaka huu kwenye kila mfumo, na Linux na Windows pia huutekeleza kwa kanuni za mtandao za mfumo.

Programu ya simu ikiwa imefungwa na arifa zikiwa zimewashwa, vifaa vyako vinaweza kuiamsha simu kwa arifa iliyofungwa inayotumwa kupitia `cbb.tools` na huduma ya arifa ya simu. Ni simu yako pekee inayoweza kufungua arifa hiyo; hakuna huduma yoyote ya arifa kati ya hizo mbili inayoweza kusoma nakala zako.

Kwa orodha kamili ya kile pande nyingine (kama mtandao wako wa Wi-Fi, ukaguzi wa masasisho, na maduka ya programu) zinaweza kuona, soma [Faragha: nani anaona nini](privacy.md). Kwa maelezo kamili ya kiufundi, tazama [Muundo](../design.md) na [Itifaki](../protocol.md).
