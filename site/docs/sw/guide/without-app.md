<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 676a3ad7ea4b -->
# Bila programu

Kwa yeyote anayetaka kuunda na kusimamia kikundi cha Connect Beyond Borders kwa kutumia kompyuta pekee, bila programu ya simu. Kwenye ukurasa huu, unaunda kikundi kwenye kompyuta moja, unaongeza kompyuta zaidi kwenye mtandao wako wa karibu, na unaweka msimamizi wa pili.

![Kompyuta ya Linux inashikilia kikundi na kuongeza Mac na Windows kwa tarakimu nane](../images/without-app.svg)

Kompyuta inayounda kikundi inakuwa **kifaa kikuu** chake (kinachoitwa *root* katika zana za mstari wa amri na michoro). [Usakinishaji wa Linux bila root](install.md#without-sudo-rootless) hauwezi kamwe kuwa kifaa kikuu wala msimamizi, na kontena ya Docker inahitaji `CBB_KEYS_IN_FILE=yes` katika mazingira yake kabla ya kushikilia funguo za kikundi.

## 1. Unda kikundi kwenye kompyuta

Chagua kompyuta inayowashwa mara kwa mara (Linux, macOS, Windows, au FreeBSD) na [usakinishe Connect Beyond Borders](install.md).

1. Endesha kwenye kompyuta hiyo (acha `sudo` kwenye terminal ya msimamizi wa mfumo kwenye Windows, au bofya **Unda kikundi** katika programu ya Mac au programu ya trei):

   ```sh
   sudo cbb new
   ```

2. Hifadhi **karatasi ya urejeshaji** inayoonyeshwa kwenye skrini—mistari minne ya herufi na tarakimu pamoja na msimbo wa QR. Ichapishe au uiandike na uihifadhi mahali tofauti na vifaa vyako.

**Matokeo:** Kompyuta hii inakuwa kifaa kikuu cha kikundi. Kwenye Mac yenye Apple silicon au chipu ya T2, au kompyuta ya Linux au Windows yenye TPM 2.0, funguo zake hukaa kwenye maunzi ya usalama; vinginevyo hukaa kwenye faili zilizolindwa ambazo `cbb new` huonya kuzihusu (tazama [Funguo na uthibitisho](keys.md)). Hakuna kinachohifadhi nakala ya karatasi ya urejeshaji—ndiyo njia pekee ya kuhamisha kikundi ikiwa kompyuta hii itapotea.

## 2. Ongeza kompyuta kwenye mtandao wa karibu

Sakinisha Connect Beyond Borders kwenye kila kompyuta ya ziada kwenye mtandao mmoja wa karibu, kisha uiongeze:

1. Kwenye kompyuta mpya, onyesha tarakimu zake:
   - **Terminal:** Endesha `sudo cbb pair` (acha `sudo` kwenye terminal ya msimamizi wa mfumo kwenye Windows).
   - **Programu ya kompyuta:** Fungua **CBB** na uchague **Jiunge na kikundi**.

   **Matokeo:** Kompyuta mpya inaonyesha msimbo wa QR na tarakimu nane, ambazo ni halali kwa dakika 5.

2. Kwenye kifaa kikuu, ziandike:
   - **Terminal:** Endesha `sudo cbb pair` na uandike tarakimu nane.
   - **Programu ya kompyuta:** Bofya **+**, chagua **Ongeza kifaa** na uandike tarakimu nane.

3. Kifaa kikuu kinauliza kuhusu kompyuta mpya kwa jina lake. Ithibitishe.

Ikiwa tarakimu hazikuwa sahihi, kompyuta zote mbili zinasema hivyo. Onyesha mpya kwenye kompyuta mpya (Enter kwenye terminal, **Onyesha tarakimu mpya** kwenye programu ya kompyuta) na uziandike.

**Matokeo:** Kompyuta zote mbili zinathibitisha kujiunga, na mbao zako za kunakili husawazisha kiotomatiki. Nakili maandishi kwenye kompyuta moja na uyabandike kwenye nyingine ili kuhakikisha (tazama [Kuanza haraka: nakili kwenye kimoja, bandika kwenye kingine](quickstart.md#4-copy-on-one-paste-on-another)).

## 3. Ongeza msimamizi wa pili na uhifadhi karatasi yako ya urejeshaji salama

Pandisha cheo kompyuta ya pili kuwa **msimamizi** ili bado uweze kuongeza na kuondoa vifaa wakati kifaa kikuu kiko nje ya mtandao. Kumbuka kwamba kompyuta inaweza kupandishwa cheo kuwa msimamizi ikiwa tu ilioanishwa moja kwa moja na kifaa kikuu.

1. Tafuta jina la kompyuta au kitambulisho cha kifaa kwa `cbb status`.
2. Kwenye kifaa kikuu, pandisha cheo kompyuta hiyo:

   ```sh
   sudo cbb admin NAME
   ```

   Ni kompyuta tu ambayo funguo zake ziko kwenye TPM 2.0 au Secure Enclave inayoweza kuwa msimamizi; ile ambayo funguo zake ziko kwenye faili bado inaweza kuwa kitovu ([Funguo na uthibitisho](keys.md#admins-and-attestation)).

**Matokeo:** `cbb status` inaorodhesha kompyuta ya pili kama msimamizi, nayo inaweza kuendesha `sudo cbb pair` na `sudo cbb remove NAME` kwa wanachama wa kawaida.

Ikiwa kifaa kikuu kitawahi kupotea au kuharibika, hamishia kikundi kwenye kompyuta nyingine ya kikundi kwa kutumia karatasi yako ya urejeshaji:

```sh
sudo cbb recovery -leave LOST-DEVICE
```

Kisha andika ufunguo wa urejeshaji kutoka kwenye karatasi unapoulizwa (au pitisha `-yubikey` ikiwa uliufunga kwenye YubiKey). Tazama [Kifaa kikipotea au kuibiwa](lost-device.md) kwa utaratibu kamili.

## Kujiunga kutoka mtandao mwingine

[Mwaliko kupitia kitovu](over-the-internet.md#a-computer-that-is-not-on-the-local-network-an-invitation) huongeza kompyuta ambayo haiko kwenye mtandao wa karibu. Toleo linalofuata 0.6.3 [bado haliwezi kufanya hivyo](../bus-joining.md#not-built): kwa toleo hilo, ongeza kompyuta ikiwa kwenye mtandao wa karibu.
