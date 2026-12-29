import { create } from "./engine.js";
import wasm from "../model/relaxed.wasm";
import packed from "../model/rosella.weights";

const labels = [
  "plain", "comment", "string", "number", "keyword",
  "type", "function", "constant", "operator",
];
export const TYPES = Object.freeze(labels.slice());

let records;
let ready;

async function load(incremental) {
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
  records = create(module, weights, incremental);
}

export function init(options) {
  return ready ??= load(options?.incremental !== false);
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
    const record = data[i];
    const end = record >>> 4;
    spans[i] = { type: labels[record & 15], start, end };
    start = end;
  }
  return spans;
}

export async function parse(code) {
  if (!records) await init();
  return parseSync(code);
}

const entities = { "&": "&amp;", "<": "&lt;", ">": "&gt;", "\r": "&#13;" };
const tags = labels.map(type => `<span class="rosella-${type}">`);

// Escape only the characters that need it, scanning once across all spans.
export function highlightSync(code) {
  const data = run(code);
  const escape = /[&<>\r]/g;
  let next = escape.exec(code);
  let html = "";
  let start = 0;
  for (let i = 0; i < data.length; i++) {
    const record = data[i];
    const end = record >>> 4;
    const type = record & 15;
    if (type) html += tags[type];
    while (next && next.index < end) {
      html += code.slice(start, next.index) + entities[next[0]];
      start = next.index + 1;
      next = escape.exec(code);
    }
    html += code.slice(start, end);
    if (type) html += "</span>";
    start = end;
  }
  return html;
}

export async function highlight(code) {
  if (!records) await init();
  return highlightSync(code);
}
