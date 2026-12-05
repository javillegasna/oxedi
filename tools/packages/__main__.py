"""The command: pyx12 maps in, oxedi packages out.

    python3 -m tools.packages --maps DIR --map FILE [--map FILE ...] --out DIR [--supplement FILE ...]

`--map` names a map file inside `--maps`, which also holds `dataele.xml` and `codes.xml`. It
writes the dictionary of the maps' release and, per map, its transaction set and guide, then
prints one line per finding and their count. Findings do not fail the command; an error exits 2
with its text and writes nothing."""

import argparse
import pathlib
import sys
from collections.abc import Mapping, Sequence

from .dictionary import dictionary
from .emit import emit
from .findings import Finding
from .guide import guide
from .maps.codes import read_code_sets
from .maps.dataele import read_data_elements
from .maps.errors import MapError
from .maps.reader import read_map
from .model import PackageError
from .supplement import apply, read_supplement
from .transaction_set import transaction_set

ERROR = 2


def _arguments(argv: Sequence[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="python3 -m tools.packages", description="pyx12 maps in, oxedi packages out")
    parser.add_argument("--maps", type=pathlib.Path, required=True, help="the folder of the maps, dataele.xml and codes.xml")
    parser.add_argument("--map", action="append", required=True, dest="names", help="a map file in --maps")
    parser.add_argument("--out", type=pathlib.Path, required=True, help="the folder the packages are written under")
    parser.add_argument("--supplement", action="append", default=[], type=pathlib.Path, help="a supplement file")
    return parser.parse_args(argv)


def _generate(args: argparse.Namespace) -> tuple[dict[str, str], list[Finding]]:
    """Every package's text by id, and the findings in the order they were found."""
    models = [read_map(args.maps / name) for name in args.names]
    base, found = dictionary(models, read_data_elements(args.maps / "dataele.xml"))
    code_sets = read_code_sets(args.maps / "codes.xml")
    texts = {str(base.header.id): emit(base.header, base.spec)}
    findings = list(found)
    for model in models:
        for package, more in (transaction_set(model), guide(model, base, code_sets)):
            key = str(package.header.id)
            if key in texts:
                raise PackageError(f"package {key}", "two maps give the same package", "give each map of a guide once")
            texts[key] = emit(package.header, package.spec)
            findings.extend(more)
    return texts, findings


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
    """Each package at its id under `out`, without the author: `guide/005010/835/X221A1.json`."""
    for key, text in texts.items():
        target = out.joinpath(*key.split("/")[1:]).with_suffix(".json")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


def _line(finding: Finding) -> str:
    return f"{finding.kind.value} · {'/'.join(finding.where)} · {finding.detail}"


def main(argv: Sequence[str]) -> int:
    args = _arguments(argv)
    try:
        texts, findings = _generate(args)
        _write(_supplemented(texts, args.supplement), args.out)
    except (MapError, PackageError, OSError) as error:
        print(f"error: {error}", file=sys.stderr)
        return ERROR
    for finding in findings:
        print(_line(finding))
    print(f"{len(texts)} packages written, {len(findings)} findings")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
