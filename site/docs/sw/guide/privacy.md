<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 9af026f22474 -->
# Faragha: nani anaona nini

Kwa yeyote anayetaka kujua data gani inaondoka kwenye vifaa vyake, kile ambacho kila seva na jukwaa vinaweza kuona, na jinsi ya kupunguza au kuzima kila ufichuzi.

Connect Beyond Borders inafanya kazi bila akaunti wala taarifa zozote binafsi, na kila kitu ambacho vifaa vyako vinatumiana kimesimbwa kutoka mwanzo hadi mwisho. Hakuna hifadhi ya ubao wa kunakili ya wingu wala telemetria ya uchanganuzi. Vifaa vyako vinapounganishwa kupitia intaneti kwa kutumia seva zetu, seva hizo huona tu anwani yako ya IP, nyakati na ukubwa wa trafiki yako, na majina ya nasibu ya masanduku ya barua. Ukiwasha arifa, huduma yetu ya push hupata pia tokeni ya push ya simu yako; ukitutumia ripoti za kuanguka, kila moja ina toleo la programu, muundo wa kifaa na kumbukumbu isiyo na utambulisho. Jedwali lililo hapa chini linaorodhesha kila hali.

## Nini hutokea kwa nakala zako

Kila nakala husimbwa mwisho hadi mwisho kabla haijaondoka kwenye kifaa ulipoinakili, kwa ajili ya kila kifaa kingine cha kikundi chako kivyake. Ciphered Private Bus hufanya hivyo kwa funguo za leo na zile sugu kwa kompyuta za kwantamu, na huthibitishia kila kifaa ni kifaa kipi kilituma nakala hiyo. Kwenye mtandao wa karibu husafiri pia ndani ya muunganisho wa **TLS 1.3**.

Hakuna seva, mtandao, mtoa huduma wa intaneti, wala kifaa cha katikati kisicho na ufunguo wa kusoma kinachoweza kusoma, kubadilisha, au kughushi nakala. Kifaa kilichoondolewa hakipokei nakala za baadaye. Kifaa kilichojiunga, au kilichowashwa, baada ya wewe kunakili kitu hakipati nakala hiyo.

## Seva iliyo katikati inaona nini

Vifaa vyako hutumiana nakala moja kwa moja. Pale ambapo hilo haliwezekani, hupitia [seva](over-the-internet.md) ya kikundi chako: `cbb.tools`, au yako mwenyewe. Hupitisha pakiti zilizofungwa, au huzihifadhi kwa kifaa kilicholala hadi muda wa nakala uishe. Huona:

- **Anwani** ya kila kifaa kinachounganishwa, na wakati kimeunganishwa.
- **Idadi ya pakiti** ambazo sanduku la barua hupokea, lini, na zinaweza kukaa humo kwa muda gani. Pakiti zote zina ukubwa mmoja, na idadi inakadiriwa kwenda juu hadi 1, 2, 4 na kuendelea hadi 64, kwa hiyo neno fupi na nywila huonekana sawa.
- **Masanduku yapi ya barua ni ya pamoja.** Inaweza kujua hilo kutokana na anwani na nyakati.

Haiambiwi ni kifaa kipi kilituma kitu, wala kama ni maandishi, maandishi yaliyofichwa, faili au amri, na haioni kamwe chochote cha maudhui. Kutokana na muda na kiasi inaweza kukisia: mfululizo mrefu wa pakiti huonekana kama faili.

Seva haihifadhi kumbukumbu ya hayo yote, na `cbb.tools` huendesha programu ileile kama seva yako mwenyewe.

## Vighairi vya kuchagua mwenyewe

Baadhi ya vipengele vinahusisha njia zilizo nje ya muhuri wa mwisho hadi mwisho wa Connect Beyond Borders. Kila kimoja kinahitaji chaguo lako wazi:

- **Rimoti ya televisheni ya Roku (`cbb remote add -roku -consent`):** Itifaki ya Udhibiti wa Nje ya Roku hutumia HTTP isiyosimbwa kwenye mtandao wa karibu. Usitume nywila kwa Roku ([Kibodi na televisheni](keyboards-and-tvs.md#a-computer-as-the-tvs-remote)).
- **Saa zilizooanishwa (Apple Watch, Wear OS, saa ya HarmonyOS):** Saa huwasiliana na simu iliyooanishwa nayo kupitia njia iliyosimbwa ya mfumo wa uendeshaji kati ya simu na saa (WatchConnectivity, Wearable Data Layer, au Wear Engine) na huonyesha hali ya vifaa, matukio, na swichi badala ya maudhui ya ubao wako wa kunakili. Apple Watch ni kifaa cha kikundi chako: programu yake ikiwa wazi hupokea nakala za kikundi zikiwa zimesimbwa mwanzo hadi mwisho, lakini haizionyeshi wala haizihifadhi kwenye diski yake. iPhone yake isipofikika, huunganishwa yenyewe na seva ya kikundi chako.
- **Kibodi za Bluetooth na USB:** Maandishi yanayoandikwa kupitia simu, kompyuta ya Linux, au kibodi ya Arduino Nano ESP32 husafiri kupitia Bluetooth au USB moja kwa moja kwenda kifaa lengwa kilichooanishwa.

## Kila mtu aliye nje ya kikundi chako

Kusawazisha kupitia intaneti kukiwa kumezimwa, huduma ya chinichini huwasiliana kwenye mtandao wa karibu pekee. Kusawazisha kupitia intaneti kukiwa kumewashwa, huduma huwasiliana tu na mtandao wako wa karibu na seva ya kikundi chako (inavyosimamiwa katika msimbo kwenye kila mfumo wa uendeshaji na kwa kanuni za ngome/sandbox za mfumo kwenye Linux na Windows).

Jedwali hapa chini linaorodhesha kila upande nje ya kikundi chako unaoweza kuona trafiki au metadata yoyote:

| Upande | Wanachoweza kuona | Jinsi ya kuepuka au kupunguza |
|---|---|---|
| **Vifaa vingine kwenye mtandao wa karibu** | Matangazo ya mDNS yanayoonyesha kuwa vifaa vinaendesha Connect Beyond Borders, na mlango wao, chini ya jina la nasibu linalobadilika kila vinapoanza; anwani zipi za IP za ndani zinaunganisha na kiasi gani cha data kinapita. Kamwe si majina ya vifaa wala maudhui ya ubao wa kunakili | Kompyuta hujitangaza kwenye mitandao inayoaminika pekee; kwenye Wi-Fi isiyojulikana huuliza tu kama vifaa vyako viko karibu |
| **Mitandao mingine** (mkahawa, hoteli, mwendeshaji wa simu, ISP) | Muunganisho uliosimbwa wa HTTPS (TLS 1.3) kwenda kwenye seva ya kikundi chako: anwani na mlango wake, nyakati na kiasi cha trafiki. Unaweza kutofautishwa na ule wa kivinjari ([Mitandao inayozuia miunganisho](blocked-networks.md)) | Endesha VPN ya mfumo kwenye kifaa chako ili kuficha vituo na nyakati |
| **Huduma ya arifa za kusukuma ya mradi** (`cbb.tools`) | Tokeni ya arifa ya simu (kwenye HarmonyOS pia lugha yake), anwani ya IP ya kifaa kinachoiamsha, wakati, na kama simu inaonyesha arifa. Ombi halina chochote cha nakala zako wala halitaji kikundi chako au kifaa chochote, na huduma haiweki orodha ya simu | Imezimwa hadi uwashe **Arifa za push** (iPhone) au **Niarifu programu ikiwa imefungwa** (Android, HarmonyOS) katika **Mipangilio** ya simu |
| **Majukwaa ya arifa za simu** (Apple APNs, Google FCM, Huawei Push Kit, au msambazaji wako wa UnifiedPush kama ntfy) | Kwamba arifa ya kusukuma ilitumwa kwa Connect Beyond Borders kwenye simu yako, na lini. Haina chochote cha nakala zako wala kikundi chako | Imezimwa hadi uwashe **Arifa za push** (iPhone) au **Niarifu programu ikiwa imefungwa** (Android, HarmonyOS) katika **Mipangilio** ya simu; au tumia toleo la Android la F-Droid pamoja na seva yako ya UnifiedPush badala ya Google FCM |
| **Seva za masasisho** (GitHub Releases, `raw.githubusercontent.com`, `dl.cbb.tools`, na `cbb.tools/openwrt` kwa chanzo cha OpenWrt) | Anwani yako ya IP na kwamba ulikagua au ulipakua toleo la Connect Beyond Borders; hakuna chochote kuhusu kikundi chako au nakala zako. Programu ya F-Droid husoma ufunguo wa umma wa huduma ya arifa kutoka `dl.cbb.tools`, mara moja kwa siku kwa wingi, wakati **Niarifu programu ikiwa imefungwa** imewashwa | Zima masasisho ya kiotomatiki (`sudo cbb update -auto off`, au kwenye Android **Mipangilio > Kuhusu**), au elekeza masasisho kwenye kioo chako cha HTTPS (`sudo cbb update -mirror https://...`) |
| **Kioo cha uthibitisho cha mradi** (`cbb.tools`) | Anwani yako ya IP kifaa kikuu kinapopata nakala ya kila siku iliyotiwa sahihi ya orodha ya Google ya ubatilishaji wa uthibitisho wa Android (`https://cbb.tools/attest/`) | Faili zilezile za umma hutolewa kwa kila mtu; kutumia kioo huepuka kuwasiliana na Google moja kwa moja |
| **Mpokeaji wa ripoti za hitilafu wa mradi** (`https://bug.cbb.tools/`) | Ripoti hutumwa tu baada ya programu kuanguka **na** ukigusa **Ruhusu** (au **Ruhusu kila mara**): anwani yako ya IP, toleo la programu, alama ya kuanguka, na ripoti iliyofungwa kwa roboti ya mtunzaji. Ripoti ina aina ya hitilafu, msimbo wake na mahali ilipo kwenye msimbo, toleo na muundo wa programu, mfumo na toleo lake, muundo wa kifaa na aina ya kichakataji, siku, na kumbukumbu ya hivi karibuni ya programu, isiyo na utambulisho. Kamwe haina maandishi ya ubao wa kunakili, faili, funguo, misimbo ya kuoanisha, majina ya vifaa, wala anwani za IP, na unaweza kuisoma katika **Maelezo ya kiufundi** kabla ya kuiruhusu. Mtunzaji anaweza kutuma ripoti zilizofunguliwa kwa huduma ya AI ili kuzifupisha, na kwa huduma isiyojifunza kutoka kwazo pekee | Gusa **Ghairi** kwenye ombi baada ya kuanguka; hakuna kinachotumwa bila idhini yako |
| **Maduka ya programu na wasimamizi wa vifurushi** (Apple App Store / TestFlight, Google Play, F-Droid, Homebrew, winget) | Kwamba ulisakinisha au ulisasisha Connect Beyond Borders, kama ilivyo kwa programu yoyote kutoka duka hilo | Sakinisha kumbukumbu za matoleo zilizotiwa sahihi au APK moja kwa moja kutoka GitHub Releases |
| **Takwimu za tovuti** (`cbb.tools`) | Mionekano ya kurasa unapovinjari `cbb.tools` kwenye kivinjari cha wavuti, ikihesabiwa na GoatCounter inayoendeshwa kwenye seva yetu wenyewe bila vidakuzi na bila kushiriki na wahusika wengine | Programu na huduma ya chinichini kamwe hazipakii kurasa za tovuti wala takwimu |

Kumbukumbu hubaki ndani ya kila kifaa. Kuwasha maelezo ya hitilafu (`CBB_DEBUG=1` au **Onyesha maelezo ya hitilafu** katika mipangilio ya programu) huongeza maelezo ya msingi ya hitilafu ndani ya kifaa pekee na kamwe hakuyatumi popote kiotomatiki.

## Maelezo zaidi

- Kile ambacho seva huhifadhi: [Seva yenye masanduku ya barua](../mailbox.md).
- Kile ambacho kisambazaji na relei pofu ya toleo la 0.6.3 huona: [ukurasa wake wenyewe](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/privacy.md).
- Vitisho vinavyozuiliwa na hatari zilizobaki: [Mfano wa vitisho](../threat-model.md).
