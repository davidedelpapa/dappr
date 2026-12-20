"""Writes the benchmark's data: made-up crates, the same every time.

    python3 make_data.py OUT_DIR [ROWS ...]

writes OUT_DIR/crates-ROWS.csv for each size (10000, 50000 and 200000 by
default), with the columns crate, category, downloads, versions, updated.
Only the standard library, and a fixed seed, so every machine and every
run gets the same files.
"""

import random
import sys
from pathlib import Path

PARTS = (
    "tokio serde async rust fast tiny web data json http log rand num crypto "
    "image sql test cli proc macro io net time str vec map graph geo math wasm "
    "byte hash file path term color zip yaml toml xml text font audio gpu"
).split()
SUFFIXES = ["", "-core", "-derive", "-utils", "-rs", "-macros", "-impl", "-sys",
            "-cli", "-lite", "2", "-ext", "-async", "-types"]
CATEGORIES = ["Asynchronous", "Command line", "Cryptography", "Data structures",
              "Database", "Encoding", "Graphics", "Mathematics", "Networking",
              "Parsing", "Testing", "Web programming"]


def write(path: Path, rows: int) -> None:
    rng = random.Random(rows)
    seen = set()
    lines = ["crate,category,downloads,versions,updated"]
    for _ in range(rows):
        name = rng.choice(PARTS) + rng.choice(["", "-", "_"]) + rng.choice(PARTS) + rng.choice(SUFFIXES)
        while name in seen:
            name += str(rng.randint(0, 9))
        seen.add(name)
        category = rng.choice(CATEGORIES)
        downloads = int(rng.lognormvariate(9, 2.5))
        versions = 1 + int(rng.expovariate(1 / 12))
        updated = f"20{rng.randint(15, 26)}-{rng.randint(1, 12):02}-{rng.randint(1, 28):02}"
        lines.append(f"{name},{category},{downloads},{versions},{updated}")
    path.write_text("\n".join(lines) + "\n")


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for rows in [int(n) for n in sys.argv[2:]] or [10_000, 50_000, 200_000]:
        write(out / f"crates-{rows}.csv", rows)


if __name__ == "__main__":
    main()
