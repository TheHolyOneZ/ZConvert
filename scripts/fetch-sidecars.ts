import * as crypto from "node:crypto";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { execFileSync } from "node:child_process";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";

const PANDOC_VERSION = "3.6.4";
const SIDECAR = "zconvert-pandoc";
const MIN_BYTES = 1024;

interface Target {
  triple: string;
  archive: string;
  sha256: string;
  binary: string;
}

const TARGETS: Target[] = [
  {
    triple: "x86_64-pc-windows-msvc",
    archive: `pandoc-${PANDOC_VERSION}-windows-x86_64.zip`,
    sha256: "a9e5feb3d56d2fb0e3e765d1c33b8ee6b72e6963d7de31504edeec8cd1be34b1",
    binary: "pandoc.exe",
  },
  {
    triple: "x86_64-unknown-linux-gnu",
    archive: `pandoc-${PANDOC_VERSION}-linux-amd64.tar.gz`,
    sha256: "5def6e1ff535e397becce292ee97767a947306150b9fb1488003b67ac3417c5e",
    binary: "pandoc",
  },
  {
    triple: "aarch64-unknown-linux-gnu",
    archive: `pandoc-${PANDOC_VERSION}-linux-arm64.tar.gz`,
    sha256: "ad5cf63fe0420388d9ec513f02d03e061477b786d11a328164dce8ad7387b8bd",
    binary: "pandoc",
  },
  {
    triple: "aarch64-apple-darwin",
    archive: `pandoc-${PANDOC_VERSION}-arm64-macOS.zip`,
    sha256: "88af17f1885afacb25f70ce4c8c44428feb6da860b6cf690e30da77998456c7f",
    binary: "pandoc",
  },
  {
    triple: "x86_64-apple-darwin",
    archive: `pandoc-${PANDOC_VERSION}-x86_64-macOS.zip`,
    sha256: "35789fb4afc61266b954035059820dd546b10d8f05fef36a8deadffaedffc2b8",
    binary: "pandoc",
  },
];

const BIN_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../src-tauri/binaries");

function hostTriple(): string {
  const arch = process.arch === "arm64" ? "aarch64" : "x86_64";
  if (process.platform === "win32") return `${arch}-pc-windows-msvc`;
  if (process.platform === "darwin") return `${arch}-apple-darwin`;
  return `${arch}-unknown-linux-gnu`;
}

function present(file: string): boolean {
  try {
    return fs.statSync(file).size >= MIN_BYTES;
  } catch {
    return false;
  }
}

async function download(url: string, dest: string): Promise<void> {
  const res = await fetch(url);
  if (!res.ok || !res.body) throw new Error(`HTTP ${res.status} for ${url}`);
  await pipeline(Readable.fromWeb(res.body as never), fs.createWriteStream(dest));
}

function sha256(file: string): string {
  return crypto.createHash("sha256").update(fs.readFileSync(file)).digest("hex");
}

function extract(archive: string, into: string): void {
  if (archive.endsWith(".zip") && process.platform !== "win32") {
    execFileSync("unzip", ["-qo", archive, "-d", into]);
  } else if (process.platform === "win32") {
    execFileSync(path.join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe"), ["-xf", archive, "-C", into]);
  } else {
    execFileSync("tar", ["-xf", archive, "-C", into]);
  }
}

function find(dir: string, name: string): string | null {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      const found = find(full, name);
      if (found) return found;
    } else if (entry.name === name) {
      return full;
    }
  }
  return null;
}

async function fetchTarget(target: Target): Promise<void> {
  const windows = target.triple.includes("windows");
  const dest = path.join(BIN_DIR, `${SIDECAR}-${target.triple}${windows ? ".exe" : ""}`);
  if (present(dest)) {
    console.log(`${path.basename(dest)} is already there`);
    return;
  }

  const work = fs.mkdtempSync(path.join(os.tmpdir(), "zconvert-pandoc-"));
  try {
    const archive = path.join(work, target.archive);
    const url = `https://github.com/jgm/pandoc/releases/download/${PANDOC_VERSION}/${target.archive}`;
    console.log(`Downloading ${target.archive}`);
    await download(url, archive);

    const actual = sha256(archive);
    if (actual !== target.sha256) {
      throw new Error(`Checksum mismatch for ${target.archive}: expected ${target.sha256}, got ${actual}`);
    }

    const unpacked = path.join(work, "unpacked");
    fs.mkdirSync(unpacked);
    extract(archive, unpacked);
    const binary = find(unpacked, target.binary);
    if (!binary) throw new Error(`${target.binary} is missing from ${target.archive}`);

    fs.copyFileSync(binary, dest);
    if (!windows) fs.chmodSync(dest, 0o755);
    console.log(`Wrote ${path.relative(process.cwd(), dest)} (${(fs.statSync(dest).size / 1048576).toFixed(1)} MB)`);
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
}

async function main(): Promise<void> {
  fs.mkdirSync(BIN_DIR, { recursive: true });
  const flag = process.argv.indexOf("--target");
  const wanted = flag > -1 ? process.argv[flag + 1] : hostTriple();
  if (!wanted) throw new Error("--target needs a target triple, for example x86_64-apple-darwin");
  const targets = process.argv.includes("--all") ? TARGETS : TARGETS.filter((t) => t.triple === wanted);
  if (targets.length === 0) {
    throw new Error(`Pandoc ${PANDOC_VERSION} has no build for ${wanted}`);
  }
  for (const target of targets) {
    await fetchTarget(target);
  }
}

main().catch((err: unknown) => {
  console.error(`fetch-sidecars failed: ${err instanceof Error ? err.message : String(err)}`);
  process.exit(1);
});
