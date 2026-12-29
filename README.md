<img src="./assets/rosella.png" width="160" alt="Rosella" />

# Rosella

Rosella is a probabilistic syntax highlighter powered by a small neural network and WebAssembly SIMD. It runs locally on the CPU without a GPU, grammars or language hints.

The main module is 24.9 kB with Brotli compression. Rosella was the fastest on repeated calls with 100 KiB of JavaScript and matched Shiki most often across our shared test sets. [View benchmarks](./benchmarks.md)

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

Rosella reuses work across edits. It keeps a snapshot of the previous input in WebAssembly memory. See [memory use and limits](./benchmarks.md#memory).

Tested across 99 languages and formats on an Apple M1 Max.

[MIT](./LICENSE)
