"""The package generator over pyx12's real maps: the 835 and 837P stacks the core accepts, and
the findings the 837P map is known to give."""

import json
import pathlib
import subprocess
import sys
from collections import Counter

import pytest

import oxedi
from oxedi import Spec, Valid

pyx12 = pytest.importorskip("pyx12")

ROOT = pathlib.Path(__file__).resolve().parents[3]
MAPS = pathlib.Path(pyx12.__file__).parent / "map"
MAP_835 = "835.5010.X221.A1.xml"
MAP_837P = "837.5010.X222.A1.xml"
BUILTIN = Spec.builtin_packages()
BUILTIN_DIR = ROOT / "crates/oxedi_core/specs/oxedi"
BUILTIN_5010_835 = ("dictionary/005010.json", "transaction-set/005010/835.json", "guide/005010/835/X221A1.json")


def generate(out: pathlib.Path, maps: list[str]) -> list[str]:
    """Run the tool over pyx12's maps; its finding lines (the last line, the count, is dropped)."""
    command = [sys.executable, "-B", "-m", "tools.packages", "--maps", str(MAPS), "--out", str(out)]
    for name in maps:
        command += ["--map", name]
    run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
    assert run.returncode == 0, run.stderr
    return run.stdout.splitlines()[:-1]


def finding_kinds(lines: list[str]) -> dict[str, int]:
    return dict(Counter(line.split(" · ")[0] for line in lines))


def validate(out: pathlib.Path, transaction_set: str, guide: str):
    """The core's verdict on the generated guide over the generated transaction set and dictionary,
    on the built-in envelope."""
    names = ("dictionary/005010.json", f"transaction-set/005010/{transaction_set}.json", f"guide/005010/{guide}.json")
    texts = [(out / name).read_text() for name in names]
    (envelope,) = [text for text in BUILTIN if json.loads(text)["package"]["id"] == "oxedi/envelope/005010"]
    return oxedi.validate_stack(texts[2], [envelope, *texts])


def test_the_835_map_gives_a_stack_the_core_accepts(tmp_path):
    lines = generate(tmp_path, [MAP_835])
    assert finding_kinds(lines) == {"composite without components": 4}
    report = validate(tmp_path, "835", "835/X221A1")
    assert isinstance(report, Valid), report
    assert report.packages == [
        "oxedi/envelope/005010",
        "oxedi/dictionary/005010",
        "oxedi/transaction-set/005010/835",
        "oxedi/guide/005010/835/X221A1",
    ]


def test_the_built_in_5010_packages_are_what_the_tool_regenerates(tmp_path):
    command = ["make", "-s", "builtin-packages", f"OUT={tmp_path}", f"PYTHON={sys.executable}"]
    run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
    assert run.returncode == 0, run.stdout + run.stderr
    drifted = [name for name in BUILTIN_5010_835 if (tmp_path / name).read_bytes() != (BUILTIN_DIR / name).read_bytes()]
    assert drifted == [], f"{', '.join(drifted)} differ from what the tool writes: run make builtin-packages and read the diff"


def test_the_built_in_dictionary_keeps_the_scales_of_the_hand_written_one():
    # A scale sets a column's decimal type; no map holds one, so the supplement must give all five.
    segments = json.loads((BUILTIN_DIR / "dictionary/005010.json").read_text())["spec"]["segments"]
    scales = {
        f"{segment}{int(position):02d}": element["scale"]
        for segment, definition in segments.items()
        for position, element in definition["elements"].items()
        if "scale" in element
    }
    assert scales == {"CUR03": 6, "CLP12": 4, "CLP13": 4, "MOA01": 4, "TS216": 4}


def test_the_837p_map_is_read_and_its_findings_are_the_known_kinds(tmp_path):
    lines = generate(tmp_path, [MAP_835, MAP_837P])
    assert finding_kinds(lines) == {
        "composite without components": 8,
        "dropped syntax rule": 3,
        "syntax rule not stated at every place": 1,
        "loop under two parents": 27,
        "trigger on several codes": 3,
        "codes on a number": 4,
    }


def test_the_837p_map_gives_a_stack_the_core_accepts(tmp_path):
    # Valid means the packages load and resolve. Loop 2300 is written once, under 2000B, so a
    # claim under a patient is read as the subscriber's with no diagnostic; and the three loops
    # reported as opening on several codes take any NM1 their siblings do not name.
    generate(tmp_path, [MAP_835, MAP_837P])
    report = validate(tmp_path, "837", "837/X222A1")
    assert isinstance(report, Valid), report
    assert report.packages == [
        "oxedi/envelope/005010",
        "oxedi/dictionary/005010",
        "oxedi/transaction-set/005010/837",
        "oxedi/guide/005010/837/X222A1",
    ]
