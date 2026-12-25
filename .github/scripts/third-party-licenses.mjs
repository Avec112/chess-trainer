// Writes public/third-party-licenses.txt, the licenses of the libraries that are
// built into the app on any computer. Run it after changing a dependency.
// Usage: node .github/scripts/third-party-licenses.mjs
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const run = (...args) => execFileSync("cargo", args, { encoding: "utf8", maxBuffer: 2 ** 28 });

const tree = run("tree", "--locked", "-p", "chess-trainer", "-e", "normal", "--target", "all", "--prefix", "none", "--format", "{p}");
const used = new Set(tree.split("\n").map((line) => line.split(" ").slice(0, 2).join(" ")));
const libraries = JSON.parse(run("metadata", "--locked", "--format-version", "1"))
  .packages.filter(({ source, name, version }) => source && used.has(`${name} v${version}`))
  .map((library) => ({ ...library, folder: dirname(library.manifest_path) }));
for (const name of ["svelte", "@tauri-apps/api"]) {
  const folder = join("node_modules", name);
  const { version, license, repository } = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
  libraries.push({ name, version, license, authors: [], repository: repository.url ?? repository, folder });
}

/** The text in the license files of a library. Where it offers a choice that includes MIT, only that one. */
function filedText({ license, folder }) {
  const files = readdirSync(folder, { withFileTypes: true })
    .filter((file) => file.isFile() && /^(licen[sc]e|copying|notice|copyright|unlicense)/i.test(file.name))
    .map((file) => file.name)
    .sort();
  const mit = /\bOR\b|\//.test(license) && !/\bAND\b/.test(license) && files.filter((file) => /mit/i.test(file));
  const chosen = mit?.length ? mit : files;
  return chosen.map((file) => readFileSync(join(folder, file), "utf8").replace(/\r\n/g, "\n").trim()).join("\n\n");
}

function licenseText(library) {
  const { name, license, authors, repository } = library;
  // Some libraries only have the file in another library from the same place.
  const siblings = libraries.filter((other) => other.repository === repository && other.license === license);
  const filed = filedText(library) || siblings.map(filedText).find(Boolean);
  if (filed) return filed;
  // Otherwise, use what the library says about itself.
  const by = authors.length ? `Copyright (c) ${authors.join(", ")}` : `Copyright (c) the authors of ${name}`;
  if (/\bMIT\b/.test(license)) return `${by}\n\n${MIT}`;
  return `${by}\n\nLicensed under ${license}. Source code: ${repository}`;
}

const MIT = readFileSync(join("node_modules", "svelte", "LICENSE.md"), "utf8")
  .replace(/\r\n/g, "\n")
  .replace(/^[\s\S]*?(?=Permission is hereby granted)/, "")
  .trim();

const byText = new Map();
for (const library of libraries) {
  const text = licenseText(library);
  byText.set(text, [...(byText.get(text) ?? []), `${library.name} ${library.version} (${library.license})`]);
}
const sections = [...byText].map(([text, names]) => `${names.sort().join("\n")}\n\n${text}`).sort();
const intro = "Chess Trainer is built with these libraries. Each license applies to the libraries listed above it.";
writeFileSync("public/third-party-licenses.txt", `${[intro, ...sections].join(`\n\n${"=".repeat(72)}\n\n`)}\n`);
console.log(`${libraries.length} libraries, ${byText.size} different texts`);
