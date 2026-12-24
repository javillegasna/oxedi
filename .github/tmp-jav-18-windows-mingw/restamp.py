"""TEMPORARY (JAV-18): copy an extension with another platform in its footer.

The Python DuckDB on Windows is an MSVC build (windows_amd64) and refuses a windows_amd64_mingw
footer, so the SQLLogicTest runner gets the same binary with the platform field rewritten.
"""
import sys

source, target, platform = sys.argv[1:4]
data = bytearray(open(source, "rb").read())
start = len(data) - 512 + 6 * 32
old = bytes(data[start:start + 32]).rstrip(bytes(1)).decode("ascii")
data[start:start + 32] = platform.encode("ascii").ljust(32, bytes(1))
open(target, "wb").write(data)
print(f"restamped {old} -> {platform}: {target}")
