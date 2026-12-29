# Rosella benchmarks

[Speed](#javascript-speed) · [Incremental mode](#when-to-turn-off-incremental-highlighting) · [Accuracy](#accuracy-against-shiki) · [Download](#download-size) · [Startup](#startup-time) · [Memory](#memory) · [Method](#test-details)

## JavaScript speed

We alternated between two JavaScript files at each size. Times are **median milliseconds per file** after warmup. Lower is faster. Rosella saves an edit snapshot by default. Rows marked **off** use `incremental: false`.

| Library | Output | 1 KiB | 10 KiB | 100 KiB | 1 MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella (default) | Spans | 0.0072 | 0.0578 | 0.6238 | 8.685 |
| Rosella (off) | Spans | 0.0067 | 0.0557 | 0.6138 | 7.332 |
| gpu-lexer | Spans | 1.873 | 2.705 | 11.95 | 54.34 |
| Highlights | Tokens | 0.0064 | 0.1047 | 1.140 | 16.31 |
| Shiki | Tokens | 1.145 | 11.98 | 138.11 | 1928.05 |
| Starry Night | Tree | 0.8725 | 9.818 | 99.90 | 1450.18 |
| Rosella (default) | HTML | 0.0083 | 0.0942 | 0.9325 | 14.71 |
| Rosella (off) | HTML | 0.0079 | 0.0803 | 0.9050 | 12.71 |
| Prism | HTML | 0.0675 | 1.170 | 11.78 | 295.50 |
| Sugar High | HTML | 0.0975 | 1.315 | 9.170 | 161.28 |
| Highlight.js | HTML | 0.1431 | 1.730 | 18.52 | 219.29 |

Compare rows with the same output. Spans give offsets and types. HTML includes escaped source and markup. Highlights and Shiki return tokens, and Starry Night builds a syntax tree. Timings exclude rendering.

## When to turn off incremental highlighting

For static sites and batch jobs, call `await init({ incremental: false })` before the first highlight. This saves **7 MiB at startup**. Every call scans the whole input. The download and output stay the same. When we switched between two 1 MiB files, producing spans took 7.33 ms with the snapshot off and 8.69 ms with it on.

For an editor, keep the default. On 100 KiB of JavaScript, a one-character edit took **0.1250 ms** for spans with the snapshot and **0.5075 ms** without it. [The first initialization sets the mode](docs/api.md#initialization).

### Repeats, edits and batches

Repeat and edit times are milliseconds per call on one JavaScript file. The last column gives the total milliseconds for one pass over 276 distinct JavaScript, TypeScript, Python and Rust files.

| Library | Output | Repeat 100 KiB | Edit 100 KiB | 276 files, total |
| --- | --- | ---: | ---: | ---: |
| Rosella (default) | Spans | 0.1030 | 0.1250 | 16.28 |
| Rosella (off) | Spans | 0.4637 | 0.5075 | 15.37 |
| gpu-lexer | Spans | 14.11 | 10.96 | 463.38 |
| Highlights | Tokens | 0.9550 | 0.9600 | 27.66 |
| Shiki | Tokens | 97.10 | 97.70 | 9223.85 |
| Starry Night | Tree | 56.66 | 55.77 | 3400.11 |
| Rosella (default) | HTML | 0.2667 | 0.3450 | 23.01 |
| Rosella (off) | HTML | 0.6717 | 0.7200 | 23.79 |
| Prism | HTML | 8.045 | 8.115 | 278.70 |
| Sugar High | HTML | 11.06 | 10.80 | 279.81 |
| Highlight.js | HTML | 15.90 | 15.33 | 357.06 |

<details>
<summary>Repeated JavaScript by size and timing ranges</summary>

These calls reuse the same input. Times are medians in milliseconds per call.

| Library | Output | 1 KiB | 10 KiB | 100 KiB | 1 MiB |
| --- | --- | ---: | ---: | ---: | ---: |
| Rosella (default) | Spans | 0.0026 | 0.0126 | 0.1030 | 3.705 |
| Rosella (off) | Spans | 0.0057 | 0.0512 | 0.4637 | 7.580 |
| gpu-lexer | Spans | 1.985 | 3.410 | 14.11 | 67.83 |
| Highlights | Tokens | 0.0061 | 0.0767 | 0.9550 | 17.36 |
| Shiki | Tokens | 0.6525 | 8.850 | 97.10 | 2275.05 |
| Starry Night | Tree | 0.5425 | 8.545 | 56.66 | 1606.68 |
| Rosella (default) | HTML | 0.0033 | 0.0295 | 0.2667 | 7.570 |
| Rosella (off) | HTML | 0.0065 | 0.0657 | 0.6717 | 13.48 |
| Prism | HTML | 0.0475 | 0.9850 | 8.045 | 181.31 |
| Sugar High | HTML | 0.0836 | 1.235 | 11.06 | 248.44 |
| Highlight.js | HTML | 0.1067 | 1.665 | 15.90 | 232.56 |

The ranges below show the fastest and slowest of 11 rounds for Rosella's span output.

| 100 KiB spans | Default, ms | Off, ms |
| --- | ---: | ---: |
| Switch files | 0.5938 to 0.7462 | 0.5850 to 0.6388 |
| Repeat | 0.0943 to 0.1267 | 0.4500 to 0.5725 |
| Edit | 0.1125 to 0.3275 | 0.4825 to 0.6600 |

</details>

## Accuracy against Shiki

We compared nine highlight types at token starts. Higher percentages mean closer agreement with Shiki. Two highlighters can disagree and both produce valid highlighting.

| Library | Validation | New repositories | Minified JS |
| --- | ---: | ---: | ---: |
| Rosella (default) | 93.50% | 94.64% | 89.83% |
| Rosella (off) | 93.50% | 94.64% | 89.83% |
| gpu-lexer | 90.91% | 91.85% | 83.36% |
| Highlights | 87.40% | 86.32% | 83.43% |
| Prism | 83.81% | 86.28% | 83.54% |
| Sugar High | 73.75% | 75.83% | 78.44% |
| Highlight.js | 74.67% | 76.14% | 70.04% |
| Starry Night | 72.21% | 70.85% | 65.74% |

The shared sets cover languages supported by all libraries. We tested 494 validation files in 27 languages and 2,637 files in 25 languages from repositories excluded from training. The minified set contains 407 JavaScript files processed by esbuild.

Across all 99 languages and formats, Rosella matched Shiki on 92.58% of token starts in 1,330 validation files and 94.09% in 3,046 files from new repositories. We also compared the complete spans and HTML from both modes on all 4,883 inputs, including the snippets below. They matched exactly.

<details>
<summary>Code golf results</summary>

We tested 50 snippets before and after shortening them. Each of five languages contributed ten pairs. The weighted columns use GitHub activity in Q1 2026 for JavaScript, Python, TypeScript, Shell and Dockerfile. The last two columns count each of the 806 tokens in the shortened snippets equally.

| Library | Readable, weighted | Golfed, weighted | Matches out of 806 | Golfed, by token |
| --- | ---: | ---: | ---: | ---: |
| Rosella (default) | 96.71% | 92.96% | 754 | 93.55% |
| Rosella (off) | 96.71% | 92.96% | 754 | 93.55% |
| gpu-lexer | 91.88% | 85.86% | 708 | 87.84% |
| Highlights | 83.41% | 75.73% | 598 | 74.19% |
| Prism | 89.35% | 85.50% | 678 | 84.12% |
| Sugar High | 73.24% | 68.91% | 545 | 67.62% |
| Highlight.js | 74.59% | 60.92% | 490 | 60.79% |
| Starry Night | 51.73% | 45.17% | 355 | 44.04% |

</details>

## Download size

Sizes use Brotli quality 11 and decimal kB. Both Rosella modes and both output formats share one module. CSS is optional. The main module grew by 135 bytes from 0.2.1.

| Library | Brotli kB |
| --- | ---: |
| Prism | 6.74 |
| Sugar High | 9.15 |
| Highlight.js | 12.43 |
| Rosella | 25.04 |
| gpu-lexer | 25.22 |
| Highlights | 99.05 |
| Starry Night | 164.16 |
| Shiki | 207.43 |

Browsers without Relaxed SIMD fetch an additional 9.58 kB for Rosella, for a total of 34.62 kB. Prism, Highlight.js, Starry Night and Shiki include the four benchmark languages. Starry Night includes Oniguruma.

## Startup time

Times are median milliseconds over 11 runs on localhost with caching disabled. A cold run starts a new Chrome process. A warm run opens a new page in the same process. First result includes import, initialization and highlighting 10 KiB of JavaScript. Browser launch is excluded.

| Library | Output | Cold import | Cold first result | Warm first result |
| --- | --- | ---: | ---: | ---: |
| Rosella (default) | Spans | 3.130 | 6.250 | 5.940 |
| Rosella (off) | Spans | 3.040 | 6.300 | 5.835 |
| gpu-lexer | Spans | 2.855 | 31.91 | 13.29 |
| Highlights | Tokens | 6.460 | 8.185 | 7.840 |
| Shiki | Tokens | 36.66 | 129.12 | 127.77 |
| Starry Night | Tree | 16.93 | 70.11 | 67.55 |
| Rosella (default) | HTML | 3.010 | 6.040 | 5.890 |
| Rosella (off) | HTML | 3.150 | 6.190 | 5.920 |
| Prism | HTML | 4.285 | 8.505 | 8.305 |
| Sugar High | HTML | 3.210 | 8.825 | 8.390 |
| Highlight.js | HTML | 5.680 | 15.37 | 14.29 |

## Memory

We measured WebAssembly memory in order on Node.js 26.13.1. The figures exclude the JavaScript heap.

| Rosella mode | After init | After 100 KiB JS | After 1 MiB JS |
| --- | ---: | ---: | ---: |
| Rosella (default) | 13.56 MiB | 13.56 MiB | 20.00 MiB |
| Rosella (off) | 6.56 MiB | 6.56 MiB | 13.50 MiB |

Compared with 0.2.1, the default mode uses the same memory at all three sizes. The snapshot accounts for 6.5 MiB. Turning it off also reduces the initial scratch space by 0.5 MiB. Larger inputs grow the scratch space as needed.

By default, Rosella can reuse up to 1 MiB of UTF-8 source and predictions for up to 524,288 tokens. Larger files still work. Previous source text can remain in memory until you discard the module.

## Test details

- We tested Rosella commit `f0ea764` on an Apple M1 Max with 10 CPU cores, 32 GPU cores and 64 GB of memory, using Chrome 159.0.8154.113 on macOS 26.5.2. The snapshot option is unreleased.
- We used gpu-lexer 0.0.7, Highlights 0.2.0, Shiki 4.4.3, Starry Night 3.11.0, Prism 1.30.0, Sugar High 2.3.1 and Highlight.js 11.12.0.
- Rosella used CPU SIMD. gpu-lexer used hardware WebGPU. Workers were disabled. Grammar libraries received language hints.
- We warmed up each library, rotated the order and checked output outside the timer. Speed tables report the median of 11 rounds except for the single 276-file pass. Each edit inserts or replaces one character.
- The JavaScript samples use prefixes of Lodash 4.17.21 through 100 KiB and Three.js 0.97.0 at 1 MiB. The alternating test pairs each sample with a similarly sized prefix of Terser 5.51.4. Sizes are approximate. The 10 KiB pair contains 10,222 and 8,729 bytes because we cut at line breaks.
- We scored up to 24,000 UTF-16 code units per file. We used gpu-lexer predictions to group Shiki labels and fitted other libraries' token mappings on the test files. This can favor those libraries. We reviewed the file and golf results during development and added the minified test after training.
- Starry Night failed on two AWK files and one regular expression file. Neither language appears in the shared accuracy table.

<details>
<summary>Earlier releases</summary>

These figures come from the [0.2.0 benchmark run](https://github.com/summuning/rosella/releases/download/v0.2.0/rosella-0.2.0-benchmarks.json). Version 0.2.1 changed only the [standard SIMD fallback](https://github.com/summuning/rosella/releases/download/v0.2.1/rosella-0.2.1-benchmarks.json). The timings below use spans on 100 KiB of JavaScript.

| Version | Repeat | Edit | New repository agreement | Brotli | Memory after init |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.2.0 | 0.1010 ms | 0.1125 ms | 94.64% | 24.91 kB | 13.56 MiB |
| 0.1.0 | 0.5900 ms | 0.6075 ms | 94.00% | 23.43 kB | 6.56 MiB |

</details>

[Guide](docs/guide.md) · [API](docs/api.md) · [Integrations](docs/integrations.md) · [How it works](docs/internals.md)
