export const TYPES = Object.freeze([
  "plain", "comment", "string", "number", "keyword",
  "type", "function", "constant", "operator",
]);

const encoder = new TextEncoder();
const page = 65536;
const maxBytes = (1 << 28) - 1; // Four bits of each 32-bit record store its type.

export function create(module, weights) {
  const wasm = new WebAssembly.Instance(module).exports;
  const engine = wasm.engine();
  const heap = wasm.heap();
  function reserve(end) {
    const extra = end - wasm.memory.buffer.byteLength;
    if (extra > 0) wasm.memory.grow(Math.ceil(extra / page));
  }

  // install() unpacks the weights once. Reuse the scratch space for input.
  const work = (heap + weights.length + 15) & ~15;
  reserve(work + 40 * page);
  new Uint8Array(wasm.memory.buffer, heap, weights.length).set(weights);
  wasm.install(heap, work);

  // The scanner reads whole 64-byte blocks on either side of the text.
  const base = heap + 64;
  return function records(code) {
    if (typeof code !== "string") throw new TypeError("Expected a string");
    if (code.length > maxBytes) throw new RangeError("Source exceeds 256 MiB");
    const room = Math.min(3 * code.length, maxBytes);
    reserve(base + room);
    const input = new Uint8Array(wasm.memory.buffer, base, room);
    const { read, written } = encoder.encodeInto(code, input);
    if (read !== code.length) throw new RangeError("Source exceeds 256 MiB");

    const out = (base + written + 128 + 15) & ~15;
    reserve(out + 8 * (written + 80));
    const count = wasm.run(engine, base, written, out);
    if (written !== code.length) wasm.utf16(base, out, count);

    // Each entry is (exclusive end << 4) | type. Valid until the next call.
    return new Uint32Array(wasm.memory.buffer, out, count);
  };
}
