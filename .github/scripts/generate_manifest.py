#!/usr/bin/env python3
"""Generate SITUBA update manifest.json and SHA256SUMS.txt from built release assets."""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import sys
from pathlib import Path

PLATFORM_PATTERNS: list[tuple[str, str, str]] = [
    ("android-arm64", "", "-android-arm64-v8a.apk"),
    ("android-x86_64", "", "-android-x86_64.apk"),
    ("windows-x86_64", "", "-windows-x86_64.exe"),
    ("linux-x86_64", "", "-linux-x86_64"),
    ("macos-aarch64", "", "-macos-aarch64.zip"),
    ("macos-x86_64", "", "-macos-x86_64.zip"),
]


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest().lower()


def match_platform(filename: str) -> str | None:
    for platform_key, prefix, suffix in PLATFORM_PATTERNS:
        if filename.startswith(prefix) and filename.endswith(suffix):
            return platform_key
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate SITUBA release manifest.json")
    parser.add_argument("--version", required=True, help="SemVer release version without leading v")
    parser.add_argument("--channel", required=True, choices=["stable", "beta"])
    parser.add_argument("--repo", required=True, help="GitHub repository slug owner/name")
    parser.add_argument("--tag", required=True, help="GitHub Release tag (e.g. v0.2.0)")
    parser.add_argument("--assets-dir", required=True, help="Directory containing built release assets")
    parser.add_argument("--output-manifest", required=True, help="Output path for manifest.json")
    parser.add_argument("--output-sums", required=True, help="Output path for SHA256SUMS.txt")
    parser.add_argument("--notes-file", default="", help="Optional path to release notes markdown/text")
    parser.add_argument("--published-at", default="", help="Optional ISO-8601 UTC timestamp")
    args = parser.parse_args()

    assets_dir = Path(args.assets_dir)
    if not assets_dir.is_dir():
        print(f"Assets directory not found: {assets_dir}", file=sys.stderr)
        return 1

    notes = ""
    if args.notes_file and Path(args.notes_file).is_file():
        notes = Path(args.notes_file).read_text(encoding="utf-8").strip()

    published_at = args.published_at.strip() or (
        dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    )

    discovered: list[Path] = []
    for root, _, files in os.walk(assets_dir):
        for name in sorted(files):
            p = Path(root) / name
            if p.name in {"manifest.json", "SHA256SUMS.txt"}:
                continue
            discovered.append(p)

    discovered.sort(key=lambda p: p.name)

    artifacts: dict[str, dict[str, object]] = {}
    sum_lines: list[str] = []

    for path in discovered:
        digest = sha256_file(path)
        size = path.stat().st_size
        sum_lines.append(f"{digest}  {path.name}")

        platform_key = match_platform(path.name)
        if platform_key is not None:
            artifacts[platform_key] = {
                "filename": path.name,
                "url": f"https://github.com/{args.repo}/releases/download/{args.tag}/{path.name}",
                "sha256": digest,
                "size": size,
            }

    if not artifacts:
        print("Warning: no platform artifacts matched expected naming patterns.", file=sys.stderr)

    manifest = {
        "version": args.version.lstrip("vV"),
        "channel": args.channel,
        "published_at": published_at,
        "notes": notes,
        "mandatory": True,
        "release_url": f"https://github.com/{args.repo}/releases/tag/{args.tag}",
        "artifacts": artifacts,
    }

    out_manifest = Path(args.output_manifest)
    out_manifest.parent.mkdir(parents=True, exist_ok=True)
    out_manifest.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    out_sums = Path(args.output_sums)
    out_sums.parent.mkdir(parents=True, exist_ok=True)
    out_sums.write_text("\n".join(sum_lines) + ("\n" if sum_lines else ""), encoding="utf-8")

    print(f"Generated {out_manifest} with {len(artifacts)} platform artifacts.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
