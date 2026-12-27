<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: cf334a25a24f -->
# Utatuzi wa matatizo

Kwa yeyote ambaye vifaa vyake havisawazishi, vinashindwa kuoanishwa, au vinatoa hitilafu. Kila kipengee hapa chini kinaorodhesha **dalili**, **chanzo**, na **suluhisho**.

## Anza na uchunguzi

Kabla ya kubadilisha mipangilio, angalia kile Connect Beyond Borders inaripoti:

- **Kwenye programu ya simu au kompyuta:** Fungua **Mipangilio**, washa **Mipangilio ya kina**, na uangalie **Kwa nini haisawazishi** kwa maelezo ya maneno rahisi na hatua inayofuata. Ili kuonyesha hitilafu za kiufundi chini ya ujumbe mfupi, gusa **Toleo** mara saba katika **Mipangilio** na uwashe **Onyesha maelezo ya hitilafu**.
- **Kwenye terminal:** Endesha `cbb status` ili kuona kama huduma inaendeshwa, hali ya kikundi chako, vifaa vilivyounganishwa, na hali ya usawazishaji kupitia intaneti. Tanguliza amri yoyote kwa `CBB_DEBUG=1` (kwenye Windows PowerShell, endesha `$env:CBB_DEBUG = "1"` kwanza) ili kuchapisha hitilafu ya msingi:

  ```sh
  CBB_DEBUG=1 cbb status
  ```

- **Kagua kumbukumbu za huduma:** Kwenye Linux, endesha `journalctl -u cbb` kwa huduma na `journalctl --user` kwa wakala wa ubao wa kunakili wa eneo-kazi. Njia za kumbukumbu za macOS, Windows, FreeBSD, na OpenWrt ziko katika [Vifaa, milango na faili](../reference/devices.md#files-and-logs), na swichi za uchunguzi za kila sehemu ziko katika [Ujumbe wa hitilafu na maelezo yake](../reference/errors.md).

## Amri na huduma

### "the Connect Beyond Borders service is not running"

- **Chanzo:** Huduma ya chinichini imesimama au ilishindwa kuanza.
- **Suluhisho:** Anzisha huduma kwa mfumo wako wa uendeshaji na uchunguze kumbukumbu yake ikiwa itatoka tena:
  - **Linux:** `sudo systemctl start cbb` (bila root: `systemctl --user start cbb`)
  - **macOS:** `sudo launchctl kickstart -k system/tools.cbb`
  - **Windows (PowerShell ya msimamizi wa mfumo):** `Start-Service cbb`
  - **FreeBSD:** `sudo service cbb start`
  - **OpenWrt:** `/etc/init.d/cbb start`

### "permission denied" kwenye soketi ya udhibiti baada ya kusakinisha

- **Chanzo:** Kisakinishi kiliongeza akaunti yako ya mtumiaji kwenye kikundi `cbb` (`_cbb` kwenye macOS), na uanachama mpya wa kikundi huanza kufanya kazi baada ya kuingia kwako kunakofuata pekee.
- **Suluhisho:** Toka na uingie tena (kwenye Windows, fungua dirisha jipya la terminal). Hadi utakapoingia tena, endesha amri kwa `sudo cbb ...`.

### "This device's storage is full" (Hifadhi ya kifaa hiki imejaa)

- **Chanzo:** Hakuna nafasi iliyobaki kwenye diski, au mgao wako umeisha, kwa hiyo CBB haihifadhi mabadiliko wala haitumi nakala.
- **Suluhisho:** Ondoa baadhi ya vitu ili kupata nafasi, kisha ujaribu tena. Isiposaidia, washa upya kifaa; kwenye kompyuta inatosha kuwasha upya huduma: kikundi ambacho hakikuanza kwa kukosa nafasi huanza wakati huo tu.

### "The saved group of this device is damaged" (Kikundi kilichohifadhiwa kwenye kifaa hiki kimeharibika)

- **Chanzo:** Faili ya kikundi kwenye kifaa hiki haipo au haifunguki. Vifaa vingine haviathiriki.
- **Suluhisho:** Endesha `sudo cbb leave` kwenye kompyuta (au gusa **Ondoka kwenye kikundi** katika programu), kisha uoanishe kifaa tena. Kwenye kifaa kikuu, badala yake rudisha kikundi kwa ufunguo wake wa urejeshaji: `sudo cbb recovery` ([Kifaa kikipotea au kuibwa](lost-device.md)).

### `cbb status` inasema kuwa ufunguo wa mmiliki umetia saini hali mbili tofauti za kikundi

- **Chanzo:** Mtu fulani ana nakala ya ufunguo wa mmiliki wa kikundi, au kifaa kikuu kilirudishwa kutoka nakala rudufu ya zamani kikabadilisha kikundi tena.
- **Suluhisho:** Hamishia kikundi kwenye simu au kompyuta nyingine kwa ufunguo wa urejeshaji: hilo huunda ufunguo mpya wa mmiliki ([Hamishia kikundi](lost-device.md#2-if-it-was-the-main-device-move-the-group)). Ikiwa mtu mwingine angeweza kuingia kwenye kifaa kikuu cha zamani, kiache nje ya kikundi katika hatua hiyohiyo.

## Vifaa havionani kwenye mtandao wa karibu

### `cbb status` inaonya kuwa vifaa kwenye mtandao wa karibu haviwezi kuunganishwa na kompyuta hii

- **Chanzo:** Ngome ya kompyuta inazuia **mlango wa TCP 8764** unaoingia (au mlango wako maalum wa mwanachama) au **mlango wa UDP 5353** (mDNS).
- **Suluhisho:** Endesha kisakinishi tena na ujibu `y` kwenye swali la ngome, au ongeza kanuni kwa mkono ukitumia amri zilizo katika [Kusakinisha: ngome](install.md#the-firewall).

### `cbb status` inasema kompyuta nyingine haziwezi kuipata kompyuta hii

- **Chanzo:** Kompyuta hujitangaza na kukubali miunganisho ya ndani kwenye mitandao inayoaminika pekee. Ikiwa ulibadilisha kipanga njia chako au kubadilisha subnet, kompyuta inauchukulia mtandao kuwa usiojulikana.
- **Suluhisho:** Weka mtandao wa sasa kama mtandao wa karibu: endesha `sudo cbb network` kwenye kompyuta, au bofya **Amini mtandao huu** katika programu ya Mac au programu ya trei.

### Vifaa viko kwenye subnet au VLAN tofauti

- **Chanzo:** Ugunduzi wa mtandao wa karibu (mDNS) hauvuki vipanga njia kati ya subnet tofauti (kwa mfano, `192.168.0.x` na `192.168.20.x`).
- **Suluhisho:** Washa **Intaneti** kwenye vifaa vya mitandao yote miwili ([Kupitia intaneti](over-the-internet.md)), endesha `cbb` kwenye kipanga njia kilichounganishwa na subnet zote mbili, au pitisha `-peer HOST:PORT` kwa huduma kwenye kifaa kidogo ([Vifaa vidogo](../../member/README.md#install)).

### Vifaa kwenye Wi-Fi haviwezi kuunganishwa kati yao kabisa

- **Chanzo:** Kipanga njia kimewasha **Guest Wi-Fi** au **AP / client isolation**, jambo linalozuia vifaa visivyotumia waya kuwasiliana moja kwa moja.
- **Suluhisho:** Hamisha vifaa vyako kwenye mtandao wako mkuu wa Wi-Fi wa karibu au zima client isolation kwenye kipanga njia.

### Vifaa viwili viko mtandaoni lakini havibadilishani nakala kamwe

- **Chanzo:** Kifaa kimoja kiko kwenye kikundi tofauti, **Sawazisha** imezimwa, au kifaa hicho kimenyamazishwa.
- **Suluhisho:**
  - Kagua **Sawazisha** kwenye vifaa vyote viwili (`cbb status` au **Mwanzo** katika programu) na uhakikishe hakuna kifaa kilichonyamazishwa.
  - Kagua lebo ya kikundi katika `cbb status`. Ikiwa kompyuta iko kwenye kikundi kisicho sahihi, endesha `sudo cbb leave` juu yake, ioanishe na kikundi sahihi, na uondoe ingizo lake la zamani kutoka kwenye kikundi kisicho sahihi.

### `cbb status` au programu inasema kifaa hiki kiliondolewa kwenye kikundi

- **Chanzo:** Kifaa kikuu cha kikundi kiliondoa kifaa hiki, kwa hiyo wanachama wengine wote wa kikundi wanakataa miunganisho yake.
- **Suluhisho:** Endesha `sudo cbb leave` kwenye kompyuta (au gusa **Ondoka kwenye kikundi** katika programu ya simu au kompyuta), kisha uoanishe kifaa tena kama kifaa kipya.

## Kuoanisha kunashindwa

### Tarakimu si sahihi, au muda wa msimbo umekwisha

- **Chanzo:** Msimbo na tarakimu za kifaa kipya ni halali kwa dakika 5, na baada ya jaribio moja lisilo sahihi tarakimu hubadilika.
- **Suluhisho:** Onyesha mpya kwenye kifaa kipya (**Onyesha tarakimu mpya** katika programu, Enter kwenye terminal ya `cbb pair`) na uandike tarakimu zote nane kwenye kifaa kikuu cha kikundi, au uchanganue msimbo wa QR hapo.

### Simu haiwezi kufikia kompyuta baada ya kuchanganua msimbo wa QR

- **Chanzo:** Simu na kompyuta ziko kwenye mitandao tofauti, ngome ya kompyuta inazuia mlango wa TCP 8764, au ufikiaji wa Mtandao wa Ndani wa iOS umekataliwa.
- **Suluhisho:**
  1. Thibitisha kuwa vifaa vyote viwili viko kwenye Wi-Fi au LAN moja ya karibu.
  2. Hakikisha ngome ya kompyuta inaruhusu mlango wa TCP 8764 ([ngome](install.md#the-firewall)).
  3. Kwenye iPhone, washa **Settings > Privacy & Security > Local Network > CBB**.

## Kusawazisha kupitia intaneti

### Kifaa hakifikii seva

- **Chanzo:** Mojawapo ya haya:
  - **Intaneti** au **Sawazisha** imezimwa kwenye kifaa, au kifaa hakina intaneti.
  - Mtandao unaotembelea unazuia muunganisho, au unataka uingie kwenye ukurasa wa wavuti kwanza.
  - Kanuni ya mfumo ya mtandao unaotoka nje ya kompyuta bado haina seva hiyo.
  - Saa ya kifaa si sahihi, kwa hiyo haikubali cheti cha seva.
  - Seva yako mwenyewe imezimwa, mlango wake umefungwa, au anwani yako ya umma imebadilika.
- **Suluhisho:**
  1. Endesha `cbb global` kwenye kompyuta ili kusoma kikundi kina seva ipi na hitilafu halisi. Kwenye simu, fungua **Kwa nini haisawazishi**.
  2. Ikiwa `cbb global` inasema kuwa kanuni ya mfumo ya mtandao unaotoka nje iko nyuma, endesha `sudo cbb global allow` kwenye kompyuta hiyo.
  3. Ikiwa inafanya kazi kwenye data ya simu na si kwenye mtandao huu, tazama [Mitandao inayozuia miunganisho](blocked-networks.md).
  4. Kagua seva yako mwenyewe: kwamba inaendeshwa, kwamba ngome ya mashine na kipanga njia chako vinaruhusu mlango wake wa TCP upite (8765, au ule ulioweka), na kwamba anwani iliyo kwenye kiungo chake ndiyo anwani ya umma ambayo kipanga njia chako kinaonyesha sasa. Jina la kikoa ambalo kipanga njia chako hulisasisha hukuondolea haja ya kiungo kipya. Tazama [Seva yako mwenyewe](../admin/server.md).
  5. Ikiwa kifaa kilikuwa kimezimwa kwa muda mrefu wakati kikundi kilipata seva nyingine, kiunganishe kwenye mtandao wa karibu mara moja, kando ya kifaa kingine cha kikundi.
  6. Ili kuweka kumbukumbu za maelezo kwenye Linux, weka `CBB_DEBUG=1` kwenye huduma na uianzishe upya:

     ```sh
     sudo systemctl edit cbb
     ```

     Ongeza mistari hii, hifadhi, na uanzishe upya:

     ```ini
     [Service]
     Environment=CBB_DEBUG=1
     ```

     ```sh
     sudo systemctl restart cbb
     ```

     Kisha chunguza `journalctl -u cbb`.

### Seva imeunganishwa, lakini nakala haifiki

- **Chanzo:** Mojawapo ya haya:
  - Kifaa kingine kimezima **Intaneti**.
  - Vifaa hivyo viwili havijawahi kukutana kwenye mtandao wa karibu, na vyote viwili viliwasha **Intaneti** baada ya badiliko la mwisho la kikundi.
  - Kimojawapo kilikuwa kimezimwa au kimelala wakati kingine kilipojiunga, na kifaa kikuu hakikuwashwa tangu wakati huo.
  - Kifaa kililala muda mrefu zaidi ya nakala inavyoishi, dakika 5 kwa chaguo-msingi.
  - Ni picha au faili, na kikundi chako kinatumia `cbb.tools`, ambayo haibebi yoyote.
- **Suluhisho:** Washa **Intaneti** huko. Washa kifaa kikuu. Leta vifaa vyote viwili kwenye mtandao mmoja wa karibu mara moja, huku **Intaneti** ikiwa imewashwa, au badilisha kitu katika kikundi kwenye kifaa kikuu, kama haki za kifaa. Tuma picha na faili kwenye mtandao wa karibu au kupitia [seva yako mwenyewe](over-the-internet.md#a-server-of-your-own).

## Simu

### Android: "Restricted setting" inazuia kuwasha huduma ya ufikivu

- **Chanzo:** Android 13 na mpya zaidi huzuia ruhusa za ufikivu kwa programu zilizosakinishwa kutoka APK nje ya duka la programu.
- **Suluhisho:** Fungua **Settings > Apps > CBB** (Maelezo ya programu) kwenye Android, gusa menyu ya **⋮** kwenye kona ya juu, gusa **Ruhusu mipangilio iliyozuiliwa**, kisha uwashe **Usawazishaji wa ubao wa kunakili** katika mipangilio ya Ufikivu.

### Android: nakala kutoka kompyuta zinaacha kufika chinichini

- **Chanzo:** Uboreshaji wa betri ulisimamisha huduma ya mbele ya chinichini ya programu.
- **Suluhisho:** Fungua **Settings > Apps > CBB > Battery** kwenye Android na uweke kuwa **Unrestricted**.

### iPhone: iOS inaomba ruhusa ya kubandika kila mara unaposawazisha

- **Chanzo:** iOS huweka **Bandika kutoka Programu Nyingine** kuwa **Uliza** kwa chaguo-msingi.
- **Suluhisho:** Fungua **Settings > Apps > CBB > Paste from Other Apps** kwenye iPhone na uchague **Allow**.

### Aurora OS 5: PIN ya msimamizi imefungwa

- **Chanzo:** Kwenye kifaa kikuu chenye Aurora OS 5, majaribio saba yasiyo sahihi ya PIN ya msimamizi hufunga kabisa hifadhi ya ufunguo mkuu katika kipengele salama cha simu. Kufungwa huko hubaki hata baada ya kuondoka kwenye kikundi.
- **Suluhisho:** Simu hii haiwezi tena kubadilisha kikundi. Ikiwa una ufunguo wa urejeshaji wa kikundi, hamishia kikundi kwenye kifaa kingine ([Kifaa kikipotea](lost-device.md#2-if-it-was-the-main-device-move-the-group)). Simu hii inaweza kuwa kifaa kikuu tena baada tu ya kusakinisha **CBB** upya.

## Bado umekwama

Fungua [suala kwenye GitHub](https://github.com/HunterEwok/cbb/issues) na ujumuishe:

- Matokeo ya `CBB_DEBUG=1 cbb status` (na `cbb global` kwa matatizo ya kusawazisha kupitia intaneti)
- Mistari husika kutoka kwenye kumbukumbu ya huduma au programu
- Mifumo ya uendeshaji na matoleo ya Connect Beyond Borders yanayohusika

Ondoa maandishi yoyote uliyonakili, anwani binafsi, au majina ya vifaa usiyotaka kushiriki. Ripoti udhaifu wa usalama kwa faragha kwa kufuata [SECURITY.md](../../SECURITY.md).
