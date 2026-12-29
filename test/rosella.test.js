import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { highlight, highlightSync, init, parse, parseSync, TYPES } from "rosella";

const code = 'const bird = "Rosella";';
const cases = [
  code, "n=>n?n*f(n-1):1", "def f(n):return n*f(n-1)if n else 1",
  'fn main(){println!("🦜");}', "const id=<T,>(x:T)=>x", "x=1\n# こんにちは",
];

test("async calls share initialization and enable the sync API", async () => {
  assert.throws(() => parseSync(code), /init/);
  assert.throws(() => highlightSync(code), /init/);
  const [html, spans] = await Promise.all([highlight(code), parse(code)]);
  assert.equal(init(), init());
  assert.deepEqual(spans, parseSync(code));
  assert.equal(html, highlightSync(code));
  assert.deepEqual(spans.map(s => s.type), ["keyword", "plain", "operator", "string", "operator"]);
  assert.match(html, /<span class="rosella-string">"Rosella"<\/span>/);
});

test("empty and blank input", async () => {
  assert.deepEqual(await parse(""), []);
  assert.equal(await highlight(""), "");
  assert.deepEqual(await parse(" \t\n"), [{ type: "plain", start: 0, end: 3 }]);
});

test("spans cover the original UTF-16 text across block and memory boundaries", async () => {
  await init();
  for (const input of [...cases, "x".repeat(63) + "🦜", "ñ𝑥\u0301 + 中\0\r\n", "a\ud800\n",
    " ".repeat(65) + "🦜", code.repeat(16000), "name".repeat(80000)]) {
    let end = 0;
    let previous;
    for (const span of parseSync(input)) {
      assert.equal(span.start, end);
      assert.ok(span.end > end && span.end <= input.length);
      assert.ok(TYPES.includes(span.type));
      assert.notEqual(previous, span.type);
      assert.doesNotMatch(input.slice(end, span.end), /^[\udc00-\udfff]|[\ud800-\udbff]$/);
      end = span.end;
      previous = span.type;
    }
    assert.equal(end, input.length);
  }
});

test("highlight escapes markup and preserves literal entities", async () => {
  const input = '</code><script>alert("🦜")</script>\r\nif (a < b && c > d) &lt;';
  const html = await highlight(input);
  const text = html.replace(/<span class="rosella-\w+">|<\/span>/g, "");
  assert.ok(!/[<>]/.test(text));
  assert.equal(text.replaceAll("&#13;", "\r").replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">").replaceAll("&amp;", "&"), input);
});

test("non-string input fails before inference", async () => {
  await assert.rejects(parse(null), TypeError);
  await assert.rejects(highlight(42), TypeError);
});

test("the fallback validates with Relaxed SIMD disabled", () => {
  execFileSync(process.execPath, [
    "node_modules/binaryen/bin/wasm-opt", "model/simd128.wasm",
    "--all-features", "--disable-relaxed-simd", "--quiet",
  ], { cwd: new URL("../", import.meta.url) });
});

test("both SIMD engines produce identical spans across inputs and edits", async t => {
  await init();
  const compile = WebAssembly.compile;
  const mock = t.mock.method(WebAssembly, "compile", compile);
  mock.mock.mockImplementationOnce(async () => {
    throw new WebAssembly.CompileError("Relaxed SIMD unavailable");
  });
  const fallback = await import("../dist/index.js?fallback");
  for (const input of [...cases, ...edits()]) {
    assert.deepEqual(await fallback.parse(input), parseSync(input));
    assert.equal(await fallback.highlight(input), highlightSync(input));
  }
  assert.equal(mock.mock.callCount(), 2);
  const compiled = mock.mock.calls[1].arguments[0];
  assert.deepEqual(Buffer.from(compiled), readFileSync(new URL("../model/simd128.wasm", import.meta.url)));
});

test("every styled token has a rule in the optional theme", () => {
  const css = readFileSync(new URL(import.meta.resolve("rosella/style.css")), "utf8");
  for (const type of TYPES.slice(1)) assert.ok(css.includes(".rosella-" + type));
});

function edits() {
  const original = 'const bird = "Rosella";\n'.repeat(32);
  const middle = original.length / 2;
  const insert = text => original.slice(0, middle) + text + original.slice(middle);
  return [
    original,
    insert('let colour = "🦜 & <red>";\n'),
    insert("/*"),
    "// " + original,
    original.slice(0, -5),
    original,
  ];
}

test("incremental edits match a fresh engine, including shifted UTF-16 offsets", async () => {
  await init();
  for (const [i, source] of edits().entries()) {
    const fresh = await import(`../dist/index.js?edit=${i}`);
    const expected = await fresh.parse(source);
    const spans = parseSync(source);
    assert.deepEqual(spans, expected);
    assert.equal(highlightSync(source), fresh.highlightSync(source));
    spans[0].end = -1;
    assert.deepEqual(parseSync(source), expected);
  }
});

for (const fallback of [false, true]) {
  test(`optional snapshot with ${fallback ? "standard" : "preferred"} SIMD`, async t => {
    const compile = t.mock.method(WebAssembly, "compile");
    const grow = t.mock.method(WebAssembly.Memory.prototype, "grow");
    async function load(incremental) {
      if (fallback) compile.mock.mockImplementationOnce(async () => {
        throw new WebAssembly.CompileError("Relaxed SIMD unavailable");
      });
      const api = await import(`../dist/index.js?fallback=${fallback}&incremental=${incremental}`);
      const ready = incremental ? api.init() : api.init({ incremental: false });
      assert.equal(api.init({ incremental: !incremental }), ready);
      await ready;
      assert.equal(api.init({ incremental: !incremental }), ready);
      return { api, memory: grow.mock.calls.at(-1).this };
    }

    const on = await load(true);
    const off = await load(false);
    const mib = 1 << 20;
    assert.ok(off.memory.buffer.byteLength < 7 * mib);
    assert.ok(on.memory.buffer.byteLength - off.memory.buffer.byteLength >= 7 * mib);

    const large = "let a = 123;\n".padEnd(256).repeat(4097);
    for (const source of [code.repeat(32), large, "+-".repeat(530000)]) {
      const middle = source.length >> 1;
      const edited = source.slice(0, middle) + ' "🦜" ' + source.slice(middle);
      for (const method of ["parseSync", "highlightSync"]) {
        for (const input of [source, source, edited]) {
          assert.deepEqual(off.api[method](input), on.api[method](input));
        }
      }
    }
  });
}
