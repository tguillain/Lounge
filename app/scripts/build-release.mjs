import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

// Builds this computer's release of Lounge, signed for the updater: the
// Windows installer on a PC, the Mac app (and a disk image) on a Mac. The
// release's latest.json lists every platform, so each build adds its own entry
// to the one already published for this version, in whichever order they run.

const appDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const tauriDir = join(appDir, "src-tauri");
const keyPath = process.env.LOUNGE_SIGNING_KEY ?? join(homedir(), ".tauri", "lounge.key");
const downloadBase = process.env.LOUNGE_DOWNLOAD_BASE ?? "https://github.com/tguillain/lounge/releases/download";

const config = JSON.parse(readFileSync(join(tauriDir, "tauri.conf.json"), "utf8"));
const version = config.version;
const bundleRoot = join(tauriDir, "target", "release", "bundle");

const targets = {
  win32: () => {
    const installer = `${config.productName}_${version}_x64-setup.exe`;
    const dir = join(bundleRoot, "nsis");
    return { bundles: "nsis", platform: "windows-x86_64", dir, update: installer, uploads: [installer] };
  },
  darwin: () => {
    const arch = process.arch === "arm64" ? "aarch64" : "x64";
    const dir = join(bundleRoot, "macos");
    const archive = `${config.productName}_${version}_${arch}.app.tar.gz`;
    const image = join("..", "dmg", `${config.productName}_${version}_${arch}.dmg`);
    const platform = arch === "aarch64" ? "darwin-aarch64" : "darwin-x86_64";
    return { bundles: "app,dmg", platform, dir, update: archive, uploads: [archive, image], builtArchive: `${config.productName}.app.tar.gz` };
  },
};

const target = targets[process.platform]?.();
if (!target) {
  console.error(`Lounge releases are built on Windows or macOS, not ${process.platform}.`);
  process.exit(1);
}
if (!existsSync(keyPath)) {
  console.error(`No signing key at ${keyPath}. Updates must be signed with the key whose public half is in tauri.conf.json.`);
  process.exit(1);
}

const tauriCli = join(appDir, "node_modules", "@tauri-apps", "cli", "tauri.js");
// Signs the update archives, as the release workflow does with the same file.
const signUpdates = join(tauriDir, "tauri.release.conf.json");
const build = spawnSync(process.execPath, [tauriCli, "build", "--bundles", target.bundles, "--config", signUpdates, ...process.argv.slice(2)], {
  cwd: appDir,
  stdio: "inherit",
  env: {
    ...process.env,
    TAURI_SIGNING_PRIVATE_KEY: readFileSync(keyPath, "utf8").trim(),
    TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? "",
  },
});
if (build.status !== 0) {
  process.exit(build.status ?? 1);
}

// The Mac build names its update archive after the app alone; the release
// needs the version and architecture in it, as the Windows installer has.
if (target.builtArchive) {
  copyFileSync(join(target.dir, target.builtArchive), join(target.dir, target.update));
  copyFileSync(join(target.dir, `${target.builtArchive}.sig`), join(target.dir, `${target.update}.sig`));
}

const signaturePath = join(target.dir, `${target.update}.sig`);
if (!existsSync(signaturePath)) {
  console.error(`The build did not produce ${signaturePath}.`);
  process.exit(1);
}

// A draft release's files can't be downloaded anonymously, so the GitHub CLI
// reads the manifest first; the public download serves a published release.
const publishedManifest = async () => {
  const viaCli = spawnSync("gh", ["release", "download", `v${version}`, "--pattern", "latest.json", "--output", "-"], {
    cwd: appDir,
    encoding: "utf8",
  });
  if (viaCli.status === 0 && viaCli.stdout.trim()) {
    return JSON.parse(viaCli.stdout);
  }
  const response = await fetch(`${downloadBase}/v${version}/latest.json`);
  return response.ok ? response.json() : null;
};

const published = async () => {
  try {
    const manifest = await publishedManifest();
    return manifest?.version === version ? (manifest.platforms ?? {}) : {};
  } catch {
    return {};
  }
};

const others = await published();
const manifest = {
  version,
  pub_date: new Date().toISOString(),
  platforms: {
    ...others,
    [target.platform]: {
      signature: readFileSync(signaturePath, "utf8").trim(),
      url: `${downloadBase}/v${version}/${target.update}`,
    },
  },
};
const manifestPath = join(target.dir, "latest.json");
writeFileSync(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);

const files = [...target.uploads.map((file) => join(target.dir, file)), manifestPath];
console.log(`\nlatest.json lists: ${Object.keys(manifest.platforms).join(", ")}`);
console.log(`Upload these files to the v${version} release (latest.json replaces the one there):`);
for (const file of files) {
  console.log(`  ${file}`);
}
console.log(`\n  gh release upload v${version} --clobber ${files.map((file) => JSON.stringify(file)).join(" ")}`);
