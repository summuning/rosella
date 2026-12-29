# Rosella 0.2.0 benchmarks

Rosella 0.2.0 was 3.71× as fast as 0.1.0 on single edits and 1.27× as fast on unrelated files. It matched Shiki on 94.64% of token starts in the 2,637 files from new repositories shared across all libraries, up from 94.00%. The compressed module grew by 1.48 kB.

We ran Chrome 159.0.8154.113 on macOS 26.5.2 with an Apple M1 Max, 10 CPU cores, 32 GPU cores and 64 GB of unified memory. Rosella used WebAssembly Relaxed SIMD on one CPU thread. Chrome reported a hardware Apple Metal 3 WebGPU adapter for [gpu-lexer](https://gpu-lexer.vercel.app/).

[Timing samples and per-language counts](https://github.com/summuning/rosella/releases/download/v0.2.0/rosella-0.2.0-benchmarks.json) · [Accuracy](#accuracy-against-shiki) · [Code golf](#code-golf) · [Download and startup](#download-and-startup)

## What changed since 0.1.0

Rosella remembers the last input. It can reuse token boundaries and predictions across an edit, then rebuild the output spans. Switching files usually requires a full scan. We measured the two versions together on the main thread with workers disabled.

| Workload | Compared | Speedup | Range |
| --- | ---: | ---: | ---: |
| Same input | 11 inputs | 4.22× | 2.55× to 5.89× |
| One edit | 11 inputs | 3.71× | 1.97× to 5.40× |
| Five files in rotation | 4 sizes | 1.21× | 1.12× to 1.30× |
| 276 distinct files | 5 launches | 1.27× | 1.22× to 1.35× |

Each speedup divides the 0.1.0 time by the 0.2.0 time. The first three rows use the geometric mean across inputs. The last row uses the median of five paired runs. The range shows the smallest and largest ratio in each row.

## Highlighting time

Median milliseconds per call over 11 rounds. Lower is better. The 100 KiB columns use JavaScript. An edit changes or inserts one character. The last column totals a single pass over 276 different files, around 1.99 MB of JavaScript, TypeScript, Python and Rust.

| Library | Output | Repeat 100 KiB | Edit 100 KiB | 276 files |
| --- | --- | ---: | ---: | ---: |
| Rosella 0.2.0 | Spans | 0.1010 | 0.1125 | 16.64 |
| Rosella 0.1.0 | Spans | 0.5900 | 0.6075 | 19.51 |
| gpu-lexer | Spans | 14.14 | 10.99 | 471.01 |
| Highlights | Tokens | 0.9475 | 0.9500 | 27.79 |
| Shiki | Tokens | 97.62 | 97.63 | 9205.54 |
| Starry Night | Tree | 57.46 | 56.63 | 3384.09 |
| Rosella 0.2.0 | HTML | 0.2633 | 0.3275 | 22.92 |
| Rosella 0.1.0 | HTML | 1.113 | 1.150 | 41.53 |
| Prism | HTML | 8.125 | 8.442 | 272.37 |
| Sugar High | HTML | 11.20 | 10.69 | 284.41 |
| Highlight.js | HTML | 15.60 | 15.77 | 352.65 |

Compare like outputs. Spans record a label and text offsets. HTML includes escaping and markup. Tokens and syntax trees involve different work. All timings stop before rendering.

<details>
<summary>Repeated calls across all 11 inputs, in milliseconds</summary>

### Repeated calls on JavaScript

| Library | Output | 1 KiB | 10 KiB | 100 KiB | 1 MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | Spans | 0.00248 | 0.0140 | 0.1010 | 3.670 |
| Rosella 0.1.0 | Spans | 0.00646 | 0.0622 | 0.5900 | 9.350 |
| gpu-lexer | Spans | 2.025 | 3.345 | 14.14 | 66.12 |
| Highlights | Tokens | 0.00554 | 0.0761 | 0.9475 | 17.67 |
| Shiki | Tokens | 0.6550 | 8.860 | 97.62 | 2274.69 |
| Starry Night | Tree | 0.5450 | 8.675 | 57.46 | 1606.05 |
| Rosella 0.2.0 | HTML | 0.00337 | 0.0291 | 0.2633 | 7.530 |
| Rosella 0.1.0 | HTML | 0.00920 | 0.1254 | 1.113 | 22.18 |
| Prism | HTML | 0.0483 | 0.9750 | 8.125 | 181.49 |
| Sugar High | HTML | 0.0864 | 1.205 | 11.20 | 247.92 |
| Highlight.js | HTML | 0.1075 | 1.640 | 15.60 | 232.68 |

### Repeated calls on 10 KiB

| Library | Output | TypeScript | Python | Rust | Minified JS |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | Spans | 0.0127 | 0.0114 | 0.0112 | 0.0235 |
| Rosella 0.1.0 | Spans | 0.0560 | 0.0529 | 0.0598 | 0.1125 |
| gpu-lexer | Spans | 2.455 | 2.490 | 3.330 | 3.455 |
| Highlights | Tokens | 0.0688 | 0.0650 | 0.0590 | 0.2050 |
| Shiki | Tokens | 6.860 | 7.455 | 5.345 | 136.87 |
| Starry Night | Tree | 7.220 | 7.570 | 5.825 | 29.23 |
| Rosella 0.2.0 | HTML | 0.0284 | 0.0215 | 0.0246 | 0.0738 |
| Rosella 0.1.0 | HTML | 0.1173 | 0.1007 | 0.1030 | 0.3210 |
| Prism | HTML | 1.043 | 0.3450 | 0.4975 | 2.065 |
| Sugar High | HTML | 1.295 | 0.4183 | 1.087 | 2.475 |
| Highlight.js | HTML | 1.240 | 0.7150 | 0.7800 | 4.320 |

### Repeated calls on 100 KiB

| Library | Output | TypeScript | Python | Rust |
| --- | --- | ---: | ---: | ---: |
| Rosella 0.2.0 | Spans | 0.0974 | 0.0950 | 0.3138 |
| Rosella 0.1.0 | Spans | 0.5733 | 0.5200 | 0.8275 |
| gpu-lexer | Spans | 13.84 | 10.56 | 13.02 |
| Highlights | Tokens | 0.8725 | 0.6800 | 1.128 |
| Shiki | Tokens | 82.65 | 69.75 | 98.84 |
| Starry Night | Tree | 90.70 | 71.21 | 109.44 |
| Rosella 0.2.0 | HTML | 0.2900 | 0.2390 | 0.6850 |
| Rosella 0.1.0 | HTML | 1.160 | 1.070 | 1.795 |
| Prism | HTML | 14.71 | 3.850 | 17.65 |
| Sugar High | HTML | 9.985 | 4.170 | 9.640 |
| Highlight.js | HTML | 14.30 | 6.690 | 7.690 |

</details>

<details>
<summary>Single edits across all 11 inputs, in milliseconds</summary>

### Single edits on JavaScript

| Library | Output | 1 KiB | 10 KiB | 100 KiB | 1 MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | Spans | 0.00500 | 0.0183 | 0.1125 | 3.785 |
| Rosella 0.1.0 | Spans | 0.00984 | 0.0661 | 0.6075 | 9.440 |
| gpu-lexer | Spans | 1.214 | 2.199 | 10.99 | 67.75 |
| Highlights | Tokens | 0.00844 | 0.0783 | 0.9500 | 17.85 |
| Shiki | Tokens | 0.4052 | 10.39 | 97.63 | 2261.00 |
| Starry Night | Tree | 0.6741 | 8.304 | 56.63 | 1604.95 |
| Rosella 0.2.0 | HTML | 0.00687 | 0.0356 | 0.3275 | 11.58 |
| Rosella 0.1.0 | HTML | 0.0128 | 0.1314 | 1.150 | 19.15 |
| Prism | HTML | 0.0536 | 1.024 | 8.442 | 188.98 |
| Sugar High | HTML | 0.0834 | 1.081 | 10.69 | 252.13 |
| Highlight.js | HTML | 0.1117 | 1.561 | 15.77 | 234.14 |

### Single edits on 10 KiB

| Library | Output | TypeScript | Python | Rust | Minified JS |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | Spans | 0.0153 | 0.0142 | 0.0144 | 0.0250 |
| Rosella 0.1.0 | Spans | 0.0600 | 0.0550 | 0.0622 | 0.1156 |
| gpu-lexer | Spans | 1.717 | 1.828 | 1.994 | 2.228 |
| Highlights | Tokens | 0.0742 | 0.0658 | 0.0597 | 0.2067 |
| Shiki | Tokens | 8.029 | 7.222 | 5.344 | 138.59 |
| Starry Night | Tree | 8.729 | 7.391 | 5.940 | 30.20 |
| Rosella 0.2.0 | HTML | 0.0325 | 0.0275 | 0.0300 | 0.0794 |
| Rosella 0.1.0 | HTML | 0.1219 | 0.1008 | 0.1064 | 0.3178 |
| Prism | HTML | 1.032 | 0.3431 | 0.5272 | 2.515 |
| Sugar High | HTML | 1.203 | 0.4028 | 1.050 | 2.342 |
| Highlight.js | HTML | 1.241 | 0.5914 | 0.6911 | 4.312 |

### Single edits on 100 KiB

| Library | Output | TypeScript | Python | Rust |
| --- | --- | ---: | ---: | ---: |
| Rosella 0.2.0 | Spans | 0.1175 | 0.1125 | 0.3375 |
| Rosella 0.1.0 | Spans | 0.6000 | 0.5425 | 0.8600 |
| gpu-lexer | Spans | 10.75 | 10.47 | 11.38 |
| Highlights | Tokens | 0.8775 | 0.6975 | 1.145 |
| Shiki | Tokens | 83.01 | 69.29 | 99.52 |
| Starry Night | Tree | 91.42 | 71.21 | 109.69 |
| Rosella 0.2.0 | HTML | 0.3300 | 0.2750 | 0.7375 |
| Rosella 0.1.0 | HTML | 1.150 | 1.067 | 1.740 |
| Prism | HTML | 15.03 | 4.150 | 17.88 |
| Sugar High | HTML | 9.930 | 4.285 | 9.825 |
| Highlight.js | HTML | 14.41 | 6.713 | 7.967 |

</details>

<details>
<summary>Switching files and processing a large minified file</summary>

We cycled through JavaScript, TypeScript, Python, Rust and minified JavaScript at each size. The cells report median milliseconds per file over 11 rounds.

| Library | 1 KiB | 10 KiB | 100 KiB | 1 MiB |
| --- | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | 0.00923 | 0.0670 | 0.6290 | 7.786 |
| Rosella 0.1.0 | 0.0103 | 0.0873 | 0.7810 | 9.356 |
| gpu-lexer | 1.430 | 2.662 | 7.620 | 51.97 |
| Highlights | 0.0129 | 0.1313 | 1.118 | 13.78 |

For a second check we ran the 276 distinct files in five new browser sessions, alternating library order. Each cell measures the whole pass in milliseconds. The comparison above uses a separate run with all libraries.

| Library | Median | Range |
| --- | ---: | ---: |
| Rosella 0.2.0 | 18.18 | 16.86 to 19.60 |
| Rosella 0.1.0 | 23.16 | 22.81 to 23.92 |
| gpu-lexer | 496.44 | 416.02 to 629.88 |
| Highlights | 31.70 | 30.94 to 32.33 |

The large input repeats minified three.js ten times for a total of 5,556,500 bytes. These are repeated calls to the span APIs.

| Library | Median ms | Range |
| --- | ---: | ---: |
| Rosella 0.2.0 | 53.89 | 46.82 to 85.42 |
| Rosella 0.1.0 | 70.09 | 63.92 to 102.66 |
| gpu-lexer | 290.78 | 273.91 to 305.02 |

</details>

## Download and startup

Times are medians in milliseconds. Cold tests launched a fresh Chrome process for each sample. Warm tests opened a new page in a running browser. The first result includes the import, initialization and highlighting 10 KiB of JavaScript. We excluded browser launch time, used localhost with HTTP caching disabled and measured each case 11 times.

| Library | Output | Brotli kB | Cold import | Cold first result | Warm first result |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | Spans | 24.91 | 3.060 | 6.215 | 5.785 |
| Rosella 0.1.0 | Spans | 23.43 | 2.755 | 6.995 | 6.880 |
| gpu-lexer | Spans | 25.22 | 2.765 | 30.93 | 13.07 |
| Highlights | Tokens | 99.05 | 6.640 | 8.355 | 7.755 |
| Shiki | Tokens | 207.43 | 36.77 | 128.26 | 127.73 |
| Starry Night | Tree | 164.16 | 16.45 | 68.62 | 67.29 |
| Rosella 0.2.0 | HTML | 24.91 | 2.960 | 6.060 | 5.720 |
| Rosella 0.1.0 | HTML | 23.43 | 2.875 | 7.495 | 6.845 |
| Prism | HTML | 6.74 | 4.120 | 8.490 | 8.085 |
| Sugar High | HTML | 9.15 | 3.415 | 9.075 | 8.330 |
| Highlight.js | HTML | 12.43 | 5.690 | 15.03 | 14.24 |

Sizes use Brotli quality 11 and decimal kB for the bundles we timed. Prism, Highlight.js, Starry Night and Shiki target the four benchmark languages. Starry Night includes its separate Oniguruma module. Both Rosella APIs share one download. Optional CSS is separate. Browsers without Relaxed SIMD load an extra 9.41 kB for the SIMD fallback.

## Memory

Rosella 0.2.0 reserves 7 MiB more WebAssembly memory at initialization for source bytes, token offsets, model states and predictions. The text snapshot covers up to 1 MiB of UTF-8 and 524,288 tokens. Larger inputs still work. Previously processed text can remain in memory until the module is discarded.

| Version | After init | After 100 KiB JS | After 1 MiB JS |
| --- | ---: | ---: | ---: |
| Rosella 0.2.0 | 13.56 MiB | 13.56 MiB | 20.00 MiB |
| Rosella 0.1.0 | 6.56 MiB | 6.56 MiB | 13.06 MiB |

These are WebAssembly linear memory sizes, measured in order with Node.js 26.13.1. They exclude the JavaScript heap and do not measure physical RAM usage.

## Accuracy against Shiki

We counted how often each highlighter agreed with Shiki at the start of a word or symbol. We grouped labels into nine classes and counted a match when both classes agreed. Different labels can both be valid.

The shared tests cover languages that every highlighter could process. Validation includes 494 files in 27 languages and formats. The second set covers 2,637 files in 25 languages from repositories excluded from training. For the minified test, we ran esbuild on JavaScript and TypeScript sources and used Shiki to label the resulting JavaScript.

| Library | Shared validation | New repositories | Minified JS |
| --- | ---: | ---: | ---: |
| Rosella 0.2.0 | 93.50% | 94.64% | 89.83% |
| Rosella 0.1.0 | 92.93% | 94.00% | 88.28% |
| gpu-lexer | 90.91% | 91.85% | 83.36% |
| Highlights | 87.40% | 86.32% | 83.43% |
| Prism | 83.81% | 86.28% | 83.54% |
| Sugar High | 73.75% | 75.83% | 78.44% |
| Highlight.js | 74.67% | 76.14% | 70.04% |
| Starry Night | 72.21% | 70.85% | 65.74% |

The first two columns count 508,929 and 2,665,294 token starts respectively. The minified test covers 281,397 token starts across 407 files. Of the 435 inputs, 18 failed to parse, nine produced empty output and one duplicated an existing sample.

<details>
<summary>All 99 languages and formats, including missing grammars</summary>

We also scored all 1,330 validation files and all 3,046 files from new repositories. The sets share 28 languages. The coverage columns count languages and formats with a successful result. Missing grammars and failed parses get zero matches. Starry Night failed on two AWK files and one regular expression file outside the shared sets.

| Library | Coverage | Validation | Coverage | New repositories | Top 25 weighted |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | 97/97 | 92.58% | 30/30 | 94.09% | 93.48% |
| Rosella 0.1.0 | 97/97 | 91.95% | 30/30 | 93.47% | 92.46% |
| gpu-lexer | 97/97 | 87.59% | 30/30 | 91.81% | 91.59% |
| Highlights | 65/97 | 68.24% | 30/30 | 86.04% | 84.39% |
| Prism | 87/97 | 78.08% | 29/30 | 83.54% | 84.98% |
| Sugar High | 29/97 | 30.89% | 25/30 | 66.73% | 71.41% |
| Highlight.js | 75/97 | 58.01% | 29/30 | 74.33% | 70.92% |
| Starry Night | 95/97 | 68.89% | 30/30 | 70.28% | 66.76% |

On new repositories, 0.2.0 improved in 26 of 30 languages. The declines in percentage points were Make 0.92, YAML 0.31, SCSS 0.24, JSON 0.11. On validation, 51 improved, 4 tied and 42 declined.

The top 25 column combines both sets and weights each language by the number of people pushing code in the GitHub Innovation Graph for Q1 2026. HCL replaces Procfile because Shiki had no Procfile grammar.

</details>

## Code golf

We highlighted 50 readable snippets and 50 shortened versions separately. Each language contributes ten pairs. The weighted scores use the same GitHub activity weights as the top 25 comparison. The final column gives each of the 806 golfed tokens equal weight.

| Library | Readable, weighted | Golfed, weighted | Golfed matches | Golfed, by token |
| --- | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | 96.71% | 92.96% | 754 | 93.55% |
| Rosella 0.1.0 | 93.35% | 88.83% | 711 | 88.21% |
| gpu-lexer | 91.88% | 85.86% | 708 | 87.84% |
| Highlights | 83.41% | 75.73% | 598 | 74.19% |
| Prism | 89.35% | 85.50% | 678 | 84.12% |
| Sugar High | 73.24% | 68.91% | 545 | 67.62% |
| Highlight.js | 74.59% | 60.92% | 490 | 60.79% |
| Starry Night | 51.73% | 45.17% | 355 | 44.04% |

Rosella matched 754 golfed tokens, up from 711 in 0.1.0. Its largest gain came on TypeScript. Prism scored highest on Python and Dockerfile.

| Library | JavaScript | Python | TypeScript | Shell | Dockerfile |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rosella 0.2.0 | 97.97% | 90.73% | 97.57% | 79.57% | 92.37% |
| Rosella 0.1.0 | 94.42% | 90.73% | 87.45% | 75.27% | 86.44% |
| gpu-lexer | 97.46% | 67.55% | 93.93% | 70.97% | 98.31% |
| Highlights | 70.56% | 96.03% | 63.97% | 59.14% | 85.59% |
| Prism | 82.23% | 96.69% | 72.47% | 78.49% | 100.00% |
| Sugar High | 61.42% | 89.40% | 61.13% | 59.14% | 70.34% |
| Highlight.js | 49.24% | 69.54% | 51.42% | 70.97% | 80.51% |
| Starry Night | 49.75% | 54.97% | 54.25% | 34.41% | 6.78% |

The readable snippets contain 1,109 tokens. We inspected these examples and the full file results during development. Treat them as regression checks. We introduced the minified test after training, using files from the new repositories.

## Test details

- Versions include Rosella 0.2.0 and 0.1.0, gpu-lexer 0.0.7, @pierre/highlights 0.2.0, Prism 1.30.0, Sugar High 2.3.1, Highlight.js 11.12.0, Starry Night 3.11.0 and Shiki 4.4.3.
- JavaScript came from Lodash 4.17.21 and three.js 0.97.0. TypeScript, Python and Rust came from RxJS 7.8.2, node-gyp 13.2.0 and syn 2.0.101. Sizes are approximate. Grammar libraries received language hints. Rosella and gpu-lexer received source text alone.
- We warmed up each library and rotated execution order between rounds. We checked returned spans or reconstructed the source outside the timer. The edit workload used the same sequence of 1,441 changed inputs per API. Timing depends on hardware, browser, call order and output format.
- We checked up to 24,000 UTF-16 code units per source file. We used gpu-lexer predictions to map Shiki scopes to nine classes, which may favor gpu-lexer. We mapped the other libraries’ native token names to their most frequent class on the file sets. We kept the mappings fixed for the snippet and minified tests.
- We compared incremental results with a separate SIMD build that recomputes every token. All 24,876 cases matched, including edits around Unicode characters and cache boundaries.
