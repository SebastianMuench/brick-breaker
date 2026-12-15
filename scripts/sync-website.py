#!/usr/bin/env python3
"""Build Seppong and sync its runtime files into the sibling Astro website."""

import argparse
import hashlib
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT.parent / "website"
GAME = SITE / "public/games/pong"
TARGET = "wasm32-unknown-unknown"


def versioned(path: Path, url: str, content: bytes) -> bytes:
    """Change only the cache key in the site's existing loader or iframe."""
    version = hashlib.sha256(content).hexdigest()[:12]
    pattern = re.escape(url) + r"\?v=[\w.-]+(?=['\"])"
    updated, count = re.subn(pattern, f"{url}?v={version}", path.read_bytes().decode())
    if count != 1:
        raise SystemExit(f"Expected one versioned {url} in {path}, found {count}")
    return updated.encode()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="report differences and exit 1 if out of sync, without writing the site",
    )
    args = parser.parse_args()

    loader = GAME / "index.html"
    room = SITE / "src/components/RoomExperience.tsx"
    if not all(p.is_file() for p in (loader, room, GAME / "mq_js_bundle.js")):
        parser.error(f"Cannot find the Seppong integration in {SITE}")

    subprocess.run(
        ["cargo", "build", "--target", TARGET, "--release", "--target-dir", "target"],
        cwd=ROOT,
        check=True,
    )
    wasm = (ROOT / "target" / TARGET / "release/Seppong.wasm").read_bytes()
    # Validate both URLs before touching the site. Preserve its loading and fullscreen code.
    html = versioned(loader, "./Seppong.wasm", wasm)
    component = versioned(room, "/games/pong/index.html", html)
    files = {GAME / "Seppong.wasm": wasm, loader: html, room: component}
    for asset in sorted((ROOT / "assets").rglob("*")):
        if asset.is_file():
            files[GAME / asset.relative_to(ROOT)] = asset.read_bytes()

    changed = [p for p, data in files.items() if not p.exists() or p.read_bytes() != data]
    if not changed:
        print("Website game files are up to date.")
        return 0
    for path in changed:
        print(path.relative_to(SITE), flush=True)
        if not args.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(files[path])
    if args.check:
        return 1
    subprocess.run(["npm", "run", "build"], cwd=SITE, check=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
