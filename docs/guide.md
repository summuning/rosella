# Rosella guide

```sh
npm i rosella
```

## Highlight a code block

Use this with a bundler that supports CSS imports. Pass the source text directly. Rosella needs no language name.

```html
<pre><code>const n = 42;</code></pre>
```

```js
import { highlight } from "rosella";
import "rosella/style.css";

const block = document.querySelector("pre code");
block.innerHTML = await highlight(block.textContent);
```

`highlight` escapes the source and adds colored spans. Keep the `<pre>` and `<code>` tags in your page.

## Highlight files once

For a static site or a batch of unrelated files, you can save 7 MiB at startup by skipping the edit snapshot. Set the option before the first call to `highlight` or `parse`.

```js
import { init, highlightSync } from "rosella";

await init({ incremental: false });
const html = highlightSync("const n = 42;");
```

For an editor, keep the default so Rosella can reuse work after a change. [Compare both modes](../benchmarks.md#when-to-turn-off-incremental-highlighting).

## Change the colors

The default theme follows `color-scheme`. Load your overrides after `rosella/style.css`.

```css
pre { color-scheme: light dark; }
.rosella-keyword { color: #bf3989; }
.rosella-comment { font-style: normal; }
```

Plain text inherits the color of the code block. You can also skip the default CSS and style each [token type](api.md#types) yourself.

## Render your own spans

Use `parse` when you want to build the output yourself. Each span gives you a type and two offsets into the original string.

```js
import { parse } from "rosella";

const code = "const n = 42;";
const spans = await parse(code);
const block = document.querySelector("pre code");

block.replaceChildren(...spans.map(({ type, start, end }) => {
	const node = document.createElement("span");
	node.className = "rosella-" + type;
	node.textContent = code.slice(start, end);
	return node;
}));
```

[API reference](api.md) · [Integrations](integrations.md) · [How it works](internals.md) · [Benchmarks](../benchmarks.md)
