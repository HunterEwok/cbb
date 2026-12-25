<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 37fe4011aceb -->
# Kifaa kikipotea au kuibwa

Kwa yeyote ambaye simu, kompyuta, au kifaa kingine cha kikundi chake kimepotea au kuibwa. Kwenye ukurasa huu, unaondoa kifaa kilichopotea, unagandisha kompyuta ya msimamizi iliyoibwa, unahamishia kikundi kwenye kifaa kikuu kipya ikiwa kifaa chako kikuu kimepotea, na unazima vipengele vya mbali kwenye vifaa vyako vilivyobaki.

Ondoa kifaa kilichopotea mara tu unapogundua hakipo. Vifaa vyako vilivyobaki hukaa kwenye kikundi na kuendelea kusawazisha bila kuhitaji kuoanishwa tena.

## 1. Ondoa kifaa kilichopotea

Kuondoa kifaa husambaza rekodi ya uondoaji iliyotiwa sahihi ili kila kifaa kingine kikatae miunganisho kutoka kwake na kiache kufunga nakala kwa ajili yake. **Kifaa kikuu** (kinachoitwa *root* kwenye zana za mstari wa amri) au msimamizi yeyote anaweza kuondoa kifaa kingine chochote, hata msimamizi; hakuna anayeweza kuondoa kifaa kikuu. Haki za msimamizi zilizotolewa kabla ya toleo 0.7 haziondoi wala haziyeyushi wasimamizi: fanya hivyo kwenye kifaa kikuu.

- **Kwenye simu (kifaa kikuu au msimamizi):**
  1. Fungua **CBB** na uguse kifaa kilichopotea kwenye **Mwanzo**.
  2. Gusa **Ondoa** na uthibitishe kwa uso wako, alama ya kidole, nambari ya siri, au (kwenye kifaa kikuu chenye Aurora OS 5) PIN yako ya msimamizi.
- **Kwenye kompyuta (kifaa kikuu au msimamizi, terminal):**

  ```sh
  sudo cbb remove NAME
  ```

  Badilisha `NAME` kwa jina la kifaa au kitambulisho cha kifaa kutoka `cbb status` (acha `sudo` kwenye terminal ya msimamizi wa mfumo kwenye Windows). Vifaa kadhaa vikipotea, vitaje vyote katika amri hii moja.
- **Kwenye programu ya Mac au programu ya trei (kifaa kikuu au msimamizi):** Fungua paneli ya maelezo ya kifaa kilichopotea, bofya **Ondoa**, na uthibitishe.

Uondoaji hufanya kazi mara moja, hata kama hakuna kifaa kingine kilichowashwa.

**Matokeo:** Kila kifaa kilichounganishwa hukikataa kifaa kilichoondolewa mara moja, na vifaa vilivyo nje ya mtandao hukikataa mara tu vinapounganishwa tena. Kifaa kilichoondolewa kinaweza kujiunga tena kwa kuoanishwa upya kama kifaa kipya pekee.

## 2. Kama kilikuwa kifaa kikuu: hamisha kikundi

**Kifaa kikuu** hushikilia ufunguo mkuu wa kikundi. Ikiwa kifaa kikuu kimepotea au kimeharibika, hamisha kikundi kwenda kifaa kingine kwa kutumia **ufunguo wa urejeshaji** wa kikundi chako — karatasi ya urejeshaji iliyochapishwa au YubiKey uliyohifadhi ulipounda kikundi. Kifaa ambacho hakipo kwenye kikundi chochote, kama simu mpya, kinaweza pia kuchukua kikundi: kwa hilo, simu au kompyuta ya kikundi lazima iwe imewashwa kwenye mtandao uleule wa karibu.

Uhamisho hukipa kikundi ufunguo mpya wa urejeshaji: uuhifadhi mahali salama. Haribu uliotumika mara tu CBB inapotaja kifaa kilicho na nakala mpya ya kikundi: hadi hapo bado unaweza kuhamisha kikundi, na atakayeupata anaweza kutenda kama kifaa chako kikuu. Kwenye kompyuta `sudo cbb recovery -destroy` hufanya hivyo: hufuta ufunguo kwenye YubiKey, au huuliza kama karatasi imeharibiwa.

Baada ya uhamisho, angalia orodha ya vifaa. Ikiwa ina kifaa ulichokiondoa awali, kiondoe tena.

Ikiwa kifaa kikuu kipya pia kitapotea, kabla CBB haijataja kifaa chenye nakala mpya ya kikundi, unahitaji funguo zote mbili za urejeshaji: ule uliohamisha nao kikundi, na ule uliopewa na uhamisho huo. Tumia kifaa kilichokuwa kimezimwa au mahali pengine wakati wa uhamisho huo, au kipya; `cbb recovery` huomba ufunguo wa pili. Vifaa vilivyoongezwa na kifaa kikuu kilichopotea lazima viongezwe tena.

Ili kuona ni simu na kompyuta zipi zina nakala mpya zaidi ya kikundi, inayohitajika kwa uhamisho, endesha `cbb group-copy` kwenye kifaa kikuu ikiwa ni kompyuta.

Hakuna anayeweza kuhamisha kikundi bila ufunguo wa urejeshaji, hata msimamizi. Ikiwa huna ufunguo wa urejeshaji, huwezi kuhamisha kikundi: ondoka kwenye kikundi cha zamani kwenye kila kifaa kilichobaki (`sudo cbb leave` au **Ondoka kwenye kikundi** kwenye programu), unda kikundi kipya, na uoanishe vifaa vyako tena.

### Hamishia kikundi kwenye simu iliyo kwenye kikundi

1. Kwenye simu nyingine ambayo tayari iko kwenye kikundi chako, fungua **CBB** na uende **Mipangilio > Hamishia kikundi kwenye simu hii**.
2. Toa ufunguo wa urejeshaji:
   - **Karatasi ya urejeshaji:** Changanua msimbo wa QR ulio kwenye karatasi au andika maandishi yake.
   - **YubiKey:** Shikilia YubiKey kwenye simu (NFC) au ichomeke kwenye mlango wa USB-C (kwenye Aurora OS, USB-C pekee), weka PIN yake, na uguse YubiKey unapoombwa.
3. Kagua orodha ya vifaa vilivyo kwenye kikundi na uondoe alama kwenye kifaa kikuu kilichopotea (na kifaa kingine chochote unachotaka kukitoa).
4. Gusa **Fanya simu hii kuwa kifaa kikuu** na uthibitishe kwa uso wako, alama ya kidole, nambari ya siri, au (kwenye Aurora OS) PIN yako ya msimamizi.

**Matokeo:** Simu hii inakuwa kifaa kikuu cha kikundi mara moja ikiwa na ufunguo mkuu mpya. Kila kifaa chenye alama kinabaki kwenye kikundi na kufuata kifaa kikuu kipya mara tu kinapounganishwa; kila kifaa kisicho na alama kinatolewa na kukataliwa na kikundi.

### Hamishia kikundi kwenye kompyuta

1. Kwenye kompyuta nyingine, iliyo kwenye kikundi chako au isiyo kwenye kikundi chochote, fungua terminal (kama msimamizi wa mfumo kwenye Windows) na uendeshe:
   - **Kwa karatasi ya urejeshaji:**

     ```sh
     sudo cbb recovery -leave LOST-DEVICE
     ```

   - **Kwa YubiKey** (inahitaji `pcscd` kwenye Linux na FreeBSD):

     ```sh
     sudo cbb recovery -yubikey -leave LOST-DEVICE
     ```

   Rudia `-leave NAME` kwa kila kifaa unachotaka kukitoa.
2. Ikiwa kompyuta haina chipu ya usalama, `cbb` huuliza kama ufunguo mkuu wa kikundi unaweza kukaa kwenye faili. Anayenakili faili hiyo anaweza kutenda kama kifaa chako kikuu, kwa hiyo kubali tu kwenye kompyuta unayoiamini.
3. Andika ufunguo wa urejeshaji kutoka kwenye karatasi, au weka PIN ya YubiKey na uiguse inapomweka.
4. Kagua nani anabaki na nani anaondoka, kisha uthibitishe. Orodha huonyesha kifaa kikuu cha awali.
5. Chapisha au andika ufunguo mpya wa urejeshaji, na uthibitishe kwamba umeuhifadhi. Kwa `-yubikey` ufunguo mpya huwekwa kwenye YubiKey badala ya karatasi.

**Matokeo:** Kompyuta ndiyo kifaa kikuu kipya cha kikundi. Kila kifaa kilichoorodheshwa hubaki na kukifuata mara tu kinapounganishwa, na kila kifaa kilichotolewa hukataliwa. Hakuna kinachobadilika hadi hatua ya mwisho, kwa hiyo unaweza kusimama wakati wowote.

## 3. Zima vipengele vya mbali ikihitajika

Kuondoa kifaa kilichopotea hukizuia kutenda katika kikundi chako. Ikiwa huwezi kukiondoa mara moja, au unataka kufunga vifaa vyako vilivyobaki mara moja, msimamizi yeyote anaweza kuzima vipengele hivi kutoka kifaa kingine:

| Kipengele | Amri kwenye kompyuta ya msimamizi | Kwenye programu ya simu ya msimamizi |
|---|---|---|
| [Kubandika kwa mbali](remote-paste.md) | `sudo cbb paste-receive off -on DEVICE` (au `-all`) | Fungua ukurasa wa kifaa na uzime kubandika kwa mbali |
| [Vitendo vya haraka](quick-actions.md) | `sudo cbb action off -on DEVICE` (au `-all`) | Fungua ukurasa wa kifaa na uguse **Zima vyote** |
| [Sawazisha kupitia intaneti](over-the-internet.md) | `sudo cbb global off -on DEVICE` | Fungua ukurasa wa kifaa na uzime kusawazisha kupitia intaneti |

**Matokeo:** Vifaa vilivyoathirika huzima vipengele hivyo mara moja. Ni mtumiaji wa kila kifaa pekee anayeweza kuviwasha tena kwenye kifaa chenyewe.

## Mwizi anaweza kufikia nini

Kile ambacho mtu aliyeiba kifaa chako anaweza kupata kinategemea mahali kifaa hicho kinahifadhi funguo zake (tazama [Funguo na uthibitisho](keys.md)):

- **Funguo kwenye maunzi** (simu zenye chipu ya usalama, Mac zenye Apple silicon au chipu ya T2, na kompyuta za Linux au Windows zenye TPM 2.0): Funguo haziwezi kunakiliwa kutoka kwenye kifaa. Kwenye simu, ufunguo mkuu hutia sahihi baada ya uso wako, alama ya kidole, nambari ya siri, au (kwenye Aurora OS 5) PIN yako ya msimamizi pekee.
- **Funguo kwenye faili** (Mac za Intel bila chipu ya T2, kompyuta za Linux na Windows bila TPM, FreeBSD, vifaa vidogo, simu za Aurora OS 4 na Sailfish OS, na usakinishaji wa Linux bila root): Yeyote anayeweza kusoma diski anaweza kunakili faili za funguo na kujifanya kifaa hicho hadi utakapokiondoa. Acha usimbaji kamili wa diski ukiwa umewashwa (FileVault, BitLocker, au LUKS).

Connect Beyond Borders haihifadhi historia ya ubao wa kunakili. Nakala za kawaida huisha muda wake baada ya muda wa nakala wa kikundi (dakika 5 kwa chaguo-msingi), na siri hubaki kwenye kumbukumbu pekee na kuisha muda baada ya sekunde 60 kwa chaguo-msingi.
