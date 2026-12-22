import { spawn } from "node:child_process";
import path from "node:path";
import process from "node:process";

const env = { ...process.env };

if (process.platform === "darwin") {
  const linker = path.resolve("src-tauri/scripts/macos-codesign-linker.sh");
  env.CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER = linker;
  env.CARGO_TARGET_X86_64_APPLE_DARWIN_LINKER = linker;
}

const pnpm = process.platform === "win32" ? "pnpm.cmd" : "pnpm";
const child = spawn(pnpm, ["exec", "tauri", "dev", ...process.argv.slice(2)], {
  stdio: "inherit",
  env,
});

child.on("error", (error) => {
  console.error(error.message);
  process.exit(1);
});

child.on("exit", (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
    return;
  }
  process.exit(code ?? 0);
});
