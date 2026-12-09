# Browser storage performance

On December 9, 2026, the Relate 1.6 OPFS candidate at `0e34fa1` passed the 250 ms p95 budget for listing, searching and acknowledging a paper drawing on both 300-page fixtures. The slowest of these measurements was 27 ms. Opening a private sketchbook from a cold browser took longer than on the IndexedDB release. The public mug lesson displayed its instruction and materials while the server was still withholding the WASM response.

## Interactive measurements

Values are median / p95 in milliseconds. Each warm row uses 30 distinct operations. Cold values use five separate Chromium starts per adapter, metric and fixture. The first private read includes module import, worker startup, database reopen and the first setting read. Public lesson time runs from navigation start to the first animation frame with the authored drawing prompt.

| Operation | Mixed IndexedDB | Mixed OPFS | Photo-heavy IndexedDB | Photo-heavy OPFS |
| --- | ---: | ---: | ---: | ---: |
| List 300 pages | 1.7 / 2.6 | 5.0 / 9.6 | 1.6 / 2.8 | 3.8 / 7.4 |
| List and find by caption, paper page or lesson | 1.7 / 2.6 | 4.9 / 9.0 | 1.5 / 3.2 | 4.0 / 6.9 |
| Acknowledge a paper save | 0.2 / 0.3 | 10.8 / 15.1 | 0.2 / 0.7 | 9.6 / 27.0 |
| Cold public lesson | 87.9 / 91.3 | 56.5 / 62.2 | 68.7 / 72.7 | 59.5 / 70.0 |
| Cold first private read | 29.5 / 58.5 | 287.7 / 310.6 | 17.6 / 38.4 | 339.4 / 438.0 |

The longest animation-frame gap during the warm operations was 16.8 ms on OPFS for both fixtures. The budget is the greater of 250 ms and 1.5 times the baseline p95 for each of the first three rows. The benchmark includes storage reads and the text filter. It excludes thumbnail decoding, layout of results and disk operating system cache eviction. The local HTTP server disabled response caching and service workers in both runs.

## Migration, restoration and storage use

| Observed operation | Mixed IndexedDB | Mixed OPFS | Photo-heavy IndexedDB | Photo-heavy OPFS |
| --- | ---: | ---: | ---: | ---: |
| Migrate existing book and open | — | 1.390 s | — | 1.993 s |
| Export 330 completed pages | 0.004 s | 0.009 s | 0.588 s | 0.613 s |
| Inspect and restore the export | 0.018 s | 1.253 s | 0.220 s | 1.330 s |
| Peak disk across warm operations and restore | 1.13 MiB | 1.93 MiB | 25.27 MiB | 50.11 MiB |
| Peak whole-browser proportional resident memory across warm operations and restore | 339 MiB | 417 MiB | 469 MiB | 592 MiB |

The mixed library occupied 0.50 MiB before migration and peaked at 1.13 MiB during migration. The photo-heavy library went from 24.54 MiB to a 49.26 MiB migration peak including both stores. Peak Chromium process-tree proportional memory during the migrations was 400 and 343 MiB, respectively. Disk measurements sum allocated blocks from Chromium's IndexedDB, File System and WebStorage directories. Memory and disk are sampled roughly every 150 ms, so shorter spikes may exceed the observed peaks.

A further 134,217,727-byte synthetic PNG on the 330-page photo-heavy library saved and reread with matching SHA-256 in 1.376 s. Observed peak origin disk space was 178.1 MiB and browser process-tree proportional memory reached 1.29 GiB. That memory demand is material for phones and remains part of physical-device qualification. The local uncompressed HTTP response body and decoded WASM binary were both 9,506,040 bytes. The gzip equivalent was 3,430,501 bytes; a production CDN can negotiate a different encoding.

## Reproduction

The runner used Chromium 158.0.8127.107 and ChromeDriver on x86-64 Omarchy Linux 7.2.15, an AMD Ryzen AI 9 HX 370 with 24 logical CPUs and 23 GiB RAM. The normal released v2 adapter and public modules come from `299955a5d2036bd3bfe297f61e62dcf90c35c05c` in Git. The shared teaching pack and benchmark probes come from the current checkout. Each adapter receives a byte-identical copy of a closed disposable profile at the same localhost origin. Benchmark operations use the public sketchbook API against actual browser storage.

The frozen mixed fixture has 300 sheets, two linked to one shared original, an unfinished photo draft, rehearsal, history and settings. The photo-heavy fixture has 300 sheets with 48 distinct synthetic 512 KiB PNGs. Both benchmarks search and list before adding 30 new paper sheets. The mixed fixture's draft is explicitly discarded before testing full export and restore.

Build the website with its locked dependencies and run the following on Linux with Chromium, ChromeDriver and full Git history. Set `STUDIO_TEST_PROFILE_ROOT` to a disk-backed temporary directory with space for multiple disposable profile copies. The script writes JSON when requested and exits unsuccessfully on an interactive budget miss.

```sh
npm --prefix web ci
node web/build.mjs
python web/tests/storage/scale-browser.py --output /tmp/studio-scale-results.json
```
