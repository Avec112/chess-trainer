// Prints the latest.json that installed apps read to find a newer version.
// Usage: node latest-json.mjs <version> <folder with .sig files>
import { readFileSync } from "node:fs";
import { join } from "node:path";

const [version, signatures] = process.argv.slice(2);

/**
 * Each kind of installed package can only be updated by a package of its own kind.
 * The file names are chosen in .github/workflows/packages.yml.
 */
const PACKAGES = {
  "windows-x86_64-nsis": `chess-trainer_${version}_windows_x64-setup.exe`,
  "darwin-aarch64-app": `chess-trainer_${version}_macos_apple-silicon.app.tar.gz`,
  "darwin-x86_64-app": `chess-trainer_${version}_macos_intel.app.tar.gz`,
  "linux-x86_64-appimage": `chess-trainer_${version}_linux_x64.AppImage`,
  "linux-x86_64-deb": `chess-trainer_${version}_linux_x64.deb`,
};

/** The id of the key that a public key or signature from Tauri belongs to. */
function keyId(encoded) {
  const [, data] = Buffer.from(encoded, "base64").toString().split("\n");
  // Two bytes name the algorithm. The id is the next eight.
  return Buffer.from(data, "base64").subarray(2, 10).toString("hex");
}

const config = new URL("../../src-tauri/tauri.conf.json", import.meta.url);
const { pubkey } = JSON.parse(readFileSync(config, "utf8")).plugins.updater;

const platforms = {};
for (const [platform, file] of Object.entries(PACKAGES)) {
  const signature = readFileSync(join(signatures, `${file}.sig`), "utf8").trim();
  if (keyId(signature) !== keyId(pubkey)) {
    throw new Error(`${file} is signed with another key than the one in tauri.conf.json`);
  }
  const url = `https://github.com/Avec112/chess-trainer/releases/download/v${version}/${file}`;
  platforms[platform] = { url, signature };
}
console.log(JSON.stringify({ version, pub_date: new Date().toISOString(), platforms }, null, 2));
