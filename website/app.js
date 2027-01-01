const REPO = "GlitchClyde/QuickScan";
const RELEASES_API = `https://api.github.com/repos/${REPO}/releases/latest`;
const RELEASES_PAGE = `https://github.com/${REPO}/releases`;

function detectOS() {
  const ua = navigator.userAgent.toLowerCase();
  if (ua.includes("win")) return "windows";
  if (ua.includes("mac")) return "macos";
  if (ua.includes("linux")) return "linux";
  return null;
}

function highlightOS(os) {
  if (!os) return;
  const card = document.getElementById(`card-${os}`);
  if (!card) return;
  card.classList.add("recommended");
  const pill = card.querySelector(".detected-pill");
  if (pill) pill.hidden = false;
}

function formatBytes(bytes) {
  if (!bytes || Number.isNaN(bytes)) return "";
  const mb = bytes / (1024 * 1024);
  return `${mb.toFixed(1)} MB`;
}

function labelForAsset(name) {
  const lower = name.toLowerCase();
  if (lower.endsWith(".exe")) return { os: "windows", label: "Windows Installer (.exe)" };
  if (lower.endsWith(".msi")) return { os: "windows", label: "Windows MSI (.msi)" };
  if (lower.endsWith(".dmg")) {
    const isArm = lower.includes("aarch64") || lower.includes("arm64");
    return { os: "macos", label: isArm ? "macOS Apple Silicon (.dmg)" : "macOS Intel (.dmg)" };
  }
  if (lower.endsWith(".appimage")) return { os: "linux", label: "Linux AppImage (.AppImage)" };
  if (lower.endsWith(".deb")) return { os: "linux", label: "Linux Debian/Ubuntu (.deb)" };
  if (lower.endsWith(".rpm")) return { os: "linux", label: "Linux Fedora/RHEL (.rpm)" };
  return null;
}

function renderButtons(groupedAssets) {
  ["windows", "macos", "linux"].forEach((os) => {
    const container = document.getElementById(`links-${os}`);
    const assets = groupedAssets[os];
    if (!container || !assets || assets.length === 0) return;

    container.innerHTML = "";
    assets.forEach((asset, index) => {
      const a = document.createElement("a");
      a.href = asset.browser_download_url;
      a.className = `btn ${index === 0 ? "btn-primary" : "btn-secondary"}`;
      a.setAttribute("aria-label", `Download ${asset.label} (${formatBytes(asset.size)})`);

      const textSpan = document.createElement("span");
      textSpan.textContent = asset.label;

      const sizeSpan = document.createElement("span");
      sizeSpan.className = "btn-size";
      sizeSpan.textContent = formatBytes(asset.size);

      a.append(textSpan, sizeSpan);
      container.appendChild(a);
    });
  });
}

async function loadLatestRelease() {
  const statusEl = document.getElementById("release-status");
  try {
    const res = await fetch(RELEASES_API, {
      headers: { Accept: "application/vnd.github+json" },
    });

    if (res.status === 404) {
      statusEl.textContent = "First release coming soon — check GitHub for progress.";
      return;
    }
    if (!res.ok) throw new Error(`HTTP ${res.status}`);

    const release = await res.json();
    const grouped = { windows: [], macos: [], linux: [] };

    for (const asset of release.assets || []) {
      const meta = labelForAsset(asset.name);
      if (meta) grouped[meta.os].push({ ...asset, label: meta.label });
    }

    renderButtons(grouped);
    statusEl.innerHTML = `Latest version: <strong>${release.tag_name}</strong>`;
  } catch {
    statusEl.innerHTML = `Could not fetch release info automatically. <a href="${RELEASES_PAGE}">Open GitHub Releases</a>.`;
  }
}

highlightOS(detectOS());
loadLatestRelease();
