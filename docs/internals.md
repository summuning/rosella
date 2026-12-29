# How Rosella works

Rosella runs a small neural network on the CPU. WebAssembly SIMD lets it process several values per instruction. Highlighting runs on the calling thread, even when you use the async API.

## How Rosella picks a color

1. The scanner splits the source into words and symbols. It records spacing and line breaks.
2. The model uses clues from the tokens to estimate the file type. Short snippets can use a few strong clues.
3. The network reads the tokens backward and forward. Each pass keeps a small state that summarizes the tokens it has seen.
4. The model combines both states with nearby tokens and the file type to predict one of [nine types](api.md#types).
5. Rosella merges adjacent tokens of the same type into spans. The stylesheet assigns colors.

## What happens after an edit

Pass the full source again. Rosella compares it with the previous input and reuses unchanged work. It updates predictions until the new and saved states agree.

Rosella keeps one snapshot in WebAssembly memory. Switching files usually requires a full scan. Version 0.2.0 has no setting to disable the snapshot or clear it manually.

## Limits

Rosella predicts labels without a grammar. It can misclassify ambiguous names and short fragments. Use a parser if you need a syntax tree or syntax errors.

[Memory use](../benchmarks.md#memory) · [Accuracy against Shiki](../benchmarks.md#accuracy-against-shiki) · [API reference](api.md)
