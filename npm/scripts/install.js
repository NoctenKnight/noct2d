#!/usr/bin/env node
"use strict";

const { execFileSync } = require("child_process");
const fs = require("fs");
const https = require("https");
const path = require("path");

const REPO = "noctenknight/noct2d";
const VERSION = require("../package.json").version;

const TARGETS = {
  "darwin-arm64": "aarch64-apple-darwin.tar.gz",
  "darwin-x64": "x86_64-apple-darwin.tar.gz",
  "linux-x64": "x86_64-unknown-linux-gnu.tar.gz",
  "linux-arm64": "aarch64-unknown-linux-gnu.tar.gz",
  "win32-x64": "x86_64-pc-windows-msvc.zip",
};

const key = `${process.platform}-${process.arch}`;
const suffix = TARGETS[key];
if (!suffix) {
  console.error(`Unsupported platform for noct2d prebuilt binary: ${key}`);
  process.exit(1);
}

const url = `https://github.com/${REPO}/releases/download/v${VERSION}/noct2d-${suffix}`;
const binDir = path.join(__dirname, "..", "bin");
const archivePath = path.join(binDir, `noct2d-${suffix}`);
const outBin = path.join(binDir, process.platform === "win32" ? "noct2d-bin.exe" : "noct2d-bin");

function download(targetUrl, dest, redirects = 5) {
  return new Promise((resolve, reject) => {
    https.get(targetUrl, { headers: { "User-Agent": "noct2d-npm" } }, (res) => {
      if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location && redirects > 0) {
        return resolve(download(res.headers.location, dest, redirects - 1));
      }
      if (res.statusCode !== 200) {
        return reject(new Error(`HTTP ${res.statusCode} downloading ${targetUrl}`));
      }
      const file = fs.createWriteStream(dest);
      res.pipe(file);
      file.on("finish", () => file.close(resolve));
      file.on("error", reject);
    }).on("error", reject);
  });
}

(async () => {
  fs.mkdirSync(binDir, { recursive: true });
  await download(url, archivePath);
  if (process.platform === "win32") {
    execFileSync("powershell", ["-NoProfile", "-Command", `Expand-Archive -Force '${archivePath}' '${binDir}'`]);
    fs.renameSync(path.join(binDir, "noct2d.exe"), outBin);
  } else {
    execFileSync("tar", ["-xzf", archivePath, "-C", binDir]);
    fs.renameSync(path.join(binDir, "noct2d"), outBin);
    fs.chmodSync(outBin, 0o755);
  }
  fs.unlinkSync(archivePath);
})();
