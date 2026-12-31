import inspect
import json
import types

import pytest

import oxedi
from conftest import LARGEST, read
from oxedi import Spec, SpecError, TableSet, TransactionSet, Version
from oxedi.edi_835_parser._patch import PACKAGE

PATCH = {"loops": {"ZZ": {"parent": "2100", "trigger": {"segment": "ZZ1"}}}}


def test_the_builtin_spec_loads_and_round_trips_through_json():
    spec = Spec.builtin()
    assert "2100" in spec.loops()
    assert Spec.from_json(spec.to_json()).to_json() == spec.to_json()


def test_a_bad_spec_raises_spec_error_with_the_core_message():
    with pytest.raises(SpecError) as info:
        Spec.from_json('{"name": "x", "loops": {"a": {"trigger": 1}}}')
    assert isinstance(info.value, ValueError)
    assert str(info.value) == (
        "spec: at loops.a.trigger: invalid type: integer `1`, expected a trigger object"
    )


@pytest.mark.parametrize(
    ("text", "message"),
    [
        ("[]", 'spec: at .: invalid type: sequence, expected a spec object with "name" and "loops"'),
        ('{"loops": {}}', "spec: at .: missing field `name`"),
        ('{"name": "x", "loops": []}', "spec: at loops: invalid type: sequence, expected a map"),
    ],
)
def test_a_top_level_fault_names_its_path(text, message):
    with pytest.raises(SpecError) as info:
        Spec.from_json(text)
    assert str(info.value) == message


def test_invalid_json_names_the_parser_message():
    with pytest.raises(SpecError) as info:
        Spec.from_json("{")
    assert str(info.value) == (
        "invalid spec JSON: EOF while parsing an object at line 1 column 1"
    )


@pytest.mark.parametrize("as_text", [False, True])
def test_a_patch_adds_a_loop(as_text):
    patch = json.dumps(PATCH) if as_text else PATCH
    patched = Spec.builtin().patch(patch)
    assert "ZZ" in patched.loops()
    assert "ZZ" not in Spec.builtin().loops()


def test_a_patch_that_breaks_the_spec_raises_with_the_inner_error():
    bad = {"loops": {"ZZ": {"parent": "nope", "trigger": {"segment": "ZZ1"}}}}
    with pytest.raises(SpecError) as info:
        Spec.builtin().patch(bad)
    assert str(info.value) == 'applying patch: loop "ZZ" names unknown parent "nope"'
    assert type(info.value).__module__ == "oxedi"


def test_a_patch_must_be_a_dict_or_a_string():
    with pytest.raises(TypeError) as info:
        Spec.builtin().patch(3)
    assert str(info.value) == "Spec.patch takes a dict or a JSON string, not int"


def _refused(patch):
    with pytest.raises(TypeError) as info:
        Spec.builtin().patch(patch)
    return str(info.value)


def test_a_set_in_a_patch_is_refused_naming_its_place():
    assert _refused({"loops": {1}}) == (
        "Spec.patch: the value at loops has type set, which is not a JSON value"
    )


def test_a_non_string_key_is_refused():
    assert _refused({"loops": {1: {}}}) == (
        "Spec.patch: a key at loops has type int; keys must be str"
    )


def test_nan_is_refused():
    assert _refused({"x": float("nan")}) == (
        "Spec.patch: the value at x is nan, which JSON cannot hold"
    )


def test_a_huge_int_is_refused():
    assert _refused({"x": 2**70}) == (
        "Spec.patch: the value at x is 1180591620717411303424, "
        "outside the 64-bit integers a spec reads"
    )


def test_an_infinity_is_refused():
    assert _refused({"x": float("inf")}) == (
        "Spec.patch: the value at x is inf, which JSON cannot hold"
    )
    assert _refused({"x": [float("-inf")]}) == (
        "Spec.patch: the value at x[0] is -inf, which JSON cannot hold"
    )


def _spec_error(patch):
    with pytest.raises(SpecError) as info:
        Spec.builtin().patch(patch)
    return str(info.value)


def test_a_bool_stays_a_bool():
    assert "boolean `true`" in _spec_error({"name": True})
    assert "boolean `false`" in _spec_error({"name": False})
    assert "integer `1`" in _spec_error({"name": 1})


def test_the_64_bit_boundary_of_an_integer():
    for edge in (2**64 - 1, -(2**63)):
        assert "integer" in _spec_error({"name": edge}), edge
    for beyond in (2**64, -(2**63) - 1):
        assert _refused({"x": beyond}) == (
            f"Spec.patch: the value at x is {beyond}, outside the 64-bit integers a spec reads"
        )


class _NotAMapping:
    def keys(self):
        return ["a"]

    def __getitem__(self, key):
        return 1


def test_an_object_that_is_not_a_registered_mapping_is_refused():
    assert _refused(_NotAMapping()) == (
        "Spec.patch takes a dict or a JSON string, not _NotAMapping"
    )
    assert _refused({"x": _NotAMapping()}) == (
        "Spec.patch: the value at x has type _NotAMapping, which is not a JSON value"
    )


def test_bytes_are_refused():
    assert _refused({"x": [b"a"]}) == (
        "Spec.patch: the value at x[0] has type bytes, which is not a JSON value"
    )


def test_a_cycle_is_refused():
    cycle: dict = {}
    cycle["x"] = cycle
    assert _refused(cycle) == (
        "Spec.patch: the value at " + ".".join(["x"] * 128) + " nests deeper than 128 levels "
        "(a cycle, or deeper than any spec)"
    )


def test_a_tuple_and_a_mapping_proxy_are_json():
    patched = Spec.builtin().patch(types.MappingProxyType({"name": "t"}))
    assert repr(patched).startswith("Spec(name='t'")
    codes = Spec.builtin().patch({"tables": {"claims": {"loops": ("2100",)}}})
    assert isinstance(codes, Spec)


def test_the_spec_repr():
    assert repr(Spec.builtin()) == "Spec(name='835', loops=8, tables=6)"


COMPAT_TABLES = [
    "rows", "rows_adjustment_groups", "rows_adjustments", "rows_claim_adjustments",
    "rows_claim_amounts", "rows_claim_dates", "rows_claim_entities", "rows_claim_references",
    "rows_claims", "rows_interchanges", "rows_organizations", "rows_payments",
    "rows_provider_adjustments", "rows_references", "rows_remarks", "rows_service_amounts",
    "rows_service_dates", "edges",
]


def test_the_edi_835_parser_patch_loads_with_its_tables():
    spec = Spec.from_packages(PACKAGE, Spec.builtin_packages())
    assert repr(spec) == "Spec(name='edi_835_parser', loops=8, tables=18)"
    result = oxedi.parse(read(LARGEST), spec=spec)
    assert result.tables.keys() == COMPAT_TABLES
    assert (len(result.tables["rows"]), len(result.tables["rows_claims"]), len(result.diagnostics)) == (6192, 1332, 0)


def test_the_builtins_by_version():
    five, four = Spec.builtin(version=Version.V5010), Spec.builtin(version=Version.V4010)
    assert five.to_json() == Spec.builtin().to_json()
    assert json.loads(four.to_json())["version"] == {"segment": "GS", "element": 8}
    four_codes = json.loads(four.to_json())["segments"]["GS"]["elements"]["8"]["codes"]
    assert four_codes[0] == "004010X091A1"
    five_codes = json.loads(five.to_json())["segments"]["GS"]["elements"]["8"]["codes"]
    assert five_codes == ["005010X221A1"]


def test_a_version_names_its_release():
    assert str(Version.V5010) == "5010"
    assert Version.V4010.text == "4010"
    assert Version.V5010 != Version.V4010
    assert repr(Version.V5010) == "Version.V5010"
    assert repr(Version.V4010) == "Version.V4010"
    assert len({Version.V5010, Version.V5010, Version.V4010}) == 2
    assert Spec.DEFAULT_VERSION == Version.V5010
    assert Version.V5010 != 0
    assert Version.V5010 != 5010


def test_every_listed_version_is_a_member_of_the_class():
    listed = Version.all()
    assert listed
    assert listed[0] == Spec.DEFAULT_VERSION
    for version in listed:
        assert getattr(Version, repr(version).split(".")[1]) == version


def test_a_transaction_set_names_its_three_digits():
    assert str(TransactionSet.T837) == "837"
    assert TransactionSet.T835.text == "835"
    assert repr(TransactionSet.T837) == "TransactionSet.T837"
    assert TransactionSet.T835 != TransactionSet.T837
    assert TransactionSet.T837 != "837"
    assert len({TransactionSet.T835, TransactionSet.T835, TransactionSet.T837}) == 2


def test_every_listed_transaction_set_is_a_member_of_the_class_and_has_a_builtin():
    listed = TransactionSet.all()
    members = {member for member in vars(TransactionSet).values() if isinstance(member, TransactionSet)}
    assert (listed[0], set(listed)) == (TransactionSet.T835, members)
    for transaction in listed:
        assert getattr(TransactionSet, repr(transaction).split(".")[1]) == transaction
        assert Spec.builtin(transaction=transaction).to_json()


def test_the_builtin_of_a_transaction_set():
    claims = Spec.builtin(transaction=TransactionSet.T837)
    codes = json.loads(claims.to_json())["segments"]["GS"]["elements"]["8"]["codes"]
    assert codes == ["005010X222A1"]
    assert Spec.builtin(Version.V5010, TransactionSet.T837).to_json() == claims.to_json()
    assert Spec.builtin(transaction=TransactionSet.T835).to_json() == Spec.builtin().to_json()
    assert "2300" in claims.schema(TableSet.ALL)


def test_a_version_no_builtin_of_the_transaction_set_covers_is_refused():
    with pytest.raises(ValueError) as info:
        Spec.builtin(Version.V4010, TransactionSet.T999)
    assert str(info.value) == (
        'Spec.builtin(version="4010", transaction="999"): '
        'unknown version "4010" of transaction "999"; version must be one of "5010"'
    )


GUIDES = [
    (Version.V5010, TransactionSet.T835, "X221A1", "005010X221A1"),
    (Version.V4010, TransactionSet.T835, "X091A1", "004010X091A1"),
    (Version.V5010, TransactionSet.T837, "X222A1", "005010X222A1"),
]


@pytest.mark.parametrize("version, transaction, guide, code", GUIDES, ids=[row[2] for row in GUIDES])
def test_the_builtin_of_a_guide_with_and_without_its_version(version, transaction, guide, code):
    named = Spec.builtin(version, transaction, guide)
    assert json.loads(named.to_json())["segments"]["GS"]["elements"]["8"]["codes"][0] == code
    assert Spec.builtin(transaction=transaction, guide=guide).to_json() == named.to_json()
    assert Spec.builtin(version, transaction).to_json() == named.to_json()
    first = Spec.builtin(oxedi.VersionAuto.FIRST, transaction, oxedi.GuideAuto.FIRST)
    assert first.to_json() == Spec.builtin(transaction=transaction).to_json()


def test_a_guide_no_builtin_of_the_set_and_version_covers_is_refused():
    with pytest.raises(ValueError) as info:
        Spec.builtin(Version.V5010, guide="X091A1")
    assert str(info.value) == (
        'Spec.builtin(transaction="835", guide="X091A1"): '
        'unknown guide "X091A1" of transaction "835" at version "5010"; guide must be one of "X221A1"'
    )
    with pytest.raises(ValueError) as info:
        Spec.builtin(transaction=TransactionSet.T837, guide="x222a1")
    assert str(info.value) == (
        'Spec.builtin(transaction="837", guide="x222a1"): '
        'unknown guide "x222a1" of transaction "837"; guide must be one of "X222A1", "X223A2", "X098A1", "X097A1", "X096A1"'
    )


def test_builtin_takes_a_guide_only_as_text():
    with pytest.raises(TypeError) as info:
        Spec.builtin(guide=None)  # type: ignore[arg-type]
    assert str(info.value) == "must be a str or GuideAuto.FIRST, not NoneType"


def test_builtin_takes_only_a_transaction_set():
    with pytest.raises(TypeError, match="TransactionSet"):
        Spec.builtin(transaction="837")  # type: ignore[arg-type]


@pytest.mark.parametrize("given, shown, kind", [(4010, "4010", "int"), ("4010", "'4010'", "str")])
def test_builtin_takes_only_a_version(given, shown, kind):
    assert Spec.builtin(Version.V5010).to_json() == Spec.builtin().to_json()
    assert Spec.builtin(Version.V4010).to_json() != Spec.builtin().to_json()
    with pytest.raises(TypeError) as info:
        Spec.builtin(given)
    assert str(info.value) == (
        f"Spec.builtin(version={shown}): version must be an oxedi.Version, not {kind}"
    )


def test_a_version_whose_repr_fails_is_still_named_by_its_type():
    class Broken:
        def __repr__(self) -> str:
            raise RuntimeError("no repr")

    with pytest.raises(TypeError) as info:
        Spec.builtin(Broken())  # type: ignore[arg-type]
    assert str(info.value) == (
        "Spec.builtin(version=an object whose repr failed): version must be an oxedi.Version, "
        "not test_a_version_whose_repr_fails_is_still_named_by_its_type.<locals>.Broken"
    )


def test_builtin_runtime_parameters_are_pinned():
    # The stub test allows the default's runtime text (`...`); the parameters stay pinned here.
    parameters = inspect.signature(Spec.builtin).parameters
    assert list(parameters) == ["version", "transaction", "guide"]
    for parameter in parameters.values():
        assert parameter.kind is inspect.Parameter.POSITIONAL_OR_KEYWORD
    assert Spec.builtin().to_json() == Spec.builtin(Spec.DEFAULT_VERSION).to_json()


def lines(diagnostics):
    return [str(d) for d in diagnostics]


@pytest.mark.parametrize(
    "name, version",
    [("edi835_test_davisvision.RMT", Version.V4010), (LARGEST, Version.V5010)],
)
def test_without_a_spec_the_file_gets_the_builtin_of_its_version(name, version, tmp_path):
    data = read(name)
    chosen = Spec.builtin(version=version)
    expected = lines(oxedi.parse(data, spec=chosen).diagnostics)
    assert lines(oxedi.parse(data).diagnostics) == expected
    path = tmp_path / name
    path.write_bytes(data)
    assert lines(oxedi.parse_file(path).diagnostics) == expected
    streamed = [d for batch in oxedi.stream(data) for d in batch.diagnostics]
    assert lines(streamed) == expected


def test_a_given_spec_is_used_as_given():
    data = read("edi835_test_davisvision.RMT")
    kinds = [d.kind for d in oxedi.parse(data, spec=Spec.builtin()).diagnostics]
    assert kinds.count("CodeNotInList") == 2
    assert "CodeNotInList" not in [d.kind for d in oxedi.parse(data).diagnostics]
    streamed = [d.kind for b in oxedi.stream(data, spec=Spec.builtin()) for d in b.diagnostics]
    assert streamed.count("CodeNotInList") == 2


def _patched(patch):
    return lambda: Spec.builtin().patch(patch)


@pytest.mark.parametrize(
    ("make_spec", "table", "column", "expected"),
    [
        (Spec.builtin, "claims", "claim_id", (b"CLP", 1, None)),
        (Spec.builtin, "claims", "patient_last_name", (b"NM1", 3, None)),
        (Spec.builtin, "payments", "payer_name", (b"N1", 2, None)),
        (Spec.builtin, "services", "procedure_code", (b"SVC", 1, 2)),
        (Spec.builtin, "adjustments", "group_code", (b"CAS", 1, None)),
        (
            _patched(
                {
                    "tables": {
                        "services": {
                            "columns": {
                                "claim_id": {
                                    "loop": "2100",
                                    "occurrence": "claim_payment_information",
                                    "element": 1,
                                }
                            }
                        }
                    }
                }
            ),
            "services",
            "claim_id",
            (b"CLP", 1, None),
        ),
    ],
)
def test_column_source_names_the_segment_element_and_component(make_spec, table, column, expected):
    source = make_spec().column_source(table, column)
    assert (source.segment, source.element, source.component) == expected


@pytest.mark.parametrize(
    ("get", "text", "kind", "field"),
    [
        (
            lambda: Spec.builtin().column_source("services", "procedure_code"),
            "ElementSource(segment=b'SVC', element=1, component=2)",
            oxedi.ElementSource,
            "element",
        ),
        (
            lambda: Spec.builtin().group_sources("provider_adjustments")["reason_code"],
            "GroupSource(first=3, step=2, offset=0, component=1)",
            oxedi.GroupSource,
            "offset",
        ),
    ],
)
def test_a_source_is_a_frozen_value(get, text, kind, field):
    a, again = get(), get()
    assert repr(a) == text
    assert a == again
    assert hash(a) == hash(again)
    assert isinstance(a, kind)
    with pytest.raises(AttributeError):
        setattr(a, field, 3)


def test_a_spec_names_its_tables_and_the_segment_that_opens_each_loop():
    assert Spec.builtin().tables() == [
        "adjustments", "claims", "payments", "provider_adjustments", "services", "edges",
    ]
    compat = Spec.from_packages(PACKAGE, Spec.builtin_packages())
    assert compat.tables() == COMPAT_TABLES
    spec = Spec.builtin()
    assert [spec.trigger_segment(n) for n in ("interchange", "2100", "1000A")] == [b"ISA", b"CLP", b"N1"]


def test_element_and_group_sources_list_the_columns_that_read_an_element():
    spec = Spec.builtin()
    fixed = spec.element_sources("provider_adjustments")
    assert {n: (s.segment, s.element, s.component) for n, s in fixed.items()} == {
        "fiscal_period_date": (b"PLB", 2, None),
        "provider_id": (b"PLB", 1, None),
    }
    groups = spec.group_sources("provider_adjustments")
    assert {n: (g.first, g.step, g.offset, g.component) for n, g in groups.items()} == {
        "amount": (3, 2, 1, None),
        "reason_code": (3, 2, 0, 1),
        "reference_id": (3, 2, 0, 2),
    }
    assert [p for p in range(1, 10) if groups["amount"].holds(p)] == [4, 6, 8]
    assert spec.group_sources("services") == {}
    assert list(spec.element_sources("services")) == [
        "allowed_amount",
        "charge_amount",
        "line_item_control_number",
        "original_units",
        "payment_amount",
        "procedure_code",
        "procedure_qualifier",
        "service_date",
        "units_paid",
    ]
    compat = Spec.from_packages(PACKAGE, Spec.builtin_packages()).element_sources("rows_payments")
    assert list(compat) == ["amount_paid", "payment_method", "routing_number", "transaction_date"]


@pytest.mark.parametrize(
    ("call", "text"),
    [
        (
            lambda: Spec.builtin().element_sources("claim"),
            'Spec.element_sources("claim"): table "claim" is not a table of the spec; its tables are '
            '"adjustments", "claims", "payments", "provider_adjustments", "services", "edges"',
        ),
        (
            lambda: Spec.builtin().group_sources("claim"),
            'Spec.group_sources("claim"): table "claim" is not a table of the spec; its tables are '
            '"adjustments", "claims", "payments", "provider_adjustments", "services", "edges"',
        ),
        (
            lambda: Spec.builtin().trigger_segment("ZZ"),
            'Spec.trigger_segment("ZZ"): loop "ZZ" is not a loop of the spec; its loops are '
            '"1000A", "1000B", "2000", "2100", "2110", "group", "interchange", "transaction"',
        ),
    ],
)
def test_a_lookup_by_name_refuses_an_unknown_name_and_lists_the_known_ones(call, text):
    with pytest.raises(KeyError) as info:
        call()
    assert info.value.args[0] == text


@pytest.mark.parametrize(
    ("make_spec", "table", "column", "error", "text"),
    [
        (
            Spec.builtin,
            "claim",
            "claim_id",
            KeyError,
            'Spec.column_source("claim", "claim_id"): table "claim" is not a table of the spec; '
            'its tables are "adjustments", "claims", "payments", '
            '"provider_adjustments", "services", "edges"',
        ),
        (
            Spec.builtin,
            "services",
            "code",
            KeyError,
            'Spec.column_source("services", "code"): table "services" has no column "code" in the spec; '
            'its columns are "allowed_amount", "charge_amount", '
            '"line_item_control_number", "original_units", "payment_amount", '
            '"procedure_code", "procedure_qualifier", "service_date", "units_paid"',
        ),
        (
            _patched({"tables": {"claims": {"columns": {"clp_segment": {"segment": "CLP", "segment_index": True}}}}}),
            "claims",
            "clp_segment",
            ValueError,
            'Spec.column_source("claims", "clp_segment"): column "clp_segment" of table "claims" '
            "holds the index of a CLP segment, not an element; ask for a column that reads an element",
        ),
        (
            Spec.builtin,
            "adjustments",
            "reason_code",
            ValueError,
            'Spec.column_source("adjustments", "reason_code"): column "reason_code" of table '
            '"adjustments" reads offset 0 of each repeated element group, so its element changes '
            "from row to row; ask for a column that reads one fixed element",
        ),
    ],
)
def test_column_source_refuses_with_the_call_what_and_what_to_do(make_spec, table, column, error, text):
    with pytest.raises(error) as info:
        make_spec().column_source(table, column)
    assert info.value.args[0] == text


def test_to_json_writes_the_model_not_the_text_as_written():
    canonical = json.loads(Spec.builtin().to_json())
    for loop in canonical["loops"].values():
        for occurrence in loop.get("occurrences", {}).values():
            occurrence.setdefault("usage", "situational")
    written = json.dumps(canonical)
    assert '"usage": "situational"' in written
    loaded = Spec.from_json(written)
    assert '"situational"' not in loaded.to_json()
    assert loaded.to_json() == Spec.builtin().to_json()
    assert '"situational"' not in Spec.builtin().to_json()


def test_a_patched_spec_writes_its_patch():
    patched = Spec.builtin().patch(PATCH)
    assert json.loads(patched.to_json())["loops"]["ZZ"] == {
        "parent": "2100",
        "trigger": {"segment": "ZZ1"},
    }
    assert '"situational"' not in patched.to_json()
    assert Spec.from_json(patched.to_json()).to_json() == patched.to_json()


def test_a_patch_of_a_patch_keeps_both():
    twice = Spec.builtin().patch(PATCH).patch({"name": "mine"})
    assert "ZZ" in twice.loops()
    assert json.loads(twice.to_json())["name"] == "mine"


def test_a_patch_of_a_parsed_spec_keeps_the_given_patch():
    given = Spec.builtin().patch(PATCH)
    result = oxedi.parse(read(LARGEST), spec=given)
    assert "ZZ" in result.spec.patch({"name": "mine"}).loops()


@pytest.mark.parametrize("version", [Version.V5010, Version.V4010])
def test_the_envelope_lists_each_envelope_loop_outermost_first(version):
    loops = Spec.builtin(version).envelope()
    assert [
        (l.name, l.trigger, l.end, l.opener_element, l.closer_element, l.count_element)
        for l in loops
    ] == [
        ("interchange", b"ISA", b"IEA", 13, 2, 1),
        ("group", b"GS", b"GE", 6, 2, 1),
        ("transaction", b"ST", b"SE", 2, 2, 1),
    ]


def test_an_envelope_loop_is_a_frozen_value():
    first = Spec.builtin().envelope()[0]
    assert repr(first) == (
        "EnvelopeLoop(name='interchange', trigger=b'ISA', end=b'IEA', "
        "opener_element=13, closer_element=2, count_element=1)"
    )
    assert first == Spec.builtin().envelope()[0]
    assert hash(first) == hash(Spec.builtin().envelope()[0])
    with pytest.raises(AttributeError):
        setattr(first, "name", "x")
    assert isinstance(first, oxedi.EnvelopeLoop)


def test_the_compat_package_ships_as_the_subpackages_data():
    assert json.loads(PACKAGE)["package"]["id"] == "edi-835-parser/patch/005010/835/X221A1"
    assert not hasattr(oxedi._core, "EDI_835_PARSER_PACKAGE")


def test_a_patch_adds_syntax_rules_that_to_json_keeps():
    spec = Spec.builtin().patch({"segments": {"N1": {"syntax": ["P0304"]}}})
    assert json.loads(spec.to_json())["segments"]["N1"]["syntax"] == ["P0304"]


def test_a_bad_syntax_rule_raises_spec_error():
    with pytest.raises(SpecError) as info:
        Spec.builtin().patch({"segments": {"N1": {"syntax": ["P03"]}}})
    assert "N1" in str(info.value)
    assert "P03" in str(info.value)


def test_a_loop_under_two_parents_is_listed_once():
    loops = {
        "top": {"trigger": {"segment": "ST"}, "end": "SE"},
        "a": {"parent": "top", "trigger": {"segment": "AA"}},
        "b": {"parent": "a", "trigger": {"segment": "BB"}},
        "c": {"parent": "b", "trigger": {"segment": "CC"}},
        "claim": {"parent": ["b", "c"], "trigger": {"segment": "CM"}},
        "line": {"parent": "claim", "trigger": {"segment": "LN"}},
    }
    spec = Spec.from_json(json.dumps({"name": "t", "loops": loops}))
    assert spec.loops() == ["a", "b", "c", "claim", "line", "top"]
    assert repr(spec) == "Spec(name='t', loops=6, tables=1)"
    assert spec.trigger_segment("claim") == b"CM"


def test_spec_tables_lists_a_table_set():
    spec = oxedi.Spec.builtin()
    assert spec.tables() == ["adjustments", "claims", "payments", "provider_adjustments", "services", "edges"]
    every = spec.tables(which=oxedi.TableSet.ALL)
    assert every[:6] == spec.tables()
    assert len(every) == 33
    pa = pytest.importorskip("pyarrow")
    schema = spec.schema(which=oxedi.TableSet.ALL)
    assert list(schema) == every
    assert schema["2100"].field("transaction").metadata == {b"oxedi.parent": b"transaction"}
    assert list(spec.schema()) == spec.tables()
    assert isinstance(schema["2100"], pa.Schema)


UNDERIVABLE = oxedi.Spec.builtin().patch({"tables": {"group": {"loops": ["group"]}}})
UNDERIVABLE_TEXT = (
    'table "group": the name "group" is taken by an automatic table, which each loop that repeats '
    "and each segment that repeats inside a loop gets; choose another name"
)
ALL = oxedi.TableSet.ALL


@pytest.mark.parametrize(
    "ask",
    [
        lambda data, path: oxedi.parse(data, spec=UNDERIVABLE, tables=ALL),
        lambda data, path: oxedi.parse_file(path, spec=UNDERIVABLE, tables=ALL),
        lambda data, path: oxedi.stream(data, spec=UNDERIVABLE, tables=ALL),
        lambda data, path: UNDERIVABLE.tables(which=ALL),
        lambda data, path: UNDERIVABLE.schema(which=ALL),
        lambda data, path: oxedi.parse(data, spec=UNDERIVABLE).tables["nope"],
    ],
    ids=["parse", "parse_file", "stream", "tables", "schema", "lookup"],
)
def test_a_spec_that_cannot_derive_its_tables_raises_spec_error_with_the_core_text(ask, tmp_path):
    path = tmp_path / "file.835"
    path.write_bytes(read("balanced_5010_sample.txt"))
    with pytest.raises(SpecError) as info:
        ask(read("balanced_5010_sample.txt"), path)
    assert str(info.value) == UNDERIVABLE_TEXT


def test_the_stream_start_error_is_a_spec_error_and_a_value_error():
    with pytest.raises(ValueError) as info:
        oxedi.stream(read("balanced_5010_sample.txt"), spec=UNDERIVABLE, tables=ALL)
    assert isinstance(info.value, SpecError)


def test_a_default_reading_does_not_derive_the_tables_of_such_a_spec():
    result = oxedi.parse(read("balanced_5010_sample.txt"), spec=UNDERIVABLE)
    assert list(result.tables) == UNDERIVABLE.tables()
