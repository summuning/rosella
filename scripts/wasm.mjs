// Rebuild both engines after a Rust change. Normal npm builds use model/*.wasm.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { parseEnv } from "node:util";

const config = parseEnv(readFileSync("model/config", "utf8"));
const target = "wasm32-unknown-unknown";

for (const [name, features] of [
  ["relaxed", "+simd128,+relaxed-simd"],
  ["simd128", "+simd128"],
]) {
  execFileSync("cargo", ["build", "--release", "--target", target], {
    cwd: "engine",
    stdio: "inherit",
    env: {
      ...process.env,
      ...config,
      // The engine uses #[optimize(size)] on cold paths.
      RUSTC_BOOTSTRAP: "rosella",
      RUSTFLAGS: `-Ctarget-feature=${features} -Cno-vectorize-loops -Cno-vectorize-slp`,
    },
  });
  execFileSync(process.execPath, [
    "node_modules/binaryen/bin/wasm-opt", "-O3", "--enable-simd",
    name === "relaxed" ? "--enable-relaxed-simd" : "--disable-relaxed-simd",
    "--enable-bulk-memory", "--enable-nontrapping-float-to-int",
    "--enable-sign-ext", "--enable-mutable-globals",
    `engine/target/${target}/release/rosella.wasm`, "-o", `model/${name}.wasm`,
  ], { stdio: "inherit" });
}
