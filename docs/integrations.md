# Rosella integrations

Install Rosella with `npm i rosella`. Load `rosella/style.css` once in your app for the default colors. The `incremental` option requires the build from this branch. The published 0.2.1 build always saves a snapshot.

## Browser without a bundler

Extract the [browser build](https://github.com/summuning/rosella/releases/download/v0.2.1/rosella-0.2.1-browser.zip) beside your HTML file. Serve the folder over HTTP. Keep `simd128.js` next to `index.js`.

```html
<link rel="stylesheet" href="./rosella-0.2.1/style.css">
<pre><code>const n = 42;</code></pre>
<script type="module">
	import { highlight } from "./rosella-0.2.1/index.js";

	const block = document.querySelector("pre code");
	block.innerHTML = await highlight(block.textContent);
</script>
```

## Node.js

Save as `highlight.mjs` and run `node highlight.mjs`. On this branch, skipping the snapshot saves [7 MiB at startup](../benchmarks.md#memory) for one-off files.

```js
import { init, highlight } from "rosella";

await init({ incremental: false });
const html = await highlight("const n = 42;");
console.log(`<pre><code>${html}</code></pre>`);
```

## React, Vue and Svelte

Run this once in your app entry point before rendering any of the components below. Keep the default for live edits. For read-only pages, [choose the mode](api.md#initialization) here because later calls cannot change it.

```js
import { init } from "rosella";
import "rosella/style.css";

await init();
```

Pass the original source as `code`. Only insert HTML returned by `highlightSync`.

### React

```jsx
import { highlightSync } from "rosella";

export function Code({ code }) {
	const html = highlightSync(code);
	return <pre><code dangerouslySetInnerHTML={{ __html: html }} /></pre>;
}
```

### Vue 3

```vue
<script setup>
import { highlightSync } from "rosella";
defineProps({ code: { type: String, required: true } });
</script>

<template>
	<pre><code v-html="highlightSync(code)"></code></pre>
</template>
```

### Svelte 5

```svelte
<script>
	import { highlightSync } from "rosella";
	let { code } = $props();
</script>

<pre><code>{@html highlightSync(code)}</code></pre>
```

## Markdown

Install `markdown-it` with `npm i markdown-it`. Its highlight callback runs synchronously.

```js
import MarkdownIt from "markdown-it";
import { init, highlightSync } from "rosella";

await init();
const md = new MarkdownIt({ highlight: highlightSync });
const html = md.render("~~~js\nconst n = 42;\n~~~");
```

[Guide](guide.md) · [API reference](api.md)
