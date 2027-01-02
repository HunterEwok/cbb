<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 18e50ef9dc2e -->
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
| **Apple Watch** (watchOS 10 au mpya zaidi) | Imejumuishwa na programu ya iPhone | Hufanya kazi kupitia iPhone iliyooanishwa, na kupitia intaneti iPhone isipofikika |
| **Wear OS** (Wear OS 3 au mpya zaidi) | `cbb-wear-X.Y.Z.apk` katika kila [toleo la GitHub](https://github.com/HunterEwok/cbb/releases) (sakinisha kwa `adb install`) | Hufanya kazi kupitia simu ya Android iliyooanishwa (toleo kamili) |
| **Aurora OS na Sailfish OS** | Imejengwa kutoka `apps/silica` (RPM zilizotiwa sahihi kwa Aurora OS 5.1.5) | Huhifadhi funguo katika OP-TEE (ufunguo mkuu nyuma ya PIN ya programu) kwenye Aurora 5; funguo za faili kwenye Aurora 4 na Sailfish OS |
| **HarmonyOS** (HarmonyOS 5 au mpya zaidi, simu, kompyuta kibao, na saa) | Inasubiri AppGallery; hadi wakati huo, imejengwa kutoka `apps/harmony` | Huhifadhi funguo katika HUKS; programu ya saa hufanya kazi kupitia simu ya HarmonyOS iliyooanishwa |
| **Programu ya Mac** (macOS 14 au mpya zaidi) | `cbb-X.Y.Z.pkg` katika kila [toleo la GitHub](https://github.com/HunterEwok/cbb/releases) | Programu ya upau wa menyu inayosakinishwa pamoja na huduma ya chinichini |
| **Programu ya trei ya Linux na Windows** | Imejumuishwa katika kumbukumbu za matoleo ya Windows na Linux (x86-64, ARM64) | Husakinishwa kiotomatiki pamoja na huduma (inahitaji GTK 4 na WebKitGTK 6.0 kwenye Linux) |

Ili kuona ni programu zipi zimejaribiwa kwenye maunzi halisi dhidi ya viigaji na CI, tazama [Usawa wa majukwaa](../parity.md#on-real-devices).

## Simu

### Anzisha au jiunge na kikundi

Unapofungua programu bila kikundi kilichosanidiwa, una chaguo tatu:

- **Unda kikundi:** Programu inaunda ufunguo mkuu wa kikundi ndani ya maunzi ya usalama ya simu yako (Secure Enclave kwenye iPhone, Keystore kwenye Android, OP-TEE kwenye Aurora OS 5, au HUKS kwenye HarmonyOS) na kukuomba uthibitishe kwa uso wako, alama ya kidole, nambari ya siri, au (kwenye Aurora OS) PIN ya programu yenyewe. Kisha inaonyesha **ufunguo wa urejeshaji** wa kikundi mara moja na kutoa chaguo la **Andika kwenye karatasi**, **Andika kwenye YubiKey** (kupitia NFC au USB-C inapoungwa mkono), au vyote viwili. Baada ya kuuhifadhi, programu inafungua **Mwanzo**, ambapo **+** huongeza kifaa.
- **Jiunge na kikundi:** Hufungua kamera ili kuchanganua msimbo unaoonyeshwa na **Ongeza kifaa** kwenye kifaa kikuu cha kikundi. **Onyesha msimbo wa QR** huonyesha badala yake msimbo wa QR wa simu hii na tarakimu nane, ili kifaa kikuu kiuchanganue au kiziandike. Simu hujiunga kama mwanachama kila mara; kifaa kikuu kinaweza kuipandisha cheo kuwa msimamizi baadaye.
- **Jiunge kwa mwaliko:** Hujiunga na kikundi kupitia intaneti, kwa seva ya kikundi. Huchanganua msimbo wa QR wa mwaliko au hupokea maandishi yake; hufungua pia faili ya mwaliko.

Ili kuongeza kifaa kutoka **Mwanzo** kwenye kifaa kikuu, gusa **+** na uchague **Ongeza kifaa** au **Tuma mwaliko** (kwa kifaa ambacho [hakiko kwenye mtandao wa karibu](over-the-internet.md#a-computer-that-is-not-on-the-local-network-an-invitation)). **Ongeza kifaa** hufungua kamera ili kuchanganua msimbo wa kifaa kipya. Unaweza pia kuandika tarakimu nane zinazoonyeshwa na kifaa kipya, au kuacha kifaa kipya chenye kamera kichanganue msimbo wa simu hii (**Onyesha msimbo wa QR**). Kisha programu inauliza kuhusu kifaa kipya kwa jina lake.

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

  Baada ya hapo, kugusa nyuma ya simu mara mbili hutuma ulichonakili, au huleta kile kompyuta ilichonakili, bila kufungua programu. Unaweza pia kuweka njia ya mkato ya **CBB** kwenye kitufe cha Kitendo, au kuiendesha kwa kutaja jina lake kwa Siri. Tumia kidhibiti cha **Sawazisha** katika Control Center (iOS 18 au mpya zaidi) kuwasha au kuzima usawazishaji. **Shiriki → Connect Beyond Borders** huweka kwenye foleni maandishi, viungo, picha, au faili (hadi MB 50 kwa pamoja) na kuzituma utakapofungua **CBB** tena. Kwenye iOS 17 au mpya zaidi, Dynamic Island na Skrini ya Kufunga huonyesha kuoanisha kunakoendelea, muda wa muunganisho na seva, na uthibitisho wa usawazishaji (kamwe si maandishi ya ubao wa kunakili).
- **Android:** Nakala kutoka kwenye kompyuta zako hufika kwenye ubao wa kunakili wa simu yako kiotomatiki chinichini. Ili kutuma nakala kutoka simu yako kiotomatiki pia, washa **Usawazishaji wa ubao wa kunakili** katika **Mipangilio** (huduma ya ufikivu; kwenye Android 13 au mpya zaidi, usakinishaji wa APK unahitaji **Ruhusu mipangilio iliyozuiliwa** katika Maelezo ya programu kwanza). Bila **Usawazishaji wa ubao wa kunakili**, tuma kwa mguso mmoja ukitumia:
  - **Tuma** kwenye arifa inayoendelea ya CBB
  - Wijeti ya skrini ya mwanzo ya **Tuma ubao wa kunakili**
  - **Shiriki → Connect Beyond Borders** au menyu ya uteuzi wa maandishi (hadi MB 100 kwa faili)
  - **Tuma** katika menyu ya kubonyeza kwa muda mrefu ikoni ya CBB, ambayo pia unaweza kuiburuta kwenye skrini ya mwanzo kama kitufe chake; kwenye Pixel, Quick Tap huiendesha pia (**Mipangilio** → **Mfumo** → **Ishara** → **Quick Tap** → **Fungua programu**, kisha gia iliyo kando ya CBB)
  - Kigae cha **Sawazisha** katika Mipangilio ya Haraka ya Android huwasha au kuzima usawazishaji (bonyeza kwa muda mrefu ili kufungua programu).
- **Aurora OS na HarmonyOS:** Kufungua programu husawazisha kama ilivyo hapo juu. **Shiriki → Connect Beyond Borders** hutuma maandishi, na huuliza picha na faili ziende kwenye kifaa kipi; kwenye HarmonyOS maandishi hutumwa utakapofungua **CBB** tena. Aurora OS huonyesha hali kwenye jalada lake la programu, ambapo pia usawazishaji huzimwa na kuwashwa; HarmonyOS inajumuisha wijeti ya skrini ya mwanzo na hali ya Live View.

Kwa picha, maandishi yenye muundo, na mahali faili zilizopokelewa zinapohifadhiwa, tazama [Picha, faili na maandishi yenye muundo](images-and-files.md).

### Kupanga vifaa

Unaweza kupanga vifaa vyako kwa mpangilio wako mwenyewe na kuvigawa katika **mikusanyiko** (kwa mfano, "Ofisi" au "Nyumbani"). Mpangilio wako na mikusanyiko hubaki kwenye kifaa hicho pekee na kamwe havishirikiwi na kikundi wala seva yoyote.

- Badilisha kati ya **Vigae** na **Orodha** (na **Obiti** kwenye kompyuta kibao na kompyuta za mezani) kutoka kwenye menyu kwenye **Mwanzo**.
- Anzisha **Panga vifaa** kutoka kwenye menyu (au bonyeza kigae kwa muda mrefu) ili kuburuta vifaa katika mpangilio au kuvidondosha kwenye mikusanyiko, au tumia **Rudi kwenye mpangilio wa kikundi** ili kuweka upya.
- Kikundi kinapokuwa na vifaa zaidi ya 12, **Mwanzo** huonyesha upau wa utafutaji na vichujio vya **Mtandaoni** / **Inahitaji uangalifu**.

### Kusimamia vifaa

Gusa kifaa chochote kwenye **Mwanzo** ili kuona hali yake, jukumu lake, mfumo wake wa uendeshaji, na toleo la Connect Beyond Borders, pamoja na maelezo ya ziada ya kiufundi (aina ya kifaa, anwani ya MAC, kitambulisho cha kifaa) chini ya **Zaidi**.

Ukurasa wa kifaa una vitufe ambavyo simu yako inaweza kutumia juu yake:

- **Sawazisha** au **Nyamazisha / Ondoa unyamazishaji:** Washa au zima usawazishaji kwenye kompyuta iliyounganishwa, au nyamazisha kifaa chochote kwa dakika 15, saa 1, saa 8, au hadi unyamazishaji uondolewe (unaweza pia kunyamazisha moja kwa moja kutoka kitufe cha kona kwenye kigae cha kifaa).
- **Bandika:** Tuma maandishi, picha, au faili moja kwa moja kwenye programu iliyolengwa kwenye kompyuta iliyowasha kubandika kwa mbali ([Kubandika kwa mbali](remote-paste.md)).
- **Vitendo vya haraka:** Endesha vitendo vilivyoruhusiwa kama kufunga au kulaza kompyuta ([Vitendo vya haraka](quick-actions.md)).
- **Kifanye msimamizi** (kifaa kikuu pekee): Ruhusu simu nyingine au kompyuta [kuanza kuongeza vifaa](#add-a-device-on-an-admin). Unathibitisha kila kimoja kwenye kifaa kikuu. Mac zenye Apple silicon au chipu ya T2 huhifadhi funguo zake kwenye Secure Enclave, na kompyuta za Linux na Windows zenye TPM huzihifadhi kwenye TPM. Yeyote anayenakili funguo za kifaa kinachozihifadhi kwenye faili anaweza kutenda kama msimamizi huyu, na programu husema hivyo kwanza ([Funguo na uthibitisho](keys.md#admins-and-attestation)).
- **Badilisha jina** na **Ondoa** (kifaa kikuu pekee): Kipe kifaa jina lingine, au kiondoe kwenye kikundi.

Kila kitendo kinachobadilisha kikundi huomba uso wako, alama ya kidole, nambari ya siri, au (kwenye Aurora OS 5) PIN yako ya msimamizi. Kipengele salama cha simu hutekeleza PIN hiyo, na PIN saba zisizo sahihi hufunga kabisa hifadhi ya funguo iliyo nyuma yake. Simu haiwezi tena kubadilisha kikundi. Kwa kuwa kufungwa huko hubaki hata baada ya kuondoka kwenye kikundi, simu inaweza kuwa kifaa kikuu tena baada tu ya **CBB** kusakinishwa upya.

### Kuongeza kifaa kwenye msimamizi

Kifaa kikuu kisipokuwa karibu, msimamizi huanza kuongeza kifaa, nawe unakithibitisha kwenye kifaa kikuu:

1. Kwenye kifaa kipya chagua **Jiunge na kikundi**. Kinaonyesha msimbo wa QR na tarakimu nane.
2. Kwenye msimamizi chagua **Ongeza kifaa**, kisha changanua msimbo au andika tarakimu, na uthibitishe kwa uso, alama ya kidole au nambari ya siri. Simu inahitaji kufunga skrini kwa ajili ya hilo.
3. Kwenye kifaa kikuu fungua **CBB**. **Mwanzo** husema **JINA inaomba kujiunga na kikundi. Imetumwa na MSIMAMIZI.** Gusa **Jibu**, hakikisha kwamba hiki ndicho kifaa unachoongeza, na uguse **Ongeza**.

**Matokeo:** Kifaa kipya, msimamizi na kifaa kikuu vyote husema kwamba kimejiunga.

- Msimbo unatumika kwa dakika 5. Ikiwa kifaa kikuu kilikuwa kimezimwa kwa muda mrefu zaidi, anza tena.
- Kifaa kikuu na kifaa kipya lazima viwe kwenye mtandao mmoja wa ndani. Msimamizi hupeleka msimbo tu.
- Swali ambalo hukulianzisha likitokea, gusa **Usiongeze**, na uangalie kama msimamizi bado uko mikononi mwako.
- **Bila swali:** washa **Mipangilio > Mipangilio ya kina > Ongeza bila kuuliza** kwenye kifaa kikuu. Kisha kinauliza mara moja kuhusu kila msimamizi, ambaye kifaa chake kinaweza kufungua ufunguo wa kikundi tangu hapo.
- Programu za iPhone, iPad na Mac hufanya hivi. Kwenye kompyuta nyingine tumia `cbb pair` ([Bila programu](without-app.md#3-add-a-second-admin-and-keep-your-recovery-sheet-safe)).

### Simu ya pili na simu iliyopotea

- **Ongeza simu ya pili:** Kwenye simu ya pili gusa **Jiunge na kikundi**, kisha **Onyesha msimbo wa QR**. Kwenye simu yako kuu gusa **+**, chagua **Ongeza kifaa** na uchanganue msimbo huo. Simu ya pili inajiunga kama mwanachama.
- **Simu ikipotea:** Iondoe kutoka **Mwanzo** kwenye kifaa kikuu. Vifaa vyako vingine hubaki kwenye kikundi. Ikiwa simu iliyopotea ilikuwa **kifaa kikuu**, fungua **Mipangilio > Hamishia kikundi kwenye kifaa hiki** kwenye kifaa kingine cha kikundi, weka ufunguo wako wa urejeshaji (karatasi au YubiKey), na uache simu iliyopotea bila alama ili kikundi kiikatae. Tazama [Kifaa kikipotea](lost-device.md).

### Mipangilio

Mipangilio ya msingi huonekana kwanza kwenye skrini ya **Mipangilio**:

- **Mwonekano na mandhari:** Chagua mwonekano wa **Mfumo**, **Giza**, au **Mwanga** na mojawapo ya **mandhari kumi na mbili** (Ubao, Ramani, Sahihi, Kioo, Laini, Uswisi, Maunzi, Art Deco, Kioo kiowevu, Terminal, Zamani, na Karatasi). Android 12 na mpya zaidi pia hutoa **Material You** (rangi za mandhari ya skrini); Aurora OS hufuata mandhari ya mfumo.
- **Lugha:** Fuata lugha ya mfumo au chagua kutoka lugha nane: Kiingereza, Kichina (Kilichorahisishwa), Kihispania, Kirusi, Kiarabu, Kiswahili, Kiebrania, na Kihindi. Kiarabu na Kiebrania hupanga kiolesura kutoka kulia kwenda kushoto.
- **Arifa:** Washa au zima swichi moja moja kwa vifaa vinavyojiunga au kuondoka, mabadiliko ya wasimamizi, mabadiliko ya kifaa kikuu, na matatizo ya muunganisho na seva (kwenye iPhone, chini ya **Mipangilio ya kina**, **Niarifu wakati**). Kwenye Android, **Niarifu programu ikiwa imefungwa** huruhusu vifaa vyako kuiamsha simu vinapoihitaji, kwa arifa ya kusukuma isiyo na chochote cha nakala zako; swichi hiyo husema kile ambacho Google na huduma ya arifa za kusukuma ya mradi hupata kujua. HarmonyOS ina swichi hiyo hiyo, ikiwa na Huawei badala ya Google, na Huawei hufikisha arifa hizo China bara pekee. Kwenye iPhone, **Washa arifa** huonekana wakati arifa zimezimwa na husema kile ambacho Apple na huduma ya arifa za kusukuma ya mradi hupata kujua; ukiziruhusu, vifaa vyako vinaweza kuiamsha simu kwa njia hiyo hiyo, na arifa huzimwa katika mipangilio ya iOS.
- **Ufunguo wa urejeshaji** (kwenye kifaa kikuu), au kwenye simu nyingine **Hamishia kikundi kwenye kifaa hiki** chini ya **Mipangilio ya kina**.
- **Ondoka kwenye kikundi:** Hufuta funguo za simu hii na data ya kikundi huku ikibakiza mapendeleo yako. Vifaa vya kikundi vilivyowashwa vinaiondoa simu hii kwenye orodha zao mara moja. Ikiwa simu hii ndiyo kifaa kikuu na bado kuna vifaa vingine, kitufe ni **Funga kikundi**: hukitaja kila kifaa, na kikundi kinaisha kwa vyote. Vifaa vilivyowashwa hukifuta mara moja; vilivyozimwa hukifuta vinapofikia tena simu hii. Kwa hiyo simu hii inabaki kwenye kikundi kilichofungwa; ondoka hapo vingine vyote vikishawashwa.
- **Kuhusu na maelezo ya hitilafu:** Gusa safu ya **Toleo** mara saba ili kufichua **Onyesha maelezo ya hitilafu**, ambayo huonyesha chanzo chini ya ujumbe mfupi wa hitilafu unaporipoti tatizo. Kwenye Android (APK ya toleo kamili), **Kuhusu** pia hujumuisha ukaguzi wa masasisho na mipangilio ya masasisho ya kiotomatiki.

Washa **Mipangilio ya kina** ili kufikia:

- **Kwa nini haisawazishi:** Hueleza kwa maneno rahisi kwa nini kifaa hiki hakisawazishi na la kufanya baadaye (kwenye iPhone na iPad iko kwenye **Mwanzo** badala yake, wakati kuna hitilafu).
- **Kikundi** (kwenye kifaa kikuu pekee): Weka **Muda wa nakala** (dakika 1 hadi saa 1; dakika 5 kwa chaguo-msingi), **Muda wa siri** (sekunde 5 hadi dakika 2; sekunde 60 kwa chaguo-msingi), na **Hitaji uthibitisho** ([Funguo na uthibitisho](keys.md#require-attestation)).
- **Maabara** (Android, Aurora OS, na HarmonyOS): Vipengele vya majaribio kama kibodi ya Bluetooth ([Maabara](lab.md)).

### Kompyuta kibao na simu zinazokunjika

Kwenye skrini pana—iPad, kompyuta kibao za Android, kompyuta kibao za Aurora, kompyuta kibao za HarmonyOS, na simu zinazokunjika zikiwa zimekunjuliwa—programu hubadilika kiotomatiki hadi mwonekano uliogawanyika wenye upau wa pembeni (sehemu za **Vifaa vyote**, mikusanyiko, na mipangilio), chaguo la mpangilio wa **Obiti**, kidirisha cha maelezo ya kifaa upande kwa upande, njia za mkato za kibodi, na kuburuta na kudondosha (dondosha maandishi au faili kwenye kigae cha kifaa ili kubandika kwa mbali, au pembeni mwa vigae ili kunakili kwenye kikundi). Kwenye dirisha jembamba, kama hali ya skrini iliyogawanyika, hurudi kwenye mpangilio wa simu.

### Android TV

Kusakinisha APK ya Android kwenye Android TV, Google TV, au Fire OS hutoa kiolesura kinachoendeshwa kwa D-pad. TV inayojiunga na kikundi huonyesha msimbo wa QR na tarakimu nane, ambazo kifaa kikuu cha kikundi huchanganua au kuandika, na huendeshwa kama mwanachama wa kupokea tu.

## Saa

Programu za **Apple Watch**, **Wear OS**, na **saa ya HarmonyOS** hufanya kazi kupitia simu yake iliyooanishwa na kamwe hazionyeshi ubao wako wa kunakili. Kila programu ya saa huonyesha:

- Vifaa vingapi viko mtandaoni na orodha ya vifaa (iliyopangwa kulingana na mikusanyiko ya simu yako)
- Matukio ya karibuni ya kikundi (saa za Wear OS na HarmonyOS)
- Swichi za simu yako za **Sawazisha** (nyumba) na **Intaneti** (dunia)

Apple Watch hutumia rangi za iPhone yako na ina kurasa mbili. Wa kwanza una alama ileile ya muunganisho kama iPhone, idadi ya vifaa vilivyo mtandaoni, na vitufe viwili: alama ya kuwasha ya CBB kwenye iPhone yako na dunia ya **Intaneti**. Kukiwa na hitilafu, saa husema ni ipi; gusa alama kwa zaidi. Zungusha Digital Crown ili kuona vifaa.

Kwenye Apple Watch kila kifaa hufungua kadi yake, ambapo vitendo vya msimamizi vya iPhone (kukifanya msimamizi, au kurudisha hilo) huiomba iPhone yako ivifanye; fungua CBB kwenye iPhone ikiwa saa inasema hivyo.

Ili kuongeza Apple Watch, fungua CBB kwenye saa na uguse **Jiunge na kikundi**: inaonyesha msimbo, ambao unauchanganua kwenye iPhone yake kwa **Ongeza kifaa**. iPhone hiyo lazima iwe kifaa kikuu cha kikundi. Ikiwa kifaa kikuu ni kingine, kama vile Mac, tengeneza mwaliko hapo na uufungue kwenye iPhone wakati saa inaonyesha msimbo wake. Saa ni kifaa kinachojitegemea na hubaki kwenye kikundi iPhone inapokiacha.

iPhone yake isipofikika, Apple Watch huunganishwa na kikundi chako kupitia intaneti yenyewe. Ili kuzima hilo, tumia **Sawazisha bila iPhone** kwenye mipangilio ya saa. Kwa [seva yako mwenyewe](../admin/server.md#behind-a-web-server) hufanya kazi tu ikiwa seva ina cheti kutoka mamlaka ya umma, kama vile Let's Encrypt.

## Programu za kompyuta

**Programu ya Mac** (upau wa menyu) na **programu ya trei ya Linux na Windows** (trei ya mfumo) huunganishwa na huduma ya chinichini ambayo tayari inaendeshwa kwenye kompyuta yako. Ubao wako wa kunakili husawazisha kiotomatiki iwe dirisha la programu liko wazi au limefungwa, kwa hiyo hakuna vitufe vya mkono vya Tuma au Leta.

Programu zote mbili za kompyuta hutoa:

- **Ikoni ya trei ya mfumo au upau wa menyu:** Huonyesha idadi ya vifaa vilivyo mtandaoni, **Sawazisha** (pamoja na muda wa kusitisha), **Intaneti**, **Fungua CBB**, **Mipangilio**, arifa za sasisho, na **Acha**.
- **Dirisha kuu:** Huonyesha vifaa kama **Vigae**, **Orodha**, au **Obiti**, huunga mkono mpangilio maalum na **mikusanyiko**, huonyesha taarifa na arifa za kikundi, na hufungua kidirisha cha maelezo ya kifaa kando ya orodha.
- **Kuanza na kuoanisha:** Isipokuwa kwenye kikundi, hutoa **Unda kikundi**, **Jiunge na kikundi**, **Jiunge kwa mwaliko** (kwa kubandika maandishi yake), na **Hamishia kikundi kwenye kompyuta hii** (kwa kutumia ufunguo wa urejeshaji). Kwenye kifaa kikuu cha kikundi, **+** huongeza kifaa kwa tarakimu nane kinazoonyesha, huonyesha msimbo wa QR ili simu iuchanganue, au hutuma mwaliko.
- **Vidhibiti vya msimamizi:** Hukuruhusu kunyamazisha vifaa. Kwenye kifaa kikuu pia huondoa na kubadilisha majina ya vifaa, hufanya wasimamizi, na huweka muda wa nakala na uthibitisho wa kikundi. Vitendo vinavyobadilisha kikundi huomba nywila yako ya msimamizi wa mfumo au uthibitisho wa mfumo (Touch ID, Windows Hello, au polkit).
- **Kubandika kwa mbali kwenye macOS:** Programu ya Mac hufanya kazi kama kipokeaji cha kubandika kwa mbali ikiwa wazi, mara unapoiwekea ruhusa ya Ufikivu katika **Mipangilio ya Mfumo > Faragha na Usalama > Ufikivu**.
- **Mipangilio:** Mwonekano, mandhari zote kumi na mbili, lugha nane, **Fungua wakati wa kuingia**, **Mipangilio ya kina** (kwenye programu ya trei ikiwemo **Kwa nini haisawazishi**), na **Onyesha maelezo ya hitilafu** (kubofya mara saba kwenye toleo). Programu ya Mac ina vitufe viwili vilevile vya mviringo na alama ileile ya muunganisho chini ya dirisha lake kama iPhone (elekeza kiashiria kwenye alama usome sababu, bofya kwa zaidi).

## Kwenye terminal

Kwenye kompyuta isiyo na eneo-kazi, au kupitia SSH, endesha:

```sh
cbb ui
```

Hufungua skrini zilezile za programu za kompyuta, zikiandikwa kwa maandishi: vifaa vyako, kuongeza na kujiunga, faili, na mipangilio. Hufanya kazi kwenye kila kompyuta isipokuwa Windows.

- **Vitufe:** Tab na mishale husogeza, Enter hubonyeza, Space hufungua menyu ya kifaa, Esc hurudi nyuma, na Ctrl+C hufunga programu. Ubao wako wa kunakili huendelea kusawazisha.
- **Kuongeza simu:** programu huonyesha msimbo wa QR kwenye terminal ili simu iuchanganue. Kompyuta nyingine hujiunga kwa tarakimu zake nane.
- **Kubadilisha kikundi:** endesha `sudo cbb ui` ikiwa programu inasema kwamba ni msimamizi pekee anayeweza kufanya hivyo.

Kitu kisipofanya kazi kama inavyotarajiwa, tazama [Utatuzi wa matatizo](troubleshooting.md).
