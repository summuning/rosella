# Rosella benchmarks

**Test hardware** · Apple M1 Max with a 10-core CPU, 32-core GPU and 64 GB of unified memory. Headless Chrome 159.0.8154.113 on macOS 26.5.2.

Rosella ran on one CPU thread using WebAssembly Relaxed SIMD. Chrome confirmed that [gpu-lexer](https://gpu-lexer.vercel.app/) ran on the GPU through WebGPU and Apple Metal 3.

For 100 KiB of JavaScript, Rosella returned spans in **0.610 ms** and HTML in **1.09 ms**. gpu-lexer returned spans in **14.01 ms**. Highlights was fastest on the smallest JavaScript input.

## Warm performance

Median milliseconds per call after warmup. Lower is better. Compare rows with the same output type. The timer stops when the library returns its result, before browser rendering.

| Library | Output | JS 1 KiB | JS 10 KiB | JS 100 KiB | JS 1 MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| **Rosella** | Spans | 0.0067 | 0.065 | 0.610 | 11.00 |
| gpu-lexer | Spans | 0.843 | 2.83 | 14.01 | 70.94 |
| Highlights | Tokens | 0.0058 | 0.080 | 0.978 | 17.40 |
| Shiki | Tokens | 0.530 | 8.86 | 98.70 | 2,290.70 |
| Starry Night | Tree | 0.455 | 8.23 | 57.25 | 1,612.26 |
| **Rosella** | HTML | 0.0096 | 0.125 | 1.09 | 26.75 |
| Prism | HTML | 0.045 | 0.948 | 8.47 | 182.82 |
| Sugar High | HTML | 0.074 | 1.16 | 10.99 | 242.56 |
| Highlight.js | HTML | 0.092 | 1.61 | 16.12 | 228.22 |

<details>
<summary>TypeScript, Python, Rust and minified JavaScript</summary>

Each input is about 10 KiB.

| Library | Output | TypeScript | Python | Rust | Minified JS |
| --- | --- | ---: | ---: | ---: | ---: |
| **Rosella** | Spans | 0.055 | 0.055 | 0.063 | 0.115 |
| gpu-lexer | Spans | 1.96 | 1.93 | 2.88 | 2.97 |
| Highlights | Tokens | 0.070 | 0.065 | 0.060 | 0.210 |
| Shiki | Tokens | 6.74 | 7.27 | 5.24 | 138.35 |
| Starry Night | Tree | 7.33 | 7.33 | 5.77 | 29.21 |
| **Rosella** | HTML | 0.125 | 0.100 | 0.105 | 0.315 |
| Prism | HTML | 1.04 | 0.335 | 0.480 | 2.05 |
| Sugar High | HTML | 1.14 | 0.415 | 1.05 | 2.34 |
| Highlight.js | HTML | 1.26 | 0.650 | 0.715 | 4.27 |

Each input is about 100 KiB.

| Library | Output | TypeScript | Python | Rust |
| --- | --- | ---: | ---: | ---: |
| **Rosella** | Spans | 0.625 | 0.553 | 0.870 |
| gpu-lexer | Spans | 13.68 | 10.55 | 12.34 |
| Highlights | Tokens | 0.893 | 0.690 | 1.15 |
| Shiki | Tokens | 83.07 | 70.62 | 99.21 |
| Starry Night | Tree | 92.97 | 71.39 | 108.43 |
| **Rosella** | HTML | 1.16 | 1.14 | 1.71 |
| Prism | HTML | 14.73 | 3.88 | 17.45 |
| Sugar High | HTML | 9.69 | 4.14 | 9.91 |
| Highlight.js | HTML | 14.55 | 6.54 | 7.54 |

</details>

<details>
<summary>Back-to-back calls and the 5.56 MB gpu-lexer demo</summary>

The main test rotated the order of libraries between rounds. For repeated calls, we also timed each span API in six blocks of ten calls, after five warmups per block. These are medians in milliseconds on the same JavaScript inputs.

| Library | 10 KiB | 100 KiB | 1 MiB |
| --- | ---: | ---: | ---: |
| **Rosella** | 0.070 | 0.695 | 9.36 |
| gpu-lexer | 2.86 | 9.55 | 49.64 |

The larger demo repeats minified three.js ten times (5,556,500 bytes). Median time over five calls was **68.12 ms** for Rosella and **283.79 ms** for gpu-lexer.

</details>

## Download and startup

Median milliseconds from the start of the module import. First result includes import, initialization and processing 10 KiB of JavaScript. Cold runs used nine new Chrome sessions. Warm runs used 15 fresh workers in a running browser. Bundles loaded over localhost with HTTP caching off.

| Library | Brotli | Cold import | Cold first result | Warm first result |
| --- | ---: | ---: | ---: | ---: |
| **Rosella** (`parse`) | 23.43 kB | 1.71 | 5.59 | 5.46 |
| gpu-lexer | 25.22 kB | 1.71 | 22.45 | 11.02 |
| Highlights | 99.05 kB | 4.54 | 5.91 | 5.79 |
| Shiki | 207.43 kB | 33.84 | 126.77 | 124.69 |
| Starry Night | 164.16 kB | 13.75 | 65.87 | 65.04 |
| **Rosella** (`highlight`) | 23.43 kB | 1.56 | 5.64 | 5.35 |
| Prism | 6.74 kB | 2.23 | 6.29 | 6.03 |
| Sugar High | 9.15 kB | 1.98 | 6.60 | 6.43 |
| Highlight.js | 12.43 kB | 4.19 | 12.34 | 12.11 |

Sizes cover the bundles used for timing, compressed with Brotli quality 11. Grammar bundles include JavaScript, TypeScript, Python and Rust where configurable. Starry Night includes Oniguruma. Shiki and Highlights include a theme. The two Rosella rows use the same download. Sizes exclude optional CSS. Browsers without Relaxed SIMD download an additional 7.74 kB for the SIMD fallback.

## Agreement with Shiki

We compared token classes at the start of each word or symbol. Higher percentages mean closer agreement with Shiki. A different label can still be valid.

This table compares the same files across libraries. It includes only languages and formats for which every library had a grammar or could run without one.

| Library | Held-out files | New repositories |
| --- | ---: | ---: |
| **Rosella** | 92.93% | 94.00% |
| gpu-lexer | 90.91% | 91.85% |
| Prism | 83.81% | 86.28% |
| Highlights | 87.40% | 86.32% |
| Sugar High | 73.75% | 75.83% |
| Highlight.js | 74.67% | 76.14% |
| Starry Night | 72.21% | 70.85% |

The shared set contains 494 held-out files in 27 languages and formats (508,929 tokens) and 2,637 files from new repositories in 25 languages and formats (2,665,294 tokens).

<details>
<summary>Full results across 99 languages and formats, including missing grammars</summary>

The full set contains 1,330 held-out files across 97 languages and formats, plus 3,046 files across 30 languages and formats from repositories excluded from training. The two sets share 28 languages and formats. Missing grammars and failed parses receive zero matches here, so coverage affects these scores.

| Library | Coverage | Held-out files | Coverage | New repositories | Top 25 weighted |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Rosella** | 97/97 | 91.95% | 30/30 | 93.47% | 92.46% |
| gpu-lexer | 97/97 | 87.59% | 30/30 | 91.81% | 91.59% |
| Prism | 87/97 | 78.08% | 29/30 | 83.54% | 84.98% |
| Highlights | 65/97 | 68.24% | 30/30 | 86.04% | 84.39% |
| Sugar High | 29/97 | 30.89% | 25/30 | 66.73% | 71.41% |
| Highlight.js | 75/97 | 58.01% | 29/30 | 74.33% | 70.92% |
| Starry Night | 96/97 | 68.89% | 30/30 | 70.28% | 66.76% |

The last column combines both sets and weights the top 25 languages by the number of people who pushed code in each language (GitHub Innovation Graph, Q1 2026). HCL replaces Procfile, which lacked a Shiki grammar.

</details>

## Code golf

We highlighted 50 readable snippets and 50 shortened versions separately, ten pairs per language. We weighted the scores by the number of people who pushed code in each language (GitHub Innovation Graph, Q1 2026). The last column gives each token equal weight.

| Library | Readable, weighted | Golfed, weighted | Golfed, by token |
| --- | ---: | ---: | ---: |
| **Rosella** | 93.35% | 88.83% | 88.21% |
| gpu-lexer | 91.88% | 85.86% | 87.84% |
| Prism | 89.35% | 85.50% | 84.12% |
| Highlights | 83.41% | 75.73% | 74.19% |
| Sugar High | 73.24% | 68.91% | 67.62% |
| Highlight.js | 74.59% | 60.92% | 60.79% |
| Starry Night | 51.73% | 45.17% | 44.04% |

Rosella matched **711 of 806** golfed tokens and gpu-lexer matched **708**. Python accounted for the largest difference in Rosella’s favor. gpu-lexer beat Rosella on JavaScript, TypeScript and Dockerfile. Prism scored highest on Python, Shell and Dockerfile.

| Library | JavaScript | Python | TypeScript | Shell | Dockerfile |
| --- | ---: | ---: | ---: | ---: | ---: |
| **Rosella** | 94.42% | 90.73% | 87.45% | 75.27% | 86.44% |
| gpu-lexer | 97.46% | 67.55% | 93.93% | 70.97% | 98.31% |
| Prism | 82.23% | 96.69% | 72.47% | 78.49% | 100.00% |
| Highlights | 70.56% | 96.03% | 63.97% | 59.14% | 85.59% |
| Sugar High | 61.42% | 89.40% | 61.13% | 59.14% | 70.34% |
| Highlight.js | 49.24% | 69.54% | 51.42% | 70.97% | 80.51% |
| Starry Night | 49.75% | 54.97% | 54.25% | 34.41% | 6.78% |

The readable snippets contain 1,109 tokens. We used these pairs during development, so they serve as a regression test.

## Test details

- **Versions** · Rosella 0.1.0, gpu-lexer 0.0.7, @pierre/highlights 0.2.0, Prism 1.30.0, Sugar High 2.3.1, Highlight.js 11.12.0, Starry Night 3.11.0 and Shiki 4.4.3.
- **Timing** · Each API ran in a dedicated worker. Import and first-result medians were computed separately. We checked that its output preserved the source, ignoring trailing newlines. We recorded 45 samples at 1 KiB (12 calls per sample), 36 at 10 KiB, 12 at 100 KiB and five at 1 MiB. Sizes are approximate. Timing varies by device and call pattern.
- **Inputs** · JavaScript came from Lodash 4.17.21 and three.js 0.97.0. TypeScript, Python and Rust came from RxJS 7.8.2, node-gyp 13.2.0 and syn 2.0.101. Grammar libraries received the language. Rosella and gpu-lexer received only source text.
- **Scoring** · We evaluated up to 24,000 UTF-16 code units per file. We mapped Shiki scopes to nine classes using gpu-lexer predictions, which can favor gpu-lexer. We matched other libraries’ token names to the most frequent class on the file sets and kept those mappings fixed for snippets. Three Starry Night parses failed. File scores also informed model selection.
