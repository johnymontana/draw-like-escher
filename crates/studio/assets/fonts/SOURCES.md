# Font sources

The studio's three typefaces, chosen in ADR-visual-system (accepted for the daylight look). Downloaded on 2026-12-03 for the identity preview and adopted unchanged by I-visual-identity. The studio compiles them into its executable (`crates/studio/src/theme.rs`, `BUNDLED_FONTS`), so they load with no network and no system fonts. All three families are published under the SIL Open Font License 1.1; each licence file sits beside its fonts, and `packaging/assemble.py` installs every `*-OFL.txt` here into the package's `licenses` folder.

| Use | Family |
| --- | --- |
| Lesson, plate and window titles | Newsreader 72pt |
| Instructions, body text and controls | Atkinson Hyperlegible |
| Keycaps, timers and dates only | IBM Plex Mono |

| Family | Files | Source | Licence file |
| --- | --- | --- | --- |
| Newsreader (72pt optical size, the display cut) | `Newsreader72pt-Regular.ttf`, `Newsreader72pt-Medium.ttf` | Production Type's repository, commit `cfcb4f7af0e52c25e8df2a2431814c8e5fe2e155`: https://github.com/productiontype/Newsreader/tree/cfcb4f7af0e52c25e8df2a2431814c8e5fe2e155/fonts/static/ttf | `Newsreader-OFL.txt` (from the repository's `OFL.txt`; Copyright 2020 The Newsreader Project Authors) |
| Atkinson Hyperlegible | `AtkinsonHyperlegible-Regular.ttf`, `-Bold.ttf`, `-Italic.ttf` | The Braille Institute's upstream repository at Google Fonts, commit `1cb311624b2ddf88e9e37873999d165a8cd28b46`: https://github.com/googlefonts/atkinson-hyperlegible/tree/1cb311624b2ddf88e9e37873999d165a8cd28b46/fonts/ttf | `AtkinsonHyperlegible-OFL.txt` (from the repository's `OFL.txt`; Copyright 2020 Braille Institute of America, Inc.) |
| IBM Plex Mono | `IBMPlexMono-Regular.ttf`, `IBMPlexMono-Medium.ttf` | IBM's release `@ibm/plex-mono@2.5.0` (published 2026-06-11): https://github.com/IBM/plex/releases/tag/%40ibm/plex-mono%402.5.0, asset `ibm-plex-mono.zip`, folder `fonts/complete/ttf` | `IBMPlexMono-OFL.txt` (the release's `LICENSE.txt`; Copyright 2017 IBM Corp., Reserved Font Name "Plex") |

The proposal names "Newsreader Display". The publisher ships no family by that name: its static display cut is the 72pt optical size, whose family name is `Newsreader 72pt`.

SHA-256:

```
fda3ed5d7dc98387a94eed6a9f1384c9d5929ff1ad6d4851e223ffe119fe95c0  Newsreader72pt-Regular.ttf
47c65bcb8b25f1521feb5e3c9ac26cc2bab26853cc9098d5a762d21fd826e254  Newsreader72pt-Medium.ttf
fdfad38143ec470553cae82a1e45320bdd1b9ec70415d37bd0171051d8a4ded8  Newsreader-OFL.txt
7fb917c89019896d0b52ee84b7cbb3304c18cb90b19a62f5e32712bd23e97669  AtkinsonHyperlegible-Regular.ttf
5a3b0c8cc8ca545155150b4512a1fa248298df121c50d6557e651e61fbdab92f  AtkinsonHyperlegible-Bold.ttf
021beda4d3c6edfc78872e436d74009f9a1bcb294331908fe5747c61d3dcc514  AtkinsonHyperlegible-Italic.ttf
f32d22b3908fcad2c86a74000614ec22e6a7f66ea7e867e616026a27aebdc143  AtkinsonHyperlegible-OFL.txt
7c6fbddca4b700be918f5f6183d9bd4464fa427fe435f0b480d77fe2bb8c5a43  IBMPlexMono-Regular.ttf
98fbd727aae340b236955879dabed4d991aac9e8e90b3b2a67ce4a59221cc97c  IBMPlexMono-Medium.ttf
7e6b2818edbd8f6a01ae80641cc8f16a51080d08fb4e532be3a0b6f74adb07da  IBMPlexMono-OFL.txt
```
