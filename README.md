<img src="./assets/rosella.png" width="160" alt="Rosella" />

# Rosella

Rosella is a probabilistic syntax highlighter powered by a small neural network and WebAssembly SIMD. It runs locally on the CPU without a GPU, grammars or language hints.

The main module is 25.04 kB with Brotli compression. [Compare highlighting speed, accuracy and startup time](./benchmarks.md).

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

By default, Rosella saves a snapshot for faster edits. If you highlight each file once, import `init` and call `await init({ incremental: false })` before the first highlight to save 7 MiB at startup. This option is available in the branch build. [Compare both modes](./benchmarks.md#when-to-turn-off-incremental-highlighting).

Tested across 99 languages and formats on an Apple M1 Max.

[MIT](./LICENSE)
