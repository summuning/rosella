# Rosella benchmarks

[Overview](#tested-versions-and-results) · [Speed](#javascript-speed) · [Edits](#edits-and-batches) · [Accuracy](#accuracy-against-shiki) · [Download](#download-size) · [Startup](#startup-time) · [Memory](#memory) · [Method](#test-details)

## Tested versions and results

Rosella finished the 276-file batch fastest and had the highest agreement with Shiki on new repositories. Highlights won on batch HTML output and live edits.

| Package | Tested version | Output | 276 files (ms) | Shiki agreement | Brotli (kB) |
| --- | --- | --- | ---: | ---: | ---: |
| `rosella` | [`b68811e`](https://github.com/summuning/rosella/commit/b68811e71e0262f0afe1177c4406dc10dc598d66) | Spans | 15.62 | 94.62% | 25.04 |
| `@pierre/highlights` | 0.7.0 | Tokens | 26.70 | 86.42% | 209.06 |
| `sugar-high` | 2.9.1 | HTML | 116.19 | 77.16% | 11.45 |
| `prismjs` | 1.30.0 | HTML | 267.95 | 86.27% | 6.74 |
| `highlight.js` | 11.13.0 | HTML | 340.04 | 76.55% | 12.77 |
| `gpu-lexer` | 0.0.7 | Spans | 513.07 | 91.82% | 25.22 |
| `@wooorm/starry-night` | 3.12.0 | Tree | 3455.53 | 69.99% | 164.22 |
| `shiki` | 4.8.3 | Tokens | 7708.15 | Reference | 220.16 |

The table sorts libraries by total time using the output shown. We tested Rosella’s branch build with snapshots on by default. The other versions were npm’s latest releases on 29 December 2026.

When both libraries returned HTML for the batch, Highlights took 20.35 ms and Rosella took 22.89 ms. The [four-language Highlights build](#download-size) was 35.10 kB. We used the 190-language build for speed tests and measured startup for both builds.

## JavaScript speed

We switched between two files at each size. Times are median milliseconds per call over 11 rounds after warmup. Lower is faster. “Off” means `incremental: false`.

| Library | Output | 1 KiB | 10 KiB | 100 KiB | 1 MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella (default) | Spans | 0.0074 | 0.0572 | 0.6212 | 7.380 |
| Rosella (off) | Spans | 0.0074 | 0.0541 | 0.6088 | 7.320 |
| gpu-lexer | Spans | 1.597 | 2.475 | 11.18 | 52.76 |
| Highlights | Tokens | 0.0063 | 0.0953 | 1.083 | 15.46 |
| Shiki | Tokens | 1.083 | 11.17 | 128.73 | 1752.80 |
| Starry Night | Tree | 0.8700 | 9.650 | 99.54 | 1446.41 |
| Rosella (default) | HTML | 0.0081 | 0.0906 | 0.9150 | 13.88 |
| Rosella (off) | HTML | 0.0082 | 0.0844 | 0.9250 | 12.38 |
| Highlights | HTML | 0.0041 | 0.0703 | 0.9025 | 11.96 |
| Prism | HTML | 0.0658 | 1.143 | 11.91 | 292.64 |
| Sugar High | HTML | 0.0367 | 0.3812 | 3.970 | 67.56 |
| Highlight.js | HTML | 0.1294 | 1.518 | 15.95 | 196.34 |

At 1 KiB, Highlights returned themed tokens faster than Rosella returned spans. Their timing ranges overlapped. Rosella returned spans faster at 10 KiB, 100 KiB and 1 MiB. The 100 KiB HTML times were close and their ranges overlapped.

Spans contain offsets and types. Tokens include source text. HTML includes markup and escaped text. Highlights used `codeToTokens` or `codeToHtml` with UTF-8 decoding inside the timer. No test includes rendering.

## Edits and batches

The batch column totals one pass over 276 distinct JavaScript, TypeScript, Python and Rust files. The other columns show median milliseconds per call on one JavaScript file.

| Library | Output | 276 files, total | Repeat 100 KiB | Edit 100 KiB |
| --- | --- | ---: | ---: | ---: |
| Rosella (default) | Spans | 15.62 | 0.0997 | 0.1725 |
| Rosella (off) | Spans | 15.95 | 0.4725 | 0.5550 |
| gpu-lexer | Spans | 513.07 | 14.47 | 13.86 |
| Highlights | Tokens | 26.70 | 0.9425 | 0.9900 |
| Shiki | Tokens | 7708.15 | 91.04 | 94.81 |
| Starry Night | Tree | 3455.53 | 57.12 | 58.42 |
| Rosella (default) | HTML | 22.89 | 0.2650 | 0.3275 |
| Rosella (off) | HTML | 23.18 | 0.6933 | 0.7425 |
| Highlights | HTML | 20.35 | 0.5967 | 0.6400 |
| Prism | HTML | 267.95 | 8.165 | 8.357 |
| Sugar High | HTML | 116.19 | 3.820 | 3.803 |
| Highlight.js | HTML | 340.04 | 13.22 | 13.98 |
| Highlights live | Line ranges | — | — | 0.0400 |

Highlights’ `LiveTokenizer.applyEdits` took 0.0400 ms per edit. It received the changed range and replacement text and updated its stored tokens synchronously. Rosella received the full edited text and returned every span in 0.1725 ms. Running Highlights’ `codeToTokens` on the entire edited file took 0.9900 ms.

We replayed all 22 one-character edits after timing. Every line’s text, colors and font styles matched a fresh Highlights parse. The live timing excludes reading back the full document. Highlights won the live edit test in all five Chrome launches. Median edit times ranged from 0.0325 to 0.0400 ms for Highlights live and 0.1725 to 0.2025 ms for Rosella. The table uses the first launch.

### When to turn off incremental highlighting

For editors, keep the default. For one-off files, call `await init({ incremental: false })` before parsing or highlighting to save 7 MiB of initial WASM memory. [The first call sets the mode](docs/api.md#initialization). Switching it off took slightly longer on the 276-file batch in this run.

<details>
<summary>Repeated JavaScript and timing ranges</summary>

These calls reuse the same input. Times are median milliseconds per call. Highlights also had a lower median than Rosella for repeated 1 KiB HTML.

| Library | Output | 1 KiB | 10 KiB | 100 KiB | 1 MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella (default) | Spans | 0.0029 | 0.0132 | 0.0997 | 3.755 |
| Rosella (off) | Spans | 0.0059 | 0.0513 | 0.4725 | 7.660 |
| gpu-lexer | Spans | 1.985 | 3.425 | 14.47 | 69.31 |
| Highlights | Tokens | 0.0061 | 0.0720 | 0.9425 | 16.86 |
| Shiki | Tokens | 0.6475 | 8.485 | 91.04 | 2108.45 |
| Starry Night | Tree | 0.5500 | 8.745 | 57.12 | 1617.07 |
| Rosella (default) | HTML | 0.0034 | 0.0300 | 0.2650 | 7.755 |
| Rosella (off) | HTML | 0.0066 | 0.0667 | 0.6933 | 11.88 |
| Highlights | HTML | 0.0032 | 0.0498 | 0.5967 | 13.88 |
| Prism | HTML | 0.0483 | 0.9750 | 8.165 | 189.33 |
| Sugar High | HTML | 0.0320 | 0.3267 | 3.820 | 71.37 |
| Highlight.js | HTML | 0.0994 | 1.455 | 13.22 | 212.79 |

Fastest and slowest rounds on 100 KiB of JavaScript follow. The Highlights edit columns here use full-file calls. Live edits ranged from 0.0275 to 0.0825 ms.

| 100 KiB, ms | Rosella spans | Highlights tokens | Rosella HTML | Highlights HTML |
| --- | ---: | ---: | ---: | ---: |
| Switch | 0.5913 to 0.6575 | 1.035 to 1.550 | 0.8900 to 0.9725 | 0.8750 to 0.9475 |
| Repeat | 0.0941 to 0.1212 | 0.8875 to 0.9750 | 0.2592 to 0.2725 | 0.5683 to 0.6133 |
| Edit | 0.1100 to 0.3475 | 0.8875 to 1.335 | 0.3025 to 0.5850 | 0.6100 to 0.7225 |

</details>

## Accuracy against Shiki

Each percentage measures agreement with Shiki 4.8.3 at token starts across nine classes. Both Rosella modes produced identical spans and HTML on all 4,883 inputs.

| Library | Validation | New repos | Minified JS | Readable | Golfed |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rosella (default) | 92.75% | 94.62% | 89.83% | 96.71% | 92.96% |
| Rosella (off) | 92.75% | 94.62% | 89.83% | 96.71% | 92.96% |
| gpu-lexer | 90.17% | 91.82% | 83.36% | 91.88% | 85.86% |
| Highlights | 86.88% | 86.42% | 83.44% | 83.41% | 75.73% |
| Prism | 83.86% | 86.27% | 83.54% | 89.35% | 85.50% |
| Sugar High | 77.01% | 77.16% | 78.50% | 73.24% | 68.91% |
| Highlight.js | 74.42% | 76.55% | 70.04% | 74.36% | 61.50% |
| Starry Night | 71.05% | 69.99% | 65.86% | 52.26% | 45.86% |

Highlights matched Shiki more often than Rosella on Go, HTML, JSON, Swift and TOML in the new-repository set. On validation it also won on C++, Go, HTML, Ruby, Swift and TOML. Rosella had higher overall agreement on both sets.

We kept the earlier shared sets fixed at 494 validation files in 27 languages and 2,637 files in 25 languages from new repositories. We also tested 407 minified JavaScript files. Across all 99 languages and formats, Rosella scored 92.24% on 1,330 validation files and 94.08% on 3,046 files from new repositories.

We regenerated both references. Moving from Shiki 4.4.3 to 4.8.3 changed 6,084 of 1,289,479 (0.47%) validation labels and 5,118 of 3,028,994 (0.17%) new-repository labels across the full sets. On the shared sets, Rosella’s agreement fell by 0.758 points on validation and 0.017 points on new repositories. In GraphQL alone, 3,954 token starts moved from string to comment. The minified and snippet labels were unchanged.

<details>
<summary>Code golf results</summary>

We tested ten pairs each in JavaScript, Python, TypeScript, Shell and Dockerfile. Readable and golfed scores weight languages by GitHub activity in Q1 2026. The last two columns count all 806 golfed tokens equally.

| Library | Readable | Golfed | Matches out of 806 | By token |
| --- | ---: | ---: | ---: | ---: |
| Rosella (default) | 96.71% | 92.96% | 754 | 93.55% |
| Rosella (off) | 96.71% | 92.96% | 754 | 93.55% |
| gpu-lexer | 91.88% | 85.86% | 708 | 87.84% |
| Highlights | 83.41% | 75.73% | 598 | 74.19% |
| Prism | 89.35% | 85.50% | 678 | 84.12% |
| Sugar High | 73.24% | 68.91% | 545 | 67.62% |
| Highlight.js | 74.36% | 61.50% | 491 | 60.92% |
| Starry Night | 52.26% | 45.86% | 359 | 44.54% |

</details>

## Download size

Decimal kB after Brotli quality 11. Both Rosella modes share one download. The standard SIMD fallback adds 9.58 kB, for 34.62 kB total. CSS is optional.

| Library | Brotli kB |
| --- | ---: |
| Prism | 6.74 |
| Sugar High | 11.45 |
| Highlight.js | 12.77 |
| Rosella | 25.04 |
| gpu-lexer | 25.22 |
| Highlights core | 35.10 |
| Starry Night | 164.22 |
| Highlights | 209.06 |
| Shiki | 220.16 |

The Highlights row includes 190 languages, the Pierre Dark theme and the three APIs tested. Keeping every export and theme costs 239.37 kB. The full npm archive is 2,287,152 bytes before unpacking. The four-language build uses `@pierre/highlights/core` with JavaScript, TypeScript, Python and Rust. JavaScript shares the TypeScript module.

Prism, Highlight.js, Starry Night and Shiki include the four benchmark languages. Starry Night includes Oniguruma.

## Startup time

Median milliseconds over 11 runs on localhost with caching disabled. Cold runs use a new Chrome process. Warm runs open a new page in the same process. First result includes import, initialization and highlighting 10 KiB of JavaScript. Browser launch is excluded.

| Library | Output | Cold import | Cold first result | Warm first result |
| --- | --- | ---: | ---: | ---: |
| Rosella (default) | Spans | 3.390 | 6.535 | 6.375 |
| Rosella (off) | Spans | 3.430 | 6.505 | 6.100 |
| gpu-lexer | Spans | 3.295 | 36.73 | 14.13 |
| Highlights | Tokens | 5.200 | 8.590 | 8.135 |
| Shiki | Tokens | 26.33 | 116.49 | 113.55 |
| Starry Night | Tree | 17.98 | 72.62 | 69.58 |
| Rosella (default) | HTML | 3.200 | 6.435 | 6.220 |
| Rosella (off) | HTML | 3.345 | 6.695 | 6.175 |
| Highlights | HTML | 4.885 | 7.950 | 7.490 |
| Prism | HTML | 4.645 | 8.995 | 8.750 |
| Sugar High | HTML | 4.600 | 7.010 | 6.370 |
| Highlight.js | HTML | 6.295 | 16.21 | 14.96 |
| Highlights core | Tokens | 4.980 | 7.185 | 6.590 |

## Memory

WebAssembly linear memory on Node.js 26.13.1, excluding the JavaScript heap. We measured each row in order.

| Rosella | After init, MiB | After 100 KiB JS | After 1 MiB JS |
| --- | ---: | ---: | ---: |
| Rosella (default) | 13.56 | 13.56 | 20.00 |
| Rosella (off) | 6.56 | 6.56 | 13.50 |

The snapshot uses 6.5 MiB. Turning it off also saves 0.5 MiB of initial scratch space. By default, Rosella can reuse up to 1 MiB of UTF-8 source and predictions for up to 524,288 tokens. Larger files still work. Previous input can remain in memory until you discard the module.

## Test details

- Tested 29 December 2026 on an Apple M1 Max with 10 CPU cores, 32 GPU cores and 64 GiB of memory, macOS 26.5.2 and Chrome 159.0.8154.113.
- Rosella used CPU SIMD. gpu-lexer used hardware WebGPU. Workers were disabled. Grammar libraries received language hints. We rotated the order and checked output outside the timer.
- The JavaScript tests pair Lodash 4.17.21 through 100 KiB and Three.js 0.97.0 at 1 MiB with Terser 5.51.4. We cut at line breaks. The 10 KiB pair contains 10,222 and 8,729 bytes.
- We scored up to 24,000 UTF-16 code units per file. The fixed mapping from Shiki scopes to nine classes uses gpu-lexer predictions. We refitted native token names to the most frequent matching class on the validation and new-repository sets, which can favor those libraries. For Highlights, a custom theme gave every token name a unique color. We checked all 65 observed names, including three absent from the previous mapping.
- We reviewed file and golf results during development. The minified test was added after training.
- Starry Night failed on two AWK files and one regular-expression file. They fall outside the shared sets.

Earlier benchmark data is available for [0.2.0](https://github.com/summuning/rosella/releases/download/v0.2.0/rosella-0.2.0-benchmarks.json) and [0.2.1](https://github.com/summuning/rosella/releases/download/v0.2.1/rosella-0.2.1-benchmarks.json).

[Guide](docs/guide.md) · [API](docs/api.md) · [Integrations](docs/integrations.md) · [How it works](docs/internals.md)
