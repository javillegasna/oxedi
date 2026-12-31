"""The command: pyx12 maps in, oxedi packages out.

    python3 -B -m tools.packages --maps DIR --map FILE [--map FILE ...] --out DIR [--supplement FILE ...] [--envelope FILE] [--blocks FILE] [--dictionary-author NAME]

`--map` names a map file inside `--maps`, which also holds `dataele.xml` and `codes.xml`. It
writes the dictionary of the maps' release and, per map, its transaction set and guide, then
prints one line per finding and their count. Maps of one transaction set share its package while
they give the same one: the first map of a set, in the order given, writes it at the set's id, and
a later map whose set differs writes its own copy at that id followed by its guide
(`oxedi/transaction-set/005010/837/X223A2`), which its guide is based on. Findings do not fail the command; an error exits 2
with its text. With `--envelope`, a full envelope package, each guide leaves out what that package
already states of the envelope's segments. With `--blocks`, a blocks package of the maps' release,
each transaction set is based on it and not on the dictionary, and marks each occurrence whose segment is a form of
one of its blocks. With `--dictionary-author`, the dictionary is that author's, for a release whose
dictionary id is taken. An error in the maps, the envelope, the blocks package or a supplement writes
nothing; one while writing leaves the packages written before it."""

import argparse
import pathlib
import sys
from collections.abc import Sequence
from dataclasses import dataclass, field, replace
from itertools import zip_longest

from .blocks import read_blocks
from .dictionary import dictionary
from .emit import package_value
from .envelope import read_envelope
from .findings import Finding
from .guide import guide, guide_name
from .maps.codes import read_code_sets
from .maps.dataele import read_data_elements
from .maps.errors import MapError
from .maps.reader import read_map
from .model import AUTHOR, Dictionary, Guide, Header, Json, PackageError, PackageId, TransactionSet, TransactionSetPackage
from .render import layout_of, render
from .supplement import apply, read_supplements
from .transaction_set import transaction_set

ERROR = 2


@dataclass(frozen=True, slots=True)
class Arguments:
    maps: pathlib.Path
    names: tuple[str, ...]
    out: pathlib.Path
    supplements: tuple[pathlib.Path, ...]
    envelope: pathlib.Path | None
    blocks: pathlib.Path | None
    dictionary_author: str


def _arguments(argv: Sequence[str]) -> Arguments:
    parser = argparse.ArgumentParser(prog="python3 -B -m tools.packages", description="pyx12 maps in, oxedi packages out")
    parser.add_argument("--maps", type=pathlib.Path, required=True, help="the folder of the maps, dataele.xml and codes.xml")
    parser.add_argument("--map", action="append", required=True, dest="names", help="a map file in --maps")
    parser.add_argument("--out", type=pathlib.Path, required=True, help="the folder the packages are written under")
    parser.add_argument("--supplement", action="append", default=[], type=pathlib.Path, help="a supplement file")
    parser.add_argument("--envelope", type=pathlib.Path, help="a full envelope package whose entries the guides leave out")
    parser.add_argument("--blocks", type=pathlib.Path, help="a blocks package of the maps' release that the transaction sets are based on")
    parser.add_argument("--dictionary-author", default=AUTHOR, help="the author of the dictionary's id")
    given = parser.parse_args(argv)
    return Arguments(
        given.maps, tuple(given.names), given.out, tuple(given.supplement), given.envelope, given.blocks, given.dictionary_author
    )


# A package's JSON value by its id.
Values = dict[str, dict[str, Json]]


def _text(key: str, value: dict[str, Json]) -> str:
    return render(value, layout_of(key))


@dataclass
class _Packages:
    """The generated packages' values by id, each with the map that gave it."""

    values: Values = field(default_factory=dict)
    sources: dict[str, str] = field(default_factory=dict)

    def add(self, map_name: str, header: Header, spec: Dictionary | TransactionSet | Guide) -> None:
        """Keeps the package; one already held under its id is kept once when their texts are
        equal (so two orders of one map's loops differ), and two that differ are refused at the
        first line their texts differ at."""
        key = str(header.id)
        value = package_value(header, spec)
        held, text = _text(key, self.values.setdefault(key, value)), _text(key, value)
        if held == text:
            self.sources.setdefault(key, map_name)
            return
        line, first, second = _first_difference(held, text)
        raise PackageError(
            f"package {key}",
            f"the maps {self.sources[key]} and {map_name} both give it and they differ at line {line}: {first} against {second}",
            "give one of these maps per run, and run the tool once more for the other",
        )

    def transaction_set(self, map_name: str, package: TransactionSetPackage, guide: str) -> PackageId:
        """Keeps the map's transaction set and gives the id it is held under: the set's id, or
        that id followed by `guide` when an earlier map holds another text at the set's id, so a
        guide whose set differs carries its own copy and no two sets are merged."""
        key = str(package.header.id)
        if key in self.values and _text(key, self.values[key]) != _text(key, package_value(package.header, package.spec)):
            header = replace(package.header, id=replace(package.header.id, guide=guide))
            package = replace(package, header=header)
        self.add(map_name, package.header, package.spec)
        return package.header.id


def _first_difference(first: str, second: str) -> tuple[int, str, str]:
    """The 1-based number of the first line two texts differ at, and each text's line there
    (`<end of text>` for the one that ends first)."""
    ended = "<end of text>"
    lines = zip_longest(first.splitlines(), second.splitlines(), fillvalue=ended)
    return next((number, one, other) for number, (one, other) in enumerate(lines, 1) if one != other)


def _generate(args: Arguments) -> tuple[Values, list[Finding]]:
    """Every package's value by id, and the findings in the order they were found."""
    models = [read_map(args.maps / name) for name in args.names]
    base, found = dictionary(models, read_data_elements(args.maps / "dataele.xml"), args.dictionary_author)
    code_sets = read_code_sets(args.maps / "codes.xml")
    envelope = {} if args.envelope is None else read_envelope(args.envelope)
    blocks = None if args.blocks is None else read_blocks(args.blocks, {model.release for model in models})
    packages = _Packages()
    packages.add("(all maps)", base.header, base.spec)
    findings = list(found)
    for name, model in zip(args.names, models):
        loops, noted = transaction_set(model, blocks, args.dictionary_author)
        held = packages.transaction_set(name, loops, guide_name(model))
        package, more = guide(model, base, code_sets, envelope, held)
        packages.add(name, package.header, package.spec)
        findings.extend((*noted, *more))
    return packages.values, findings


def _supplemented(values: Values, files: Sequence[pathlib.Path]) -> Values:
    """`values` with every entry of each supplement merged into the package it names, files and
    entries in the order given."""
    result = dict(values)
    for file in files:
        for supplement in read_supplements(file):
            if supplement.package not in result:
                known = ", ".join(sorted(result))
                problem = f'entry {supplement.entry}: "{supplement.package}" is not a generated package'
                raise PackageError(f"supplement {file}", problem, f"name one of: {known}")
            result[supplement.package] = apply(result[supplement.package], supplement, f"supplement {file}")
    return result


def _write(values: Values, out: pathlib.Path) -> None:
    """Each package in its layer's layout at its id under `out`:
    `oxedi/guide/005010/835/X221A1.json`. Every text is written out before any file, so a value no
    layout fits writes nothing; a write that fails raises `PackageError` naming the file, and the
    packages written before it stay."""
    texts = {key: _text(key, value) for key, value in values.items()}
    for key, text in texts.items():
        target = out.joinpath(f"{key}.json")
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
        values, findings = _generate(args)
        _write(_supplemented(values, args.supplements), args.out)
    except (MapError, PackageError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return ERROR
    for finding in findings:
        print(_line(finding))
    print(f"{len(values)} packages written, {len(findings)} findings")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
