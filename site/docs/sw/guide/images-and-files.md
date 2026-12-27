<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 6c2928837595 -->
# Picha, faili na maandishi yenye muundo

Kwa yeyote anayenakili zaidi ya maandishi matupu. Kwenye ukurasa huu, unajifunza nini huenda kwa vifaa vyako vyote, jinsi ya kutuma faili kwa kimojawapo, zinakotua, na jinsi ya kubadilisha mipaka ya ukubwa.

Maandishi unayonakili huenda kwa vifaa vyako vyote, yakiwa na muundo wake. Picha au faili huenda kwa kifaa unachokitumia pekee: maudhui makubwa hayasafiri kwenda kwenye vifaa visivyoyahitaji. Kila kitu kimesimbwa mwisho hadi mwisho ([Jinsi inavyofanya kazi](how-it-works.md#what-happens-when-you-copy)).

## Nini kinakwenda wapi

| Maudhui | Kompyuta zenye eneo-kazi | Simu | Kompyuta na vifaa vidogo visivyo na eneo-kazi |
|---|---|---|---|
| **Maandishi yenye muundo** (HTML kutoka kivinjari au programu ya ofisi) | Hubandikwa yakiwa na muundo (hadi MiB 1 ya HTML) | Hubandikwa kama maandishi matupu | Maandishi matupu |
| **Picha au faili unazonakili** | Hubaki kwenye kifaa ulipozinakili | Hubaki kwenye simu | Hubaki kwenye kifaa |
| **Faili unazotuma kwa kifaa** | Huhifadhiwa katika folda `CBB` ndani ya folda yako ya vipakuliwa | Simu bado haipokei wala haitumi faili | Husubiri hadi uendeshe `cbb paste -o DIR` |
| **Faili unazobandika kwenye kifaa** (`cbb paste -on DEVICE FILE`) | Hubandikwa kwenye programu yenye kiangazio | Hazipokelewi | Hazipokelewi |

Kukata faili kwenye kidhibiti faili huchukuliwa kama kunakili: Connect Beyond Borders kamwe haifuti faili asili kwenye kifaa chochote. Wakati ubao wa kunakili wa eneo-kazi una maandishi na picha pamoja bila uteuzi tofauti wa faili, maandishi huenda kwenye kikundi chako.

## Tuma na uhifadhi kutoka kwenye simu

Simu hutuma maandishi: chagua **Shiriki > Connect Beyond Borders** katika programu nyingine. Bado haitumi faili kwa kifaa wala haizipokei.

## Tuma na uhifadhi kutoka kwenye mstari wa amri

Endesha amri hizi kwenye kompyuta yoyote au kifaa kidogo bila `sudo`. Vifaa vyote viwili lazima viwe vimeunganishwa, kwenye mtandao mmoja au kupitia [seva yako mwenyewe](over-the-internet.md#a-server-of-your-own): `cbb.tools` haipitishi faili.

1. **Tuma faili na folda kwa kifaa:**

   ```sh
   cbb send -on DEVICE photo.jpg notes/
   ```

   **Matokeo:** Amri huchapisha `Delivered to DEVICE.` mara tu kifaa kinapokuwa nazo zote, au sababu ya kutofika. Muunganisho ukikatika kwa muda mfupi, uhamishaji huendelea pale uliposimama.

2. **Zihifadhi kwenye kifaa kisicho na eneo-kazi:**

   ```sh
   cbb paste -o ~/Downloads
   ```

   **Matokeo:** `cbb` huandika faili ambazo vifaa vingine vilituma hapa, au zisipokuwepo picha au faili za ubao wa kunakili wa kompyuta hii, kwa majina yake (au `image.png`, `image.jpg`, `image.gif`, au `clipboard.html` kwa data ya ubao wa kunakili), na kuchapisha kila njia ya ngazi ya juu iliyoiunda. Kamwe haiandiki juu ya faili zilizopo na haifanyi chochote kitekelezeke.

3. **Tuma maandishi yenye muundo kwa kikundi:**

   ```sh
   cbb copy -type html -text "Hello" hello.html
   ```

## Badilisha mipaka ya ukubwa

Kifaa kinachopokea faili ndicho huamua: MiB 100 kwa mara moja kwa chaguo-msingi, kuanzia MiB 1 hadi GiB 1.

```sh
cbb config
```

Hii inaonyesha mpaka huo. Ili kuubadilisha, kwa mfano hadi MiB 250:

```sh
cbb config max-copy 250MiB
```

**Matokeo:** Kifaa hutumia mpaka mpya mara moja. Yeyote anayetuma zaidi huarifiwa kuwa faili ni kubwa mno kwa kifaa hiki.

Kwa mipaka yote ya ukubwa na sehemu za nakala (ikiwa ni pamoja na mpaka wa faili 10,000 kwa mara moja), tazama [Mipaka na muda](../reference/limits.md#copies).

## Usalama

- **Hifadhi ya muda ya faragha:** Kwenye kompyuta zenye eneo-kazi, wakala wa ubao wa kunakili hufungua faili zilizopokelewa kwenye folda ya faragha ndani ya akiba ya mtumiaji wako (`~/.cache/cbb/received` kwenye Linux na FreeBSD, `~/Library/Caches/cbb/received` kwenye macOS, `%LocalAppData%\cbb\received` kwenye Windows) inayosomeka na mtumiaji wako pekee, na kufuta folda za nakala za zamani dakika 10 baada ya nakala mpya kufika.
- **Maonyo ya upakuaji:** Faili zilizopokelewa haziwekwi kamwe alama ya kutekelezeka. macOS huongeza sifa ya `com.apple.quarantine` na Windows huongeza Mark of the Web (`Zone.Identifier`) ili mfumo wa uendeshaji uonye kabla ya kufungua programu iliyopokelewa.
- **Majina salama ya faili:** Connect Beyond Borders husafisha majina ya faili kati ya mifumo ya uendeshaji na kuruka viungo vya ishara (symbolic links) na faili maalum ndani ya folda zilizonakiliwa.
- **Maandishi yaliyofichwa:** Muundo hausomwi kamwe kwa nywila au maandishi mengine yaliyofichwa; husafiri kama maandishi matupu pekee.
- **Akiba ya huduma:** Huduma ya chinichini huhifadhi faili zilizo njiani zikiwa zimesimbwa katika saraka yake ya hali, chini ya ufunguo ulio kwenye kumbukumbu pekee. Huziondoa mara zinapohifadhiwa, na kila inapoanzishwa upya.
