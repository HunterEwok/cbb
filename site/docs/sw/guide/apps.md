<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: a3e5a4cb9205 -->
# Programu

Kwa yeyote anayetumia programu za Connect Beyond Borders kwenye simu, kompyuta kibao, saa, TV, au kompyuta. Kwa kusakinisha huduma ya chinichini kwenye kompyuta, vipanga njia, na seva, tazama [Kusakinisha](install.md). Kwa maelezo ya kihandisi, tazama [Vipimo vya programu](../apps.md).

Connect Beyond Borders hutoa programu asilia kwa simu, kompyuta kibao, saa, Android TV, na kompyuta za mezani. Programu za simu zinaweza kushikilia ufunguo mkuu wa kikundi na kusimamia vifaa; programu za kompyuta hutoa dirisha na ikoni ya menyu juu ya huduma ya chinichini inayoendeshwa kwenye kompyuta hiyo.

## Programu zinazopatikana

| Programu | Mahali pa kuipata | Maelezo |
|---|---|---|
| **Android** (Android 10 au mpya zaidi) | `cbb-X.Y.Z.apk` katika kila [toleo la GitHub](https://github.com/HunterEwok/cbb/releases) | Inajumuisha msaada wa saa ya Wear OS, kujisasisha yenyewe, na arifa za kusukuma |
| **Android bila Google** (toleo la F-Droid) | `cbb-fdroid-X.Y.Z.apk` katika kila [toleo la GitHub](https://github.com/HunterEwok/cbb/releases) | Ujenzi unaoweza kuzalishwa upya bila huduma za Google Play; hutumia UnifiedPush kwa arifa programu ikiwa imefungwa na huacha Wear OS |
| **Android TV, Google TV, na Fire OS** | APK ileile ya Android (`cbb-X.Y.Z.apk` au `cbb-fdroid-X.Y.Z.apk`) | Kiolesura cha D-pad; hujiunga kama mwanachama wa kupokea tu |
| **iPhone na iPad** (iOS 17 au mpya zaidi) | Inakuja katika toleo 0.7; hadi wakati huo, imejengwa kutoka `apps/ios` kwa Xcode | Swichi ya Control Center inahitaji iOS 18 au mpya zaidi |
| **Apple Watch** (watchOS 10 au mpya zaidi) | Imejumuishwa na programu ya iPhone | Hufanya kazi kupitia iPhone iliyooanishwa |
| **Wear OS** (Wear OS 3 au mpya zaidi) | `cbb-wear-X.Y.Z.apk` katika kila [toleo la GitHub](https://github.com/HunterEwok/cbb/releases) (sakinisha kwa `adb install`) | Hufanya kazi kupitia simu ya Android iliyooanishwa (toleo kamili) |
| **Aurora OS na Sailfish OS** | Imejengwa kutoka `apps/silica` (RPM zilizotiwa sahihi kwa Aurora OS 5.1.5) | Huhifadhi funguo za msimamizi katika OP-TEE nyuma ya PIN ya programu kwenye Aurora 5; funguo za faili kwenye Aurora 4 na Sailfish OS |
| **HarmonyOS** (HarmonyOS 5 au mpya zaidi, simu, kompyuta kibao, na saa) | Inasubiri AppGallery; hadi wakati huo, imejengwa kutoka `apps/harmony` | Huhifadhi funguo katika HUKS; programu ya saa hufanya kazi kupitia simu ya HarmonyOS iliyooanishwa |
| **Programu ya Mac** (macOS 14 au mpya zaidi) | `cbb-X.Y.Z.pkg` katika kila [toleo la GitHub](https://github.com/HunterEwok/cbb/releases) | Programu ya upau wa menyu inayosakinishwa pamoja na huduma ya chinichini |
| **Programu ya trei ya Linux na Windows** | Imejumuishwa katika kumbukumbu za matoleo ya Windows na Linux (x86-64, ARM64) | Husakinishwa kiotomatiki pamoja na huduma (inahitaji GTK 4 na WebKitGTK 6.0 kwenye Linux) |

Ili kuona ni programu zipi zimejaribiwa kwenye maunzi halisi dhidi ya viigaji na CI, tazama [Usawa wa majukwaa](../parity.md#on-real-devices).

## Simu

### Anzisha au jiunge na kikundi

Unapofungua programu bila kikundi kilichosanidiwa, una chaguo tatu:

- **Unda kikundi:** Programu inaunda ufunguo mkuu wa kikundi ndani ya maunzi ya usalama ya simu yako (Secure Enclave kwenye iPhone, Keystore kwenye Android, OP-TEE kwenye Aurora OS 5, au HUKS kwenye HarmonyOS) na kukuomba uthibitishe kwa uso wako, alama ya kidole, nambari ya siri, au (kwenye Aurora OS) PIN ya programu yenyewe. Kisha inaonyesha **ufunguo wa urejeshaji** wa kikundi mara moja na kutoa chaguo la **Andika kwenye karatasi**, **Andika kwenye YubiKey** (kupitia NFC au USB-C inapoungwa mkono), au vyote viwili. Baada ya kuuhifadhi, programu inafungua dirisha la kuoanisha la **Ongeza kifaa**; iPhone hufungua **Mwanzo**, ambapo **+** hufungua kamera.
- **Jiunge na kikundi:** Kwenye iPhone, huonyesha msimbo wa simu hii ili simu ya kikundi iuchanganue kwa **Ongeza kifaa**; **Changanua msimbo wa QR** huchanganua msimbo wa QR unaoonyeshwa na kompyuta ya msimamizi, na unaweza kuandika tarakimu zake sita. Kwenye Android, HarmonyOS na Aurora OS, huchanganua msimbo wa QR unaoonyeshwa na **Ongeza kifaa** kwenye simu iliyopo au kompyuta ya msimamizi kwenye mtandao wa karibu, au hukuruhusu kuandika tarakimu zake sita. Simu hujiunga kama mwanachama kila mara; kifaa kikuu kinaweza kuipandisha cheo kuwa msimamizi baadaye.
- **Jiunge kwa mwaliko:** Huchanganua msimbo wa QR wa mwaliko, hubandika maandishi yake, au hufungua faili ya mwaliko ili kujiunga na kikundi kupitia intaneti kwa kutumia kitovu cha kikundi.

Ili kuongeza kifaa kutoka **Mwanzo** kwenye kifaa kikuu au simu ya msimamizi, gusa **+** na uchague **Ongeza kifaa** (kwenye iPhone hufungua kamera ili kuchanganua msimbo wa kifaa kipya, na **Onyesha msimbo wa QR** huonyesha badala yake msimbo wa QR na tarakimu sita; kwenye simu nyingine huvionyesha kwa dakika tano) au **Tuma mwaliko** (kwa kifaa kupitia intaneti).

### Usawazishaji wa kila siku

Skrini ya **Mwanzo** huonyesha vifaa vingapi viko mtandaoni pamoja na swichi mbili:

- **Sawazisha** (ikoni ya nyumba): Gusa ili kuzima au kuwasha usawazishaji kwa simu hii. Gusa na ushikilie ili kusitisha usawazishaji kwa dakika 15, saa 1, saa 8, au hadi ukiwashe tena. Wakati usawazishaji umezimwa, ubao wako wa kunakili unabaki wa faragha kwenye simu hii.
- **Intaneti** (ikoni ya dunia): Huwasha au kuzima usawazishaji kupitia intaneti. Wakati **Sawazisha** imezimwa, **Intaneti** husubiri hadi uwashe **Sawazisha** tena.

Kwenye iPhone na iPad hivi ni vitufe viwili vya mviringo kando ya idadi: dunia ya **Intaneti** na alama ya kuwasha inayozima au kuwasha CBB kwenye simu hii. Kitufe kilichozimwa huonyeshwa kimekatwa kwa mstari. Wakati CBB imezimwa, **Intaneti** hubaki katika hali yake na haiwezi kubonyezwa. Alama iliyo chini ya **Mwanzo** huonyesha hali ya usawazishaji:

- **Pau za mawimbi za kijani:** Kila kitu kiko sawa.
- **Nyumba ya njano:** Mtandao wa karibu pekee ndio umewashwa.
- **Wi-Fi ndani ya alama ya katazo:** CBB imezimwa kwenye simu hii.
- **Wi-Fi yenye alama ya mshangao:** Kuna hitilafu. Iguse uone sababu na la kufanya.

Arifa za kikundi huonyeshwa moja baada ya nyingine; uliyoifunga haionekani tena.

Chini ya kichwa, **Mwanzo** huonyesha taarifa zozote za kikundi, nakala ya karibuni iliyopokelewa (ikiwa na kitufe cha **Nakili** ili kuiweka tena kwenye ubao wako wa kunakili), na vifaa vya kikundi chako kama vigae au orodha. Kila kigae cha kifaa huonyesha hali yake ya mtandaoni kama kitone, na kwenye iPhone, iPad na Mac kama ikoni angavu au iliyofifia; ukurasa wa maelezo huionyesha kama maandishi.

Jinsi kunakili na kubandika vinavyofanya kazi inategemea mfumo wa uendeshaji wa simu yako:

- **Kufungua programu (simu zote):** Unapofungua **CBB** au kurudi kwake kutoka chinichini, hutuma ubao wako wa kunakili ikiwa ulinakili kitu kipya; vinginevyo huleta nakala ya karibuni zaidi ya kikundi. Programu ikibaki wazi kwenye skrini, nakala zinazoingia huingia kwenye ubao wako wa kunakili kiotomatiki.
- **iPhone:** iOS huruhusu programu kusoma ubao wa kunakili zikiwa mbele pekee. Wakati wa usanidi wa kwanza, ruhusu **Bandika kutoka Programu Nyingine** katika Mipangilio ya iOS ili iOS isiulize kila mara (ukikataa, kitufe cha kubandika cha mfumo huonekana kwenye **Mwanzo**). Nje ya programu, badilishana ubao wako wa kunakili na kikundi kwa ishara moja ukitumia njia ya mkato ya **CBB** ya programu au wijeti ya skrini ya mwanzo ya **Sawazisha ubao wa kunakili**. Ili kuendesha njia ya mkato kwa kugusa mara mbili nyuma ya simu:
  1. Katika **CBB**, fungua **Mipangilio** na uguse **Ongeza njia ya mkato ya Back Tap**.
  2. Chagua **Shortcuts**, kisha **Add Shortcut**.
  3. Katika **Mipangilio** ya iOS, fungua **Accessibility** → **Touch** → **Back Tap** → **Double Tap** na uchague **CBB**.

  Baada ya hapo, kugusa nyuma ya simu mara mbili hutuma ulichonakili, au huleta kile kompyuta ilichonakili, bila kufungua programu. Unaweza pia kuweka njia ya mkato ya **CBB** kwenye kitufe cha Kitendo, au kuiendesha kwa kutaja jina lake kwa Siri. Tumia kidhibiti cha **Sawazisha** katika Control Center (iOS 18 au mpya zaidi) kuwasha au kuzima usawazishaji. **Shiriki → Connect Beyond Borders** huweka kwenye foleni maandishi, viungo, picha, au faili (hadi MB 50 kwa pamoja) na kuzituma utakapofungua **CBB** tena. Kwenye iOS 17 au mpya zaidi, Dynamic Island na Skrini ya Kufunga huonyesha kuoanisha kunakoendelea, muda wa muunganisho wa handaki, na uthibitisho wa usawazishaji (kamwe si maandishi ya ubao wa kunakili).
- **Android:** Nakala kutoka kwenye kompyuta zako hufika kwenye ubao wa kunakili wa simu yako kiotomatiki chinichini. Ili kutuma nakala kutoka simu yako kiotomatiki pia, washa **Usawazishaji wa ubao wa kunakili** katika **Mipangilio** (huduma ya ufikivu; kwenye Android 13 au mpya zaidi, usakinishaji wa APK unahitaji **Ruhusu mipangilio iliyozuiliwa** katika Maelezo ya programu kwanza). Bila **Usawazishaji wa ubao wa kunakili**, tuma kwa mguso mmoja ukitumia:
  - **Tuma** kwenye arifa inayoendelea ya CBB
  - Wijeti ya skrini ya mwanzo ya **Tuma ubao wa kunakili**
  - **Shiriki → Connect Beyond Borders** au menyu ya uteuzi wa maandishi (hadi MB 100 kwa faili)
  - **Tuma** katika menyu ya kubonyeza kwa muda mrefu ikoni ya CBB, ambayo pia unaweza kuiburuta kwenye skrini ya mwanzo kama kitufe chake; kwenye Pixel, Quick Tap huiendesha pia (**Mipangilio** → **Mfumo** → **Ishara** → **Quick Tap** → **Fungua programu**, kisha gia iliyo kando ya CBB)
  - Kigae cha **Sawazisha** katika Mipangilio ya Haraka ya Android huwasha au kuzima usawazishaji (bonyeza kwa muda mrefu ili kufungua programu).
- **Aurora OS na HarmonyOS:** Kufungua programu husawazisha kama ilivyo hapo juu. **Shiriki → Connect Beyond Borders** hutuma maandishi, picha, na faili (hadi MB 50 kwa pamoja); kwenye HarmonyOS huziweka kwenye foleni na **CBB** huzituma utakapoifungua tena. Aurora OS huonyesha hali na vitendo vya haraka vya usawazishaji kwenye jalada lake la programu; HarmonyOS inajumuisha wijeti ya skrini ya mwanzo na hali ya Live View.

Kwa picha, maandishi yenye muundo, na mahali faili zilizopokelewa zinapohifadhiwa, tazama [Picha, faili na maandishi yenye muundo](images-and-files.md).

### Kupanga vifaa

Unaweza kupanga vifaa vyako kwa mpangilio wako mwenyewe na kuvigawa katika **mikusanyiko** (kwa mfano, "Ofisi" au "Nyumbani"). Mpangilio wako na mikusanyiko hubaki kwenye kifaa hicho pekee na kamwe havishirikiwi na kikundi wala seva yoyote.

- Badilisha kati ya **Vigae** na **Orodha** (na **Obiti** kwenye kompyuta kibao na kompyuta za mezani) kutoka kwenye menyu kwenye **Mwanzo**.
- Anzisha **Panga vifaa** kutoka kwenye menyu (au bonyeza kigae kwa muda mrefu) ili kuburuta vifaa katika mpangilio au kuvidondosha kwenye mikusanyiko, au tumia **Rudi kwenye mpangilio wa kikundi** ili kuweka upya.
- Kikundi kinapokuwa na vifaa zaidi ya 12, **Mwanzo** huonyesha upau wa utafutaji na vichujio vya **Mtandaoni** / **Inahitaji uangalifu**.

### Kusimamia vifaa

Gusa kifaa chochote kwenye **Mwanzo** ili kuona hali yake, jukumu lake, mfumo wake wa uendeshaji, na toleo la Connect Beyond Borders, pamoja na maelezo ya ziada ya kiufundi (aina ya kifaa, anwani ya MAC, kitambulisho cha kifaa) chini ya **Zaidi**.

Ikiwa simu yako ni kifaa kikuu au msimamizi, ukurasa wa kifaa hukuruhusu:

- **Sawazisha** au **Nyamazisha / Ondoa unyamazishaji:** Washa au zima usawazishaji kwenye kompyuta iliyounganishwa, au nyamazisha kifaa chochote kwa dakika 15, saa 1, saa 8, au hadi msimamizi aondoe unyamazishaji (unaweza pia kunyamazisha moja kwa moja kutoka kitufe cha kona kwenye kigae cha kifaa).
- **Bandika:** Tuma maandishi, picha, au faili moja kwa moja kwenye programu iliyolengwa kwenye kompyuta iliyowasha kubandika kwa mbali ([Kubandika kwa mbali](remote-paste.md)).
- **Vitendo vya haraka:** Endesha vitendo vilivyoruhusiwa kama kufunga au kulaza kompyuta ([Vitendo vya haraka](quick-actions.md)).
- **Badilisha jina:** Badilisha jina la kifaa katika kikundi kizima.
- **Kifanye msimamizi** (kifaa kikuu pekee): Ruhusu simu nyingine au kompyuta kuongeza na kuondoa vifaa. Mac zenye Apple silicon au chipu ya T2 huhifadhi funguo za msimamizi kwenye Secure Enclave, na kompyuta za Linux na Windows zenye TPM huzihifadhi kwenye TPM. Kompyuta inayohifadhi funguo zake kwenye faili haiwi kamwe msimamizi; bado inaweza kuwa kitovu ([Funguo na uthibitisho](keys.md#admins-and-attestation)).
- **Kifanye kitovu:** Badilisha kompyuta ya msimamizi kuwa kitovu kwa ajili ya kusawazisha kupitia intaneti (simu kamwe si kitovu).
- **Gandisha / Yeyusha:** Gandisha kompyuta ya msimamizi iliyoibiwa ili hakuna kitu kinachotiwa sahihi nacho kinachohesabika hadi kifaa kikuu kikiyeyushe au kukiondoa.
- **Ondoa:** Ondoa kifaa kwenye kikundi mara moja.

Kila kitendo kinachobadilisha kikundi huomba uso wako, alama ya kidole, nambari ya siri, au (kwenye Aurora OS) PIN yako ya msimamizi. Kwenye Aurora OS 5, kipengele salama cha simu hutekeleza PIN hiyo, na PIN saba zisizo sahihi hufunga ufunguo wa msimamizi kabisa (simu inabaki kwenye kikundi kama mwanachama). Kwenye kifaa kikuu, programu pia huomba kufanya upya vitambulisho vya seva vya kikundi vya kusawazisha kupitia intaneti kila baada ya siku 30.

### Simu ya pili na simu iliyopotea

- **Ongeza simu ya pili:** Gusa **Jiunge na kikundi** kwenye simu ya pili, kisha uguse **+** kwenye simu yako kuu na uchanganue msimbo unaoonyeshwa na simu ya pili (ikiwa simu kuu ni ya Android, HarmonyOS au Aurora OS, simu ya pili ndiyo huchanganua msimbo wa simu kuu). Simu ya pili inajiunga kama mwanachama. Ifungue kwenye **Mwanzo** kwenye simu yako kuu na uguse **Kifanye msimamizi** ili uwe na simu ya pili ya msimamizi.
- **Simu ikipotea:** Iondoe kutoka **Mwanzo** kwenye simu nyingine ya msimamizi. Vifaa vyako vingine hubaki kwenye kikundi. Ikiwa simu iliyopotea ilikuwa **kifaa kikuu**, fungua **Mipangilio > Hamishia kikundi kwenye simu hii** kwenye kifaa kingine cha kikundi, weka ufunguo wako wa urejeshaji (karatasi au YubiKey), na uache simu iliyopotea bila alama ili kikundi kiikatae. Tazama [Kifaa kikipotea](lost-device.md).

### Mipangilio

Mipangilio ya msingi huonekana kwanza kwenye skrini ya **Mipangilio**:

- **Mwonekano na mandhari:** Chagua mwonekano wa **Mfumo**, **Giza**, au **Mwanga** na mojawapo ya **mandhari kumi na mbili** (Ubao, Ramani, Sahihi, Kioo, Laini, Uswisi, Maunzi, Art Deco, Kioo kiowevu, Terminal, Zamani, na Karatasi). Android 12 na mpya zaidi pia hutoa **Material You** (rangi za mandhari ya skrini); Aurora OS hufuata mandhari ya mfumo.
- **Lugha:** Fuata lugha ya mfumo au chagua kutoka lugha nane: Kiingereza, Kichina (Kilichorahisishwa), Kihispania, Kirusi, Kiarabu, Kiswahili, Kiebrania, na Kihindi. Kiarabu na Kiebrania hupanga kiolesura kutoka kulia kwenda kushoto.
- **Arifa:** Washa au zima swichi moja moja kwa vifaa vinavyojiunga au kuondoka, mabadiliko ya wasimamizi, ugandishaji, mabadiliko ya kifaa kikuu, na matatizo ya muunganisho wa kitovu (kwenye iPhone, chini ya **Mipangilio ya kina**, **Niarifu wakati**). Kwenye Android, **Niarifu programu ikiwa imefungwa** huwasha arifa zilizofungwa zinazoiamsha simu bila kufichua nakala zako; swichi hiyo husema kile ambacho Google na huduma ya arifa za kusukuma ya mradi hupata kujua. Kwenye iPhone, **Washa arifa** huonekana wakati arifa zimezimwa na husema kile ambacho Apple na huduma ya arifa za kusukuma ya mradi hupata kujua; ukiziruhusu, arifa zilizofungwa huja zenyewe, na huzimwa katika mipangilio ya iOS.
- **Ufunguo wa urejeshaji** (kwenye kifaa kikuu), au kwenye simu nyingine **Hamishia kikundi kwenye simu hii** chini ya **Mipangilio ya kina**.
- **Ondoka kwenye kikundi:** Hufuta funguo za simu hii na data ya kikundi huku ikibakiza mapendeleo yako. Vifaa vya kikundi vilivyowashwa vinaiondoa simu hii kwenye orodha zao mara moja. Ikiwa simu hii ndiyo kifaa kikuu na bado kuna vifaa vingine, huuliza tena na kuvitaja kwa majina, kisha huviondoa vyote na kuondoka. Vifaa vilivyowashwa hupata habari mara moja; vilivyozimwa hubaki na kikundi hadi uondoke kwenye kila kimoja.
- **Kuhusu na maelezo ya hitilafu:** Gusa safu ya **Toleo** mara saba ili kufichua **Onyesha maelezo ya hitilafu**, ambayo huonyesha chanzo chini ya ujumbe mfupi wa hitilafu unaporipoti tatizo. Kwenye Android (APK ya toleo kamili), **Kuhusu** pia hujumuisha ukaguzi wa masasisho na mipangilio ya masasisho ya kiotomatiki.

Washa **Mipangilio ya kina** ili kufikia:

- **Kwa nini haisawazishi:** Hueleza kwa maneno rahisi kwa nini kifaa hiki hakisawazishi na la kufanya baadaye (kwenye iPhone na iPad iko kwenye **Mwanzo** badala yake, wakati kuna hitilafu).
- **Intaneti** na **Relei pofu:** Huonyesha hali ya handaki na huruhusu kifaa kikuu kusanidi relei pofu kwa vikundi visivyo na kitovu ([Kupitia intaneti](over-the-internet.md)). Kwenye iPhone na Mac ziko mwishoni, kwa kifaa kikuu na wasimamizi, nyuma ya swichi yake yenyewe, **Seva na mitandao**, pamoja na **Mitandao mikali** ya kitovu.
- **Kikundi** (wasimamizi pekee): Weka **Muda wa nakala** (dakika 1 hadi saa 1; dakika 5 kwa chaguo-msingi), **Muda wa siri** (sekunde 5 hadi dakika 1; sekunde 60 kwa chaguo-msingi), na **Hitaji uthibitisho** (kwenye kifaa kikuu; [Funguo na uthibitisho](keys.md#require-attestation)).
- **Maabara** (Android, Aurora OS, na HarmonyOS): Vipengele vya majaribio kama kibodi ya Bluetooth ([Maabara](lab.md)).

### Kompyuta kibao na simu zinazokunjika

Kwenye skrini pana—iPad, kompyuta kibao za Android, kompyuta kibao za Aurora, kompyuta kibao za HarmonyOS, na simu zinazokunjika zikiwa zimekunjuliwa—programu hubadilika kiotomatiki hadi mwonekano uliogawanyika wenye upau wa pembeni (sehemu za **Vifaa vyote**, **Inahitaji uangalifu**, mikusanyiko, na mipangilio), chaguo la mpangilio wa **Obiti**, kidirisha cha maelezo ya kifaa upande kwa upande, njia za mkato za kibodi, na kuburuta na kudondosha (dondosha maandishi au faili kwenye kigae cha kifaa ili kubandika kwa mbali, au pembeni mwa vigae ili kunakili kwenye kikundi). Kwenye dirisha jembamba, kama hali ya skrini iliyogawanyika, hurudi kwenye mpangilio wa simu.

### Android TV

Kusakinisha APK ya Android kwenye Android TV, Google TV, au Fire OS hutoa kiolesura kinachoendeshwa kwa D-pad. TV hujiunga na kikundi kwa kuandika msimbo wa kuoanisha wa tarakimu sita kutoka simu au kompyuta ya msimamizi na huendeshwa kama mwanachama wa kupokea tu.

## Saa

Programu za **Apple Watch**, **Wear OS**, na **saa ya HarmonyOS** hufanya kazi kupitia simu yake iliyooanishwa na kamwe hazishikilii ubao wako wa kunakili. Kila programu ya saa huonyesha:

- Vifaa vingapi viko mtandaoni na orodha ya vifaa (iliyopangwa kulingana na mikusanyiko ya simu yako)
- Matukio ya karibuni ya kikundi (saa za Wear OS na HarmonyOS)
- Swichi za simu yako za **Sawazisha** (nyumba) na **Intaneti** (dunia)

Apple Watch hutumia rangi za iPhone yako na ina kurasa mbili. Wa kwanza una alama ileile ya muunganisho kama iPhone, idadi ya vifaa vilivyo mtandaoni, na vitufe viwili: alama ya kuwasha ya CBB kwenye iPhone yako na dunia ya **Intaneti**. Kukiwa na hitilafu, saa husema ni ipi; gusa alama kwa zaidi. Zungusha Digital Crown ili kuona vifaa.

Kwenye Apple Watch kila kifaa hufungua kadi yake, ambapo vitendo vya msimamizi na kitovu vya iPhone (kukifanya msimamizi au kitovu, au kurudisha hilo) huiomba iPhone yako ivifanye; fungua CBB kwenye iPhone ikiwa saa inasema hivyo.

Ili kuongeza Apple Watch, fungua CBB kwenye saa na uguse **Jiunge na kikundi**: inaonyesha msimbo, ambao unauchanganua kwenye iPhone yake kwa **Ongeza kifaa**. Saa ikishaidhinisha vitendo vya iPhone yako, **Ongeza kifaa** chake huonyesha msimbo na tarakimu sita kwa kifaa kipya, huku iPhone yako ikiviweka halali.

## Programu za kompyuta

**Programu ya Mac** (upau wa menyu) na **programu ya trei ya Linux na Windows** (trei ya mfumo) huunganishwa na huduma ya chinichini ambayo tayari inaendeshwa kwenye kompyuta yako. Ubao wako wa kunakili husawazisha kiotomatiki iwe dirisha la programu liko wazi au limefungwa, kwa hiyo hakuna vitufe vya mkono vya Tuma au Leta.

Programu zote mbili za kompyuta hutoa:

- **Ikoni ya trei ya mfumo au upau wa menyu:** Huonyesha idadi ya vifaa vilivyo mtandaoni, **Sawazisha** (pamoja na muda wa kusitisha), **Intaneti**, **Fungua CBB**, **Mipangilio**, arifa za sasisho, na **Acha**.
- **Dirisha kuu:** Huonyesha vifaa kama **Vigae**, **Orodha**, au **Obiti**, huunga mkono mpangilio maalum na **mikusanyiko**, huonyesha taarifa na arifa za kikundi, na hufungua kidirisha cha maelezo ya kifaa kando ya orodha.
- **Kuanza na kuoanisha:** Isipokuwa kwenye kikundi, hutoa **Unda kikundi**, **Jiunge na kikundi**, **Jiunge kwa mwaliko**, na **Hamishia kikundi kwenye kompyuta hii** (kwa kutumia ufunguo wa urejeshaji). Ikiwa kwenye kikundi kama msimamizi, **+** hufungua dirisha la kuoanisha (msimbo wa QR na tarakimu sita) au hutuma mwaliko.
- **Vidhibiti vya msimamizi na kitovu:** Hukuruhusu kubadilisha jina, kunyamazisha, kugandisha, kuondoa, kupandisha cheo wasimamizi, kusanidi kompyuta kama kitovu (ikiwemo mipangilio ya AmneziaWG, VLESS, na kisambazaji), na kurekebisha muda wa nakala na uthibitisho wa kikundi. Vitendo vinavyobadilisha kikundi huomba nywila yako ya msimamizi wa mfumo au uthibitisho wa mfumo (Touch ID, Windows Hello, au polkit).
- **Kubandika kwa mbali kwenye macOS:** Programu ya Mac hufanya kazi kama kipokeaji cha kubandika kwa mbali ikiwa wazi, mara unapoiwekea ruhusa ya Ufikivu katika **Mipangilio ya Mfumo > Faragha na Usalama > Ufikivu**.
- **Mipangilio:** Mwonekano, mandhari zote kumi na mbili, lugha nane, **Fungua wakati wa kuingia**, **Mipangilio ya kina** (kwenye programu ya trei ikiwemo **Kwa nini haisawazishi**), na **Onyesha maelezo ya hitilafu** (kubofya mara saba kwenye toleo). Programu ya Mac ina vitufe viwili vilevile vya mviringo na alama ileile ya muunganisho chini ya dirisha lake kama iPhone (elekeza kiashiria kwenye alama usome sababu, bofya kwa zaidi).

Kitu kisipofanya kazi kama inavyotarajiwa, tazama [Utatuzi wa matatizo](troubleshooting.md).
