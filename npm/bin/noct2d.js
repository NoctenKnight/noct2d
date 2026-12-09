#!/usr/bin/env node
"use strict";

const { spawnSync } = require("child_process");
const fs = require("fs");
const path = require("path");

const binName = process.platform === "win32" ? "noct2d-bin.exe" : "noct2d-bin";
const binPath = path.join(__dirname, binName);

if (!fs.existsSync(binPath)) {
  console.error("noct2d binary not found. Re-run `npm rebuild noct2d` or install via `cargo install noct2d`.");
  process.exit(1);
}

const res = spawnSync(binPath, process.argv.slice(2), { stdio: "inherit" });
process.exit(res.status ?? 1);
