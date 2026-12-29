<img src="./assets/rosella.png" width="160" alt="Rosella logo, a splash of liquid silver" />

# Rosella

Rosella is a probabilistic syntax highlighter powered by a small neural network and WebAssembly SIMD. It runs locally on the CPU without a GPU, grammars or language hints.

In our tests, Rosella returned spans for 276 files in 15.62 ms and matched Shiki on 94.62% of token starts in new repositories. The main module is 25.04 kB with Brotli compression.

[Compare tested versions, speed, accuracy and size](./benchmarks.md#tested-versions-and-results).

Inspired by [Shu Ding’s gpu-lexer](https://gpu-lexer.vercel.app/). Rosella explores the same idea without the GPU dependency.

```sh
npm i rosella
```

```js
import { highlight } from "rosella";
import "rosella/style.css";

const block = document.querySelector("pre code");
block.innerHTML = await highlight(block.textContent);
```

For custom rendering, `await parse(source)` returns `{ type, start, end }` spans with UTF-16 offsets.

Rosella saves a snapshot for faster edits. This branch adds `await init({ incremental: false })` to save 7 MiB of initial WebAssembly memory for one-off files. [Compare both modes](./benchmarks.md#when-to-turn-off-incremental-highlighting).

Tested across 99 languages and formats on an Apple M1 Max.

[MIT](./LICENSE)
