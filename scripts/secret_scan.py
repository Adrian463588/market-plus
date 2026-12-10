#!/usr/bin/env python3
"""Lightweight repository secret scanner for local/CI verification."""
from __future__ import annotations

import os
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
IGNORE_DIRS = {
    ".git",
    "node_modules",
    "target",
    "build",
    "dist",
    ".venv",
    "research",
    ".gradle",
    "__pycache__",
}
SKIP_EXTS = {
    ".png",
    ".jpg",
    ".jpeg",
    ".ico",
    ".exe",
    ".apk",
    ".so",
    ".dll",
    ".woff2",
    ".pdf",
    ".zip",
}
PATTERNS = [
    ("PRIVATE KEY", re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH |PGP )?PRIVATE KEY-----")),
    ("AWS ACCESS KEY", re.compile(r"\bAKIA[0-9A-Z]{16}\b")),
    ("GITHUB TOKEN", re.compile(r"\b(?:ghp|gho|ghu|ghs|ghr)_[A-Za-z0-9]{36,}\b")),
    ("GENERIC BEARER SECRET", re.compile(r"(?i)authorization\s*:\s*['\"]bearer\s+[A-Za-z0-9._-]{20,}['\"]")),
]

hits: list[str] = []
for dirpath, dirnames, filenames in os.walk(ROOT, topdown=True):
    dirnames[:] = [d for d in dirnames if d not in IGNORE_DIRS]
    for name in filenames:
        if name == "secret_scan.py":
            continue
        path = pathlib.Path(dirpath) / name
        if path.suffix.lower() in SKIP_EXTS:
            continue
        try:
            text = path.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for label, pattern in PATTERNS:
            if pattern.search(text):
                hits.append(f"{path.relative_to(ROOT)}: {label}")
                break

if hits:
    print("secret_scan: FAIL")
    for hit in hits:
        print(" -", hit)
    sys.exit(1)

print("secret_scan: PASS (0 secret patterns matched)")
