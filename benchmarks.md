# Rosella 0.2.1 benchmarks

The tables show the 0.2.0 results. Version 0.2.1 changes only the SIMD fallback. See the [fallback measurements](https://github.com/summuning/rosella/releases/download/v0.2.1/rosella-0.2.1-benchmarks.json). The primary module is byte-for-byte identical.

Rosella highlighted 100 KiB of JavaScript in 0.101 ms on repeat calls. Rosella matched Shiki on 94.64% of token starts across 2,637 files from new repositories.

[Raw results](https://github.com/summuning/rosella/releases/download/v0.2.0/rosella-0.2.0-benchmarks.json) · [Guide](docs/guide.md) · [API](docs/api.md) · [Integrations](docs/integrations.md) · [How it works](docs/internals.md)

## Highlighting time

Times are in milliseconds. Repeat and edit times are medians over 11 rounds on 100 KiB of JavaScript. Each edit changes or inserts one character.

The last column totals one pass over 276 different files in JavaScript, TypeScript, Python and Rust. Compare rows with the same output. Timings exclude rendering.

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

## What changed since 0.1.0

Rosella reuses work across edits. The main download grew by 1.48 kB.

| Workload | Compared | Speedup | Range |
| --- | ---: | ---: | ---: |
| Same input | 11 inputs | 4.22× | 2.55× to 5.89× |
| One edit | 11 inputs | 3.71× | 1.97× to 5.40× |
| Five files in rotation | 4 sizes | 1.21× | 1.12× to 1.30× |
| 276 distinct files | 5 launches | 1.27× | 1.22× to 1.35× |

Speedup is the old time divided by the new time. The first three rows use geometric means. The last uses the median of five separate paired runs.

## Accuracy against Shiki

We compared nine highlight types at token starts. Two highlighters can disagree and both be valid.

The shared sets cover 494 validation files in 27 languages and 2,637 files in 25 languages from repositories excluded from training. We also tested 407 files after minifying them with esbuild.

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

The full test covers 99 languages and formats. Rosella matched Shiki on 92.58% of token starts in 1,330 validation files and 94.09% in 3,046 files from new repositories.

## Code golf

We tested 50 snippets before and after shortening them. Each of five languages contributed ten pairs. We weighted JavaScript, Python, TypeScript, Shell and Dockerfile by GitHub activity in Q1 2026. The last two columns count each of the 806 tokens in the shortened snippets equally.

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

## Download and startup

Times are medians in milliseconds over 11 runs on localhost with caching off. Cold runs use a fresh Chrome process. Warm runs use a new page. The first result includes import, setup and 10 KiB of JavaScript. Timings exclude browser launch.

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

Sizes use Brotli quality 11. Both Rosella APIs share one module. CSS is optional.

Browsers with standard SIMD only download an extra 9.44 kB in 0.2.1. The 9.41 kB fallback in 0.2.0 incorrectly required Relaxed SIMD.

Prism, Highlight.js, Starry Night and Shiki include the four benchmark languages. Starry Night includes Oniguruma.

## Memory

By default, Rosella keeps one snapshot for edits, up to 1 MiB of UTF-8 text and 524,288 tokens. Larger files still work. Previous source text can remain in memory until you discard the module.

| Version or setting | After init | After 100 KiB JS | After 1 MiB JS |
| --- | ---: | ---: | ---: |
| Current default | 13.56 MiB | 13.56 MiB | 20.00 MiB |
| `incremental: false` | 6.56 MiB | 6.56 MiB | 13.50 MiB |
| Rosella 0.2.0 | 13.56 MiB | 13.56 MiB | 20.00 MiB |
| Rosella 0.1.0 | 6.56 MiB | 6.56 MiB | 13.06 MiB |

We measured WebAssembly memory in order on Node.js 26.13.1. Both SIMD builds gave the same results for each mode. These figures exclude the JavaScript heap. Disabling incremental scans saves 6.5 MiB for the snapshot and reduces the initial scratch space by 0.5 MiB. The scratch space grows as needed for larger files.

## Test details

- Apple M1 Max, 10 CPU cores, 32 GPU cores, 64 GB of memory. Chrome 159.0.8154.113 on macOS 26.5.2.
- Tests ran on the main thread with workers off. Rosella used CPU SIMD. gpu-lexer used hardware WebGPU. Grammar libraries received language hints.
- We warmed up each library, rotated the order and checked output outside the timer. All 24,876 incremental checks matched a full scan.
- We scored up to 24,000 UTF-16 code units per file. We used gpu-lexer predictions to group Shiki labels and fitted other libraries' token mappings on the file sets. This can favor those libraries.
- We reviewed the file and golf results during development. We added the minified test after training.
