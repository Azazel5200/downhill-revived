#!/usr/bin/env python3
"""Create a metadata-only manifest of the owner's Downhill PS2 disc.

The manifest contains paths, sizes, sectors and SHA-256 digests, never file
payloads. It is useful for planning a regional core (for example SLES_522.02)
without uploading or committing the ISO.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys

from release_compare import Iso

BOOT = re.compile(r"BOOT2?\s*=\s*cdrom0:\\([^;\r\n]+)", re.I)


def digest(iso: Iso, name: str) -> str:
    lsn, size = iso.files[name]
    iso.f.seek(lsn * 2048)
    h = hashlib.sha256()
    remaining = size
    while remaining:
        chunk = iso.f.read(min(remaining, 1 << 20))
        if not chunk:
            raise ValueError(f"ISO truncada mientras se leía {name}")
        h.update(chunk)
        remaining -= len(chunk)
    return h.hexdigest()


def manifest(path: Path) -> dict:
    iso = Iso(path)
    try:
        cnf = iso.read("SYSTEM.CNF").decode("ascii", "replace")
        match = BOOT.search(cnf)
        if not match:
            raise ValueError("SYSTEM.CNF no contiene BOOT2")
        serial = match.group(1).upper()
        if serial not in iso.files:
            raise ValueError(f"BOOT2 apunta a {serial}, pero ese archivo no existe")
        files = [
            {"path": name, "lsn": lsn, "size": size, "sha256": digest(iso, name)}
            for name, (lsn, size) in sorted(iso.files.items())
        ]
        return {
            "format": "downhill-disc-manifest-v1",
            "serial": serial,
            "system_cnf": cnf,
            "iso_size": path.stat().st_size,
            "files": files,
        }
    finally:
        iso.f.close()


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("iso", type=Path)
    parser.add_argument("-o", "--output", type=Path, help="archivo JSON; por defecto stdout")
    args = parser.parse_args(argv)
    try:
        result = json.dumps(manifest(args.iso), indent=2, ensure_ascii=False) + "\n"
    except (OSError, ValueError) as error:
        parser.error(str(error))
    if args.output:
        args.output.write_text(result, encoding="utf-8")
        print(f"Manifiesto escrito: {args.output}")
    else:
        sys.stdout.write(result)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
