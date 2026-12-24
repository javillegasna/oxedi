"""TEMPORARY (JAV-18): print the DuckDB footer and the PE imports of an extension binary."""
import sys

import pefile

path = sys.argv[1]
data = open(path, "rb").read()
footer = data[-512:]
names = ["FIELD8", "FIELD7", "FIELD6", "abi_type", "extension_version", "duckdb_version", "platform", "signature"]
for i, name in enumerate(names):
    print(f"footer {name:18} = {footer[i * 32:(i + 1) * 32].rstrip(bytes(1)).decode('ascii', 'replace')!r}")
print(f"size = {len(data)} bytes")
pe = pefile.PE(data=data, fast_load=False)
print(f"machine = {hex(pe.FILE_HEADER.Machine)}")
print(f"linker version = {pe.OPTIONAL_HEADER.MajorLinkerVersion}.{pe.OPTIONAL_HEADER.MinorLinkerVersion}")
print("sections =", [s.Name.rstrip(bytes(1)).decode() for s in pe.sections])
for entry in getattr(pe, "DIRECTORY_ENTRY_IMPORT", []):
    print(f"imports {entry.dll.decode()} ({len(entry.imports)} symbols)")
exports = [e.name.decode() for e in pe.DIRECTORY_ENTRY_EXPORT.symbols if e.name]
print(f"exports ({len(exports)}) = {exports[:20]}")
