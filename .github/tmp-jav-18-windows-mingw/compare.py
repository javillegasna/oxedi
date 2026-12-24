"""TEMPORARY (JAV-18): compare two output folders byte by byte."""
import pathlib
import sys

a, b = (pathlib.Path(p) for p in sys.argv[1:3])
names = sorted({p.name for p in a.iterdir()} | {p.name for p in b.iterdir()})
bad = 0
for name in names:
    left, right = a / name, b / name
    if not left.exists() or not right.exists():
        print(f"MISSING {name}")
        bad += 1
        continue
    # The MSVC host globs with backslashes, the mingw hosts with slashes.
    x, y = (p.read_bytes().replace(b"\\", b"/") for p in (left, right))
    same = x == y
    bad += not same
    if not same:
        for i, (l, r) in enumerate(zip(x.splitlines(), y.splitlines())):
            if l != r:
                print(f"  line {i}:\n    {l!r}\n    {r!r}")
    print(f"{'same' if same else 'DIFF'} {name} ({len(x)} vs {len(y)} bytes)")
print(f"{len(names) - bad} of {len(names)} files identical")
sys.exit(1 if bad else 0)
