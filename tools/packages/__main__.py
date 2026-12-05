"""The command: pyx12 maps in, oxedi packages out.

    python3 -B -m tools.packages --maps DIR --map FILE [--map FILE ...] --out DIR [--supplement FILE ...]

`--map` names a map file inside `--maps`, which also holds `dataele.xml` and `codes.xml`. It
writes the dictionary of the maps' release and, per map, its transaction set and guide, then
prints one line per finding and their count. Findings do not fail the command; an error exits 2
with its text. An error in the maps or a supplement writes nothing; one while writing leaves the
packages written before it."""

import argparse
import pathlib
import sys
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from itertools import zip_longest

from .dictionary import dictionary
from .emit import emit
from .findings import Finding
from .guide import guide
from .maps.codes import read_code_sets
from .maps.dataele import read_data_elements
from .maps.errors import MapError
from .maps.reader import read_map
from .model import Dictionary, Guide, Header, PackageError, TransactionSet
from .supplement import apply, read_supplement
from .transaction_set import transaction_set

ERROR = 2


@dataclass(frozen=True, slots=True)
class Arguments:
    maps: pathlib.Path
    names: tuple[str, ...]
    out: pathlib.Path
    supplements: tuple[pathlib.Path, ...]


def _arguments(argv: Sequence[str]) -> Arguments:
    parser = argparse.ArgumentParser(prog="python3 -B -m tools.packages", description="pyx12 maps in, oxedi packages out")
    parser.add_argument("--maps", type=pathlib.Path, required=True, help="the folder of the maps, dataele.xml and codes.xml")
    parser.add_argument("--map", action="append", required=True, dest="names", help="a map file in --maps")
    parser.add_argument("--out", type=pathlib.Path, required=True, help="the folder the packages are written under")
    parser.add_argument("--supplement", action="append", default=[], type=pathlib.Path, help="a supplement file")
    given = parser.parse_args(argv)
    return Arguments(given.maps, tuple(given.names), given.out, tuple(given.supplement))


@dataclass
class _Packages:
    """The generated packages' texts by id, each with the map that gave it."""

    texts: dict[str, str] = field(default_factory=dict)
    sources: dict[str, str] = field(default_factory=dict)

    def add(self, map_name: str, header: Header, spec: Dictionary | TransactionSet | Guide) -> None:
        """Keeps the package; one already held under its id is kept once when its text is equal,
        and two texts that differ are refused at their first differing line."""
        key = str(header.id)
        text = emit(header, spec)
        held = self.texts.setdefault(key, text)
        if held == text:
            self.sources.setdefault(key, map_name)
            return
        line, first, second = _first_difference(held, text)
        raise PackageError(
            f"package {key}",
            f"the maps {self.sources[key]} and {map_name} both give it and they differ at line {line}: {first} against {second}",
            "give one of these maps per run, and run the tool once more for the other",
        )


def _first_difference(first: str, second: str) -> tuple[int, str, str]:
    """The 1-based number of the first line two texts differ at, and each text's line there
    (`<end of text>` for the one that ends first)."""
    ended = "<end of text>"
    lines = zip_longest(first.splitlines(), second.splitlines(), fillvalue=ended)
    return next((number, one, other) for number, (one, other) in enumerate(lines, 1) if one != other)


def _generate(args: Arguments) -> tuple[dict[str, str], list[Finding]]:
    """Every package's text by id, and the findings in the order they were found."""
    models = [read_map(args.maps / name) for name in args.names]
    base, found = dictionary(models, read_data_elements(args.maps / "dataele.xml"))
    code_sets = read_code_sets(args.maps / "codes.xml")
    packages = _Packages()
    packages.add("(all maps)", base.header, base.spec)
    findings = list(found)
    for name, model in zip(args.names, models):
        for package, more in (transaction_set(model), guide(model, base, code_sets)):
            packages.add(name, package.header, package.spec)
            findings.extend(more)
    return packages.texts, findings


def _supplemented(texts: Mapping[str, str], files: Sequence[pathlib.Path]) -> dict[str, str]:
    """`texts` with each supplement merged into the package it names, in the order given."""
    result = dict(texts)
    for file in files:
        supplement = read_supplement(file)
        if supplement.package not in result:
            known = ", ".join(sorted(result))
            raise PackageError(
                f"supplement {file.name}", f'"{supplement.package}" is not a generated package', f"name one of: {known}"
            )
        result[supplement.package] = apply(result[supplement.package], supplement)
    return result


def _write(texts: Mapping[str, str], out: pathlib.Path) -> None:
    """Each package at its id under `out`, without the author: `guide/005010/835/X221A1.json`.
    A write that fails raises `PackageError` naming the file; the packages written before it
    stay."""
    for key, text in texts.items():
        target = out.joinpath(*key.split("/")[1:]).with_suffix(".json")
        try:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        except OSError as error:
            raise PackageError(f"out {target}", f"it cannot be written ({error.strerror})", "give a writable folder") from error


def _line(finding: Finding) -> str:
    return f"{finding.kind.value} · {'/'.join(finding.where)} · {finding.detail}"


def main(argv: Sequence[str]) -> int:
    args = _arguments(argv)
    try:
        texts, findings = _generate(args)
        _write(_supplemented(texts, args.supplements), args.out)
    except (MapError, PackageError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return ERROR
    for finding in findings:
        print(_line(finding))
    print(f"{len(texts)} packages written, {len(findings)} findings")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
