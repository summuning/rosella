import { copyFileSync, readFileSync } from "node:fs";
import { build } from "esbuild";

// WebAssembly has many control bytes. Shift them into printable characters
// so the JS string needs fewer escapes and compresses well with Brotli.
const inlineWasm = {
  name: "inline-wasm",
  setup(builder) {
    builder.onLoad({ filter: /\.wasm$/ }, ({ path }) => {
      const bytes = readFileSync(path);
      const mask = 111;
      const text = bytes.map(byte => byte ^ mask).toString("latin1");
      return {
        contents: `
          const text = ${JSON.stringify(text)};
          const bytes = new Uint8Array(text.length);
          for (let i = 0; i < bytes.length; i++) bytes[i] = text.charCodeAt(i) ^ ${mask};
          export default bytes;
        `,
      };
    });
  },
};

await build({
  entryPoints: ["src/index.js", "src/simd128.js"],
  outdir: "dist",
  format: "esm",
  platform: "neutral",
  target: "es2022",
  bundle: true,
  minify: true,
  charset: "utf8",
  loader: { ".weights": "base64" },
  plugins: [inlineWasm],
  external: ["./simd128.js"],
});
for (const file of ["index.d.ts", "style.css"]) copyFileSync("src/" + file, "dist/" + file);
