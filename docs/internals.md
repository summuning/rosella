# How Rosella works

Rosella runs a small neural network on the CPU. WebAssembly SIMD lets it process several values per instruction. Highlighting runs on the calling thread, even when you use the async API.

## How Rosella picks a color

1. The scanner splits the source into words and symbols. It records spacing and line breaks.
2. The model uses clues from the tokens to estimate the file type. Short snippets can use a few strong clues.
3. The network reads the tokens backward and forward. Each pass keeps a small state that summarizes the tokens it has seen.
4. The model combines both states with nearby tokens and the file type to predict one of [nine types](api.md#types).
5. Rosella merges adjacent tokens of the same type into spans. The stylesheet assigns colors.

## What happens after an edit

Pass the full source again. By default, Rosella compares it with the previous input and reuses unchanged work. It updates predictions until the new and saved states agree.

During initialization, Rosella reserves space for one snapshot in WebAssembly memory before the input buffer. It can reuse source text up to 1 MiB and predictions for up to 524,288 tokens. Switching files usually requires a full scan.

With [`init({ incremental: false })`](api.md#initialization), the input buffer starts directly after the engine. Rosella skips the snapshot allocation, tokenizes the full source and runs both passes on every call. The forward pass reuses temporary token storage for its results.

Skipping the snapshot saves 6.5 MiB. Rosella also reserves 0.5 MiB less scratch space at startup. [See how memory grows with input size](../benchmarks.md#memory).

## Limits

Rosella predicts labels without a grammar. It can misclassify ambiguous names and short fragments. Use a parser if you need a syntax tree or syntax errors.

Our [accuracy tests](../benchmarks.md#accuracy-against-shiki) compare Rosella’s predictions with Shiki 4.8.3 at token starts. Updating Shiki can change that score even when Rosella’s predictions stay the same.

[Memory use](../benchmarks.md#memory) · [Tested versions](../benchmarks.md#tested-versions-and-results) · [API reference](api.md)
