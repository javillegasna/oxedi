"""The package generator over pyx12's real maps: the 835 and 837P stacks the core accepts, the
findings the 837P map is known to give, and the built-in 4010 against what its map gives."""

import json
import pathlib
import subprocess
import sys
from collections import Counter
from dataclasses import dataclass

import pytest

import oxedi
from oxedi import Spec, Valid, Version

pyx12 = pytest.importorskip("pyx12")

ROOT = pathlib.Path(__file__).resolve().parents[3]
MAPS = pathlib.Path(pyx12.__file__).parent / "map"
MAP_835 = "835.5010.X221.A1.xml"
MAP_837P = "837.5010.X222.A1.xml"
MAP_4010 = "835.4010.X091.A1.xml"
BUILTIN = Spec.builtin_packages()
BUILTIN_DIR = ROOT / "crates/oxedi_core/specs"
BLOCKS_OPTION = ("--blocks", str(BUILTIN_DIR / "oxedi/blocks/005010.json"))
GENERATED_LAYERS = ("dictionary", "transaction-set", "guide")
# The packages of those layers written by hand: the 4010 835's deltas over the 5010.
HAND_WRITTEN = {"oxedi/dictionary/004010.json", "oxedi/guide/004010/835/X091A1.json"}


def generate(out: pathlib.Path, maps: list[str], options: tuple[str, ...] = ()) -> list[str]:
    """Run the tool over pyx12's maps with the further command-line `options`; its finding lines
    (the last line, the count, is dropped)."""
    command = [sys.executable, "-B", "-m", "tools.packages", "--maps", str(MAPS), "--out", str(out), *options]
    for name in maps:
        command += ["--map", name]
    run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
    assert run.returncode == 0, run.stderr
    return run.stdout.splitlines()[:-1]


def finding_kinds(lines: list[str]) -> dict[str, int]:
    return dict(Counter(line.split(" · ")[0] for line in lines))


def builtin_package(identifier: str) -> str:
    (text,) = [text for text in BUILTIN if json.loads(text)["package"]["id"] == identifier]
    return text


def validate(out: pathlib.Path, transaction_set: str, guide: str):
    """The core's verdict on the generated guide over the generated transaction set and dictionary,
    on the built-in envelope; the built-in blocks package is in the pool for a set based on it."""
    names = ("oxedi/dictionary/005010.json", f"oxedi/transaction-set/005010/{transaction_set}.json", f"oxedi/guide/005010/{guide}.json")
    texts = [(out / name).read_text() for name in names]
    base = [builtin_package("oxedi/envelope/005010"), texts[0], builtin_package("oxedi/blocks/005010")]
    return oxedi.validate_stack(texts[2], [*base, *texts[1:]])


def test_the_835_map_gives_a_stack_the_core_accepts(tmp_path):
    lines = generate(tmp_path, [MAP_835], BLOCKS_OPTION)
    assert finding_kinds(lines) == {"composite without components": 4}
    report = validate(tmp_path, "835", "835/X221A1")
    assert isinstance(report, Valid), report
    assert report.packages == [
        "oxedi/envelope/005010",
        "oxedi/dictionary/005010",
        "oxedi/blocks/005010",
        "oxedi/transaction-set/005010/835",
        "oxedi/guide/005010/835/X221A1",
    ]


def generated_under(folder: pathlib.Path) -> dict[str, bytes]:
    """The text of each generated package under `folder`, by its path there."""
    texts = {path.relative_to(folder).as_posix(): path.read_bytes() for path in folder.rglob("*.json")}
    return {name: text for name, text in texts.items() if name.split("/")[1] in GENERATED_LAYERS and name not in HAND_WRITTEN}


def test_the_generated_built_in_packages_are_what_the_tool_regenerates(tmp_path):
    command = ["make", "-s", "builtin-packages", f"OUT={tmp_path}", f"PYTHON={sys.executable}"]
    run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
    assert run.returncode == 0, run.stdout + run.stderr
    written, shipped = (generated_under(folder) for folder in (tmp_path, BUILTIN_DIR))
    assert sorted(written) == sorted(shipped)
    drifted = [name for name in written if written[name] != shipped[name]]
    assert drifted == [], f"{', '.join(drifted)} differ from what the tool writes: run make builtin-packages and read the diff"


def test_the_built_in_dictionary_keeps_the_scales_of_the_hand_written_one():
    # A scale sets a column's decimal type; no map holds one, so the supplement must give all five.
    segments = json.loads((BUILTIN_DIR / "oxedi/dictionary/005010.json").read_text())["spec"]["segments"]
    scales = {
        f"{segment}{int(position):02d}": element["scale"]
        for segment, definition in segments.items()
        for position, element in definition["elements"].items()
        if "scale" in element
    }
    assert scales == {"CUR03": 6, "CLP12": 4, "CLP13": 4, "MOA01": 4, "TS216": 4}


def test_a_dictionary_states_the_repeats_of_its_maps(tmp_path):
    generate(tmp_path, ["999.5010.xml", "834.5010.X220.A1.xml"])
    dictionary = (tmp_path / "oxedi/dictionary/005010.json").read_text()
    package = json.loads(dictionary)
    repeats = {
        f"{segment}{int(position):02d}": element["max_repetitions"]
        for segment, definition in package["spec"]["segments"].items()
        for position, element in definition["elements"].items()
        if "max_repetitions" in element
    }
    assert repeats == {"COB04": 9, "CTX01": 10, "DMG05": 10}
    assert package["package"]["format"] == 9
    spec = Spec.from_packages(dictionary, [builtin_package("oxedi/envelope/005010")])
    assert json.loads(spec.to_json())["segments"]["CTX"]["elements"]["1"]["max_repetitions"] == 10


def test_the_837p_map_gives_a_stack_the_core_accepts(tmp_path):
    # The 837 map alone gives a dictionary with no N1, which the blocks package names, so this set
    # stays on the dictionary as its base.
    # The claim loop 2300 sits under the subscriber and the patient in the map, so it is written
    # once with both as its parents, and the loops that open on several codes list them.
    lines = generate(tmp_path, [MAP_837P], ("--envelope", str(BUILTIN_DIR / "oxedi/envelope/005010.json")))
    assert finding_kinds(lines) == {
        "composite without components": 6,
        "dropped syntax rule": 3,
        "syntax rule not stated at every place": 1,
        "codes on a number": 4,
    }
    report = validate(tmp_path, "837", "837/X222A1")
    assert isinstance(report, Valid), report
    assert report.packages == [
        "oxedi/envelope/005010",
        "oxedi/dictionary/005010",
        "oxedi/transaction-set/005010/837",
        "oxedi/guide/005010/837/X222A1",
    ]
    names = ("oxedi/dictionary/005010.json", "oxedi/transaction-set/005010/837.json", "oxedi/guide/005010/837/X222A1.json")
    dictionary, transaction_set, guide = [(tmp_path / name).read_text() for name in names]
    spec = Spec.from_packages(guide, [builtin_package("oxedi/envelope/005010"), dictionary, transaction_set])
    claim = json.loads(spec.to_json())["loops"]["2300"]
    assert claim["parent"] == ["2000B", "2000C"]
    assert (claim.get("usage", "situational"), claim["under"]) == ("situational", {"2000C": {"usage": "required"}})
    assert spec.loops().count("2300") == 1
    assert spec.loops().count("2310A") == 1


@dataclass(frozen=True)
class Generated4010:
    """What the tool writes from the 4010 map with no supplement and no envelope: its finding
    lines, and its stack composed over the built-in 4010 envelope."""

    findings: list[str]
    spec: Spec


@pytest.fixture(scope="module")
def generated_4010(tmp_path_factory) -> Generated4010:
    out = tmp_path_factory.mktemp("4010")
    findings = generate(out, [MAP_4010])
    names = ("oxedi/dictionary/004010.json", "oxedi/transaction-set/004010/835.json", "oxedi/guide/004010/835/X091A1.json")
    dictionary, transaction_set, guide = [(out / name).read_text() for name in names]
    envelopes = [builtin_package("oxedi/envelope/005010"), builtin_package("oxedi/envelope/004010")]
    return Generated4010(findings, Spec.from_packages(guide, [*envelopes, dictionary, transaction_set]))


def structure(spec: Spec) -> dict[str, tuple[object, ...]]:
    """Each loop by name as (parent, trigger, end, usage, max), and each occurrence by `loop/name`
    as (segment, pos, qualifier, usage, max, elements), with the defaults written out; an
    occurrence's elements are what it narrows of each (usage, codes, lengths)."""
    shape: dict[str, tuple[object, ...]] = {}
    for name, loop in json.loads(spec.to_json())["loops"].items():
        trigger = json.dumps(loop["trigger"], sort_keys=True)
        shape[name] = (loop.get("parent"), trigger, loop.get("end"), loop.get("usage", "situational"), loop.get("max", "unbounded"))
        for occurrence, held in loop.get("occurrences", {}).items():
            qualifier = json.dumps(held.get("qualifier"), sort_keys=True)
            usage, most = held.get("usage", "situational"), held.get("max", "unbounded")
            narrowed = json.dumps(held.get("elements", {}), sort_keys=True)
            shape[f"{name}/{occurrence}"] = (held["segment"], held["pos"], qualifier, usage, most, narrowed)
    return shape


def without_names(element: dict[str, object]) -> dict[str, object]:
    """An element as the comparison reads it: every key but its name, the built-in 4010 keeping the
    hand-written 5010 names until the naming of elements is decided."""
    kept = {key: value for key, value in element.items() if key != "name"}
    if isinstance(kept.get("composite"), dict):
        kept["composite"] = {part: without_names(held) for part, held in kept["composite"].items()}
    return kept


def elements(spec: Spec) -> dict[str, dict[str, object]]:
    """Each element of the dictionary by its reference (`GS08`), without names."""
    segments = json.loads(spec.to_json())["segments"]
    return {
        f"{segment}{int(position):02d}": without_names(element)
        for segment, definition in segments.items()
        for position, element in definition.get("elements", {}).items()
    }


def assert_differ_only_where_accepted(built: dict, mapped: dict, accepted: dict[str, str]) -> None:
    """The keys where the built-in 4010 and its map differ are those of `accepted`; any other names
    its key and both values."""
    differing = {key for key in built.keys() | mapped.keys() if built.get(key) != mapped.get(key)}
    unexplained = [f"{key}: built-in {built.get(key)}, map {mapped.get(key)}" for key in sorted(differing - accepted.keys())]
    assert unexplained == [], "the built-in 4010 and its map differ:\n" + "\n".join(unexplained)
    assert sorted(differing) == sorted(accepted), "an accepted difference is gone: remove it from its table"


# The occurrences the built-in 4010 names apart from its map, by the map's name: the 4010 guide
# composes over the 5010 transaction set and keeps its name for the payer's PER.
RENAMED = {"1000A/payer_contact_information": "1000A/payer_business_contact_information"}


def test_the_4010_map_gives_the_structure_the_built_in_4010_composes(generated_4010):
    assert finding_kinds(generated_4010.findings) == {"composite without components": 2}
    mapped = {RENAMED.get(key, key): shape for key, shape in structure(generated_4010.spec).items()}
    assert_differ_only_where_accepted(structure(Spec.builtin(Version.V4010)), mapped, {})


@dataclass(frozen=True)
class KeptApart:
    """A value of the built-in 4010 dictionary that is not the map's, and why."""

    segment: str
    position: str
    key: str
    built_in: object
    mapped: object
    reason: str


KEPT_APART = [
    KeptApart(
        "GS", "8", "codes", ["004010", "004010X091", "004010X091A1"], ["004010X091A1"],
        "4010 files without the addenda declare 004010X091 or bare 004010; a narrower list would "
        "select the 4010 spec by the version declaration and then reject its own GS08",
    ),
    KeptApart(
        "MIA", "2", "max", 18, 15,
        "pyx12's 4010 map gives MIA02 data element 380, a quantity of at most 15; an amount is "
        "data element 782, at most 18, as the 5010 map has it",
    ),
]


def element_value(spec: Spec, kept: KeptApart):
    value = json.loads(spec.to_json())["segments"][kept.segment]["elements"][kept.position][kept.key]
    return sorted(value) if isinstance(value, list) else value


def reference(kept: KeptApart) -> str:
    return f"{kept.segment}{int(kept.position):02d}"


# The element differences between the built-in 4010 and its map that are kept on purpose.
SCALE = "no map holds a scale; the 4010 takes the 5010 dictionary's, which set the columns' decimal type"
ACCEPTED_ELEMENTS = {
    **{reference(kept): kept.reason for kept in KEPT_APART},
    **dict.fromkeys(("CLP12", "CLP13", "CUR03", "MOA01", "TS216"), SCALE),
    "REF04": "the 4010 map marks REF04 not used and gives it no components; the 4010 takes the 5010 "
    "dictionary's, X12 composite C040",
}


def segments_of(spec: Spec) -> set[str]:
    return set(json.loads(spec.to_json())["segments"])


def placed(spec: Spec) -> set[str]:
    """The segments some occurrence of the spec places."""
    loops = json.loads(spec.to_json())["loops"].values()
    return {held["segment"] for loop in loops for held in loop.get("occurrences", {}).values()}


SHARED = "the 005010 dictionary is shared by every 5010 set; the 4010 inherits its segments and places none"


def test_the_4010_map_gives_the_elements_the_built_in_4010_defines(generated_4010):
    built_in = Spec.builtin(Version.V4010)
    shared = segments_of(built_in) - segments_of(generated_4010.spec)
    assert shared and not shared & placed(built_in)
    accepted = {**ACCEPTED_ELEMENTS, **{key: SHARED for key in elements(built_in) if key[:-2] in shared}}
    assert_differ_only_where_accepted(elements(built_in), elements(generated_4010.spec), accepted)


@pytest.mark.parametrize("kept", KEPT_APART, ids=lambda kept: f"{reference(kept)} {kept.key}")
def test_the_built_in_4010_keeps_what_it_holds_apart_from_the_map(generated_4010, kept):
    assert element_value(Spec.builtin(Version.V4010), kept) == kept.built_in
    assert element_value(generated_4010.spec, kept) == kept.mapped
