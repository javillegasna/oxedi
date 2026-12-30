"""The smallest interchange a spec describes: every loop once under each of its parents, each
with its opener and its required segments. Every value is made up from the spec: the first code an
element allows, or filler of its type and shortest length."""

import json
from dataclasses import dataclass, field
from itertools import count

from oxedi import Envelope, Spec

SEPARATORS = {"00401": "U", "00501": "^"}
FILLER = {"DT": "20240101", "TM": "1200"}
# The control number the writer gives the first transaction.
FIRST = {"ST": {"2": ["0001"]}}
ENVELOPE_LOOPS = ("interchange", "group", "transaction")


def _listed(value) -> list:
    return value if isinstance(value, list) else [value]


def _filler(element: dict) -> str:
    kind, least = element["type"], element.get("min", 1)
    if kind in FILLER:
        return FILLER[kind][-element.get("max", 8) :]
    return ("A" if kind in ("AN", "ID") else "1") * least


def _value(element: dict, rule: dict, codes: list[str] | None) -> str:
    """The element's text: nothing unless it is required or `codes` ask for one of theirs."""
    if codes is None and "required" not in (rule.get("usage"), element.get("usage")):
        return ""
    allowed = codes or rule.get("codes") or element.get("codes") or [_filler(element)]
    return allowed[0]


@dataclass(frozen=True)
class _Place:
    """What a segment's place says of its elements: the rules it narrows them with and the codes
    that must be there, both by position (`3`, or `3-1` for a component)."""

    rules: dict
    asked: dict[str, list[str]]

    def text(self, element: dict, at: str) -> str:
        parts = element.get("composite")
        if parts is None:
            return _value(element, self.rules.get(at, {}), self.asked.get(at))
        held = [f"{at}-{part}" for part in range(1, max(map(int, parts)) + 1)]
        required = "required" in (element.get("usage"), self.rules.get(at, {}).get("usage"))
        if not required and not self.asked.keys() & set(held):
            return ""
        texts = [
            _value(parts.get(place.split("-")[1], {"type": "AN"}), self.rules.get(place, {}), self.asked.get(place))
            for place in held
        ]
        return ":".join(texts).rstrip(":") or "A"


def _qualified(occurrence: dict) -> dict[str, list[str]]:
    """The codes that tell the occurrence from the others of its segment, by position."""
    qualifier = occurrence.get("qualifier")
    if qualifier is None:
        return {}
    component = f"-{qualifier['component']}" if "component" in qualifier else ""
    return {f"{qualifier['element']}{component}": qualifier["codes"]}


@dataclass(frozen=True)
class _Maker:
    """Writes the segments of one spec's transaction."""

    segments: dict
    loops: dict
    levels: count = field(default_factory=lambda: count(1))
    # The (parent, loop) pairs left out: a loop is not written under that parent.
    left_out: frozenset[tuple[str, str]] = frozenset()

    def segment(self, occurrence: dict, asked: dict[str, list[str]]) -> str:
        """The segment of an occurrence, holding the codes `asked` of it."""
        elements = self.segments[occurrence["segment"]]["elements"]
        place = _Place(occurrence.get("elements", {}), _qualified(occurrence) | asked)
        positions = map(str, range(1, max(map(int, elements)) + 1))
        texts = [place.text(elements.get(at, {"type": "AN"}), at) for at in positions]
        return "*".join([occurrence["segment"], *texts]).rstrip("*") + "~"

    def opener(self, name: str) -> dict:
        """The occurrence the loop's trigger opens on: the first of its segment."""
        loop = self.loops[name]
        held = [o for o in loop["occurrences"].values() if o["segment"] == loop["trigger"]["segment"]]
        return min(held, key=lambda occurrence: occurrence["pos"])

    def _held(self, name: str) -> list[dict | str]:
        """The required occurrences of a loop and the loops under it, in file order: a
        hierarchical level goes after what its parent holds."""
        loop, opener = self.loops[name], self.opener(name)
        places = [
            ((False, occurrence["pos"]), occurrence)
            for occurrence in loop["occurrences"].values()
            if occurrence is opener or occurrence.get("usage") == "required"
        ]
        children = [child for child, held in self.loops.items() if name in _listed(held.get("parent"))]
        under = [child for child in children if (name, child) not in self.left_out]
        openers = [(self.opener(child), child) for child in under]
        places += [((first["segment"] == "HL", first["pos"]), child) for first, child in openers]
        return [held for _, held in sorted(places, key=lambda item: item[0])]

    def loop(self, name: str, above: str = "") -> list[str]:
        """The loop's segments, every loop under it, and its closer; `above` is the id of the
        hierarchical level it is in."""
        loop, opener, under = self.loops[name], self.opener(name), self._held(name)
        asked = {position: _listed(codes) for position, codes in loop["trigger"].get("where", {}).items()}
        if opener["segment"] == "HL":
            level = str(next(self.levels))
            parent = any(isinstance(held, str) and self.opener(held)["segment"] == "HL" for held in under)
            asked, above = asked | {"1": [level], "2": [above], "4": [str(int(parent))]}, level
        written = []
        for held in under:
            if isinstance(held, str):
                written += self.loop(held, above)
            else:
                written.append(self.segment(held, FIRST.get(held["segment"], asked if held is opener else {})))
        ended = "end" in loop and name not in ENVELOPE_LOOPS
        return [*written, f"{loop['end']}*1~"] if ended else written


def interchange(spec: Spec, envelope: Envelope, left_out: frozenset[tuple[str, str]] = frozenset()) -> bytes:
    """One interchange with one transaction of `spec`, from and to the parties of `envelope`; a
    loop is not written under a parent that `left_out` pairs it with."""
    model = json.loads(spec.to_json())
    elements = {name: model["segments"][name]["elements"] for name in ("ISA", "GS")}
    version, (guide,) = elements["ISA"]["12"]["codes"][0], elements["GS"]["8"]["codes"]
    sender, receiver = envelope.sender_id, envelope.receiver_id
    transaction = _Maker(model["segments"], model["loops"], left_out=left_out).loop("transaction")
    control = transaction[0].rstrip("~").split("*")[2]
    blank = " " * 10
    return "".join(
        [
            f"ISA*00*{blank}*00*{blank}*ZZ*{sender:15}*ZZ*{receiver:15}*240101*1200*"
            f"{SEPARATORS[version]}*{version}*000000001*0*T*:~",
            f"GS*{elements['GS']['1']['codes'][-1]}*{sender}*{receiver}*20240101*1200*1*X*{guide}~",
            *transaction,
            f"SE*{len(transaction) + 1}*{control}~GE*1*1~IEA*1*000000001~",
        ]
    ).encode()
