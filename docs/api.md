# Rosella API

Import named exports from `rosella`. All four highlighting functions take a source string. The async functions initialize Rosella on first use.

| Signature | Result |
| --- | --- |
| `highlight(code: string): Promise<string>` | Escaped HTML for the inside of a `<code>` element. |
| `parse(code: string): Promise<Span[]>` | Consecutive spans covering the source. |
| `init(options?: { incremental?: boolean }): Promise<void>` | Loads the model once. Repeated calls return the same promise. |
| `highlightSync(code: string): string` | Same HTML as `highlight` after initialization. |
| `parseSync(code: string): Span[]` | Same spans as `parse` after initialization. |

```js
import { init, highlightSync, parseSync } from "rosella";

await init();
const html = highlightSync("const n = 42;");
const spans = parseSync("const n = 42;");
```

Empty input returns `""` for HTML and `[]` for spans. Each parse returns a new array.

## Initialization

Rosella 0.2.1 always saves a snapshot. This branch adds the `incremental` option.

| Option | Work per call | Initial WASM memory |
| --- | --- | ---: |
| `true` (default) | Reuse unchanged parts of the previous input | 13.56 MiB |
| `false` | Scan the full input | 6.56 MiB |

Both modes return the full set of spans or the full HTML string. [See how we measured memory](../benchmarks.md#memory).

The first call sets the mode for the lifetime of the module. Later calls to `init` return the same promise and ignore new options, even while initialization is in progress. Calling `parse` or `highlight` first selects the default, `incremental: true`.

## Types

`TYPES` is a frozen array. `TokenType` and `Span` are TypeScript exports.

```ts
export declare const TYPES: readonly [
	"plain", "comment", "string", "number", "keyword",
	"type", "function", "constant", "operator"
];

export type TokenType = (typeof TYPES)[number];

export interface Span {
	type: TokenType;
	start: number;
	end: number;
}
```

Offsets use UTF-16 code units. `start` is inclusive and `end` is exclusive. Use `code.slice(start, end)` to get the text. One span can cover several tokens and whitespace.

HTML uses `rosella-` followed by the type, such as `rosella-string`. Plain text has no wrapper.

## Errors

| Condition | Error |
| --- | --- |
| Synchronous call before initialization finishes | `Error` |
| Input is not a string | `TypeError` |
| UTF-8 input is 256 MiB or larger | `RangeError` |

Async calls reject on errors. Initialization can fail if the runtime lacks WebAssembly SIMD or cannot load the fallback module.

[Guide](guide.md) · [Integrations](integrations.md) · [Memory and limits](../benchmarks.md#memory)
