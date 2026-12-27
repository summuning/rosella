import { create, TYPES } from "./engine.js";
import wasm from "../model/relaxed.wasm";
import packed from "../model/rosella.weights";

export { TYPES };

let records;
let ready;

async function load() {
  let module;
  try {
    module = await WebAssembly.compile(wasm);
  } catch (error) {
    if (!(error instanceof WebAssembly.CompileError)) throw error;
    const fallback = await import("./simd128.js");
    module = await WebAssembly.compile(fallback.default);
  }
  const weights = Uint8Array.fromBase64
    ? Uint8Array.fromBase64(packed)
    : Uint8Array.from(atob(packed), c => c.charCodeAt(0));
  records = create(module, weights);
}

export function init() {
  return ready ??= load();
}

function run(code) {
  if (!records) throw new Error("Call await init() before using the synchronous API");
  return records(code);
}

export function parseSync(code) {
  const data = run(code);
  const spans = new Array(data.length);
  let start = 0;
  for (let i = 0; i < data.length; i++) {
    const end = data[i] >>> 4;
    spans[i] = { type: TYPES[data[i] & 15], start, end };
    start = end;
  }
  return spans;
}

export async function parse(code) {
  if (!records) await init();
  return parseSync(code);
}

const entities = { "&": "&amp;", "<": "&lt;", ">": "&gt;", "\r": "&#13;" };
const escape = c => entities[c];

// Render directly from the packed records, without allocating span objects.
export function highlightSync(code) {
  const data = run(code);
  let html = "";
  let start = 0;
  for (let i = 0; i < data.length; i++) {
    const type = data[i] & 15;
    const end = data[i] >>> 4;
    const text = code.slice(start, end).replace(/[&<>\r]/g, escape);
    html += type === 0 ? text : `<span class="rosella-${TYPES[type]}">${text}</span>`;
    start = end;
  }
  return html;
}

export async function highlight(code) {
  if (!records) await init();
  return highlightSync(code);
}
