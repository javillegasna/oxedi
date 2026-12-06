"""The defaults the core chooses: one choice class per parameter."""

import datetime
import json

import oxedi
import pytest

from conftest import read


def test_a_member_of_another_parameter_is_refused():
    data = read("balanced_5010_sample.txt")
    with pytest.raises(TypeError, match="must be a Spec or SpecAuto.FROM_FILE, not DelimitersAuto"):
        oxedi.parse(data, spec=oxedi.DelimitersAuto.FROM_HEADER)
    with pytest.raises(TypeError, match="must be a Delimiters or DelimitersAuto.FROM_HEADER, not SpecAuto"):
        oxedi.parse(data, delimiters=oxedi.SpecAuto.FROM_FILE)


@pytest.mark.parametrize(
    ("value", "kind"), [(1, "int"), (None, "NoneType")], ids=["int", "none"]
)
def test_a_value_that_is_not_a_spec_is_refused(value, kind):
    with pytest.raises(TypeError) as info:
        oxedi.parse(read("balanced_5010_sample.txt"), spec=value)
    assert str(info.value) == f"must be a Spec or SpecAuto.FROM_FILE, not {kind}"
    assert info.value.__notes__ == ["while processing 'spec'"]


def test_a_group_code_of_none_is_refused():
    with pytest.raises(TypeError) as info:
        oxedi.Envelope(
            sender_id="S",
            receiver_id="R",
            date=datetime.date(2024, 1, 1),
            time=datetime.time(1),
            application_sender=None,
        )
    assert str(info.value) == "must be a str or GroupAuto.FROM_INTERCHANGE, not NoneType"


# An 837P interchange cut to its envelope: what selects a built-in is GS08.
PROFESSIONAL = (
    b"ISA*00*          *00*          *ZZ*SENDER         *ZZ*RECEIVER       *260101*1200*^*00501*000000001*0*P*:~"
    b"GS*HC*SENDER*RECEIVER*20260101*1200*1*X*005010X222A1~ST*837*0001*005010X222A1~SE*2*0001~"
    b"GE*1*1~IEA*1*000000001~"
)


def builtin_837p() -> oxedi.Spec:
    packages = oxedi.Spec.builtin_packages()
    (top,) = [text for text in packages if json.loads(text)["package"]["id"] == "oxedi/guide/005010/837/X222A1"]
    return oxedi.Spec.from_packages(top, packages)


def test_an_837p_file_reads_with_the_837p_built_in_and_has_only_the_edges_table(tmp_path):
    path = tmp_path / "claims.837"
    path.write_bytes(PROFESSIONAL)
    for result in (oxedi.parse(PROFESSIONAL), oxedi.parse_file(path)):
        assert result.spec.to_json() == builtin_837p().to_json()
        assert result.tables.keys() == ["edges"]
        with pytest.raises(KeyError):
            result.tables["claims"]
    assert oxedi.parse_document(PROFESSIONAL)[1].to_json() == builtin_837p().to_json()
    for batch in oxedi.stream(PROFESSIONAL):
        assert batch.tables.spec.to_json() == builtin_837p().to_json()
        assert batch.tables.keys() == ["edges"]


VERSIONS = {oxedi.Version.V5010: '"005010X221A1"', oxedi.Version.V4010: '"004010X091A1", "004010X091", "004010"'}


def refused(version: oxedi.Version) -> str:
    return (
        'segment #2 ST01 holds "837", not a code the spec reads there ("835"), and the file declares no '
        f"version the spec covers at GS08 ({VERSIONS[version]}): it is another transaction set or guide "
        "than the spec reads; read it with a spec of its own"
    )


@pytest.mark.parametrize("version", oxedi.Version.all(), ids=lambda version: str(version))
def test_an_837_file_read_with_an_835_spec_is_refused(version):
    with pytest.raises(oxedi.ParseError) as info:
        oxedi.parse(PROFESSIONAL, spec=oxedi.Spec.builtin(version))
    assert str(info.value) == refused(version)


def test_an_837_file_no_built_in_declares_is_refused_by_the_default_835():
    institutional = PROFESSIONAL.replace(b"005010X222A1", b"005010X223A2")
    with pytest.raises(oxedi.ParseError) as info:
        oxedi.parse(institutional)
    assert str(info.value) == refused(oxedi.Version.V5010)


def test_a_wrong_transaction_code_under_the_specs_own_version_is_read_with_its_diagnostic():
    typo = PROFESSIONAL.replace(b"HC", b"HP").replace(b"005010X222A1", b"005010X221A1").replace(b"ST*837", b"ST*853")
    result = oxedi.parse(typo)
    assert any(diagnostic.segment == 2 and diagnostic.element == 1 for diagnostic in result.diagnostics), result.diagnostics


def test_a_stream_reads_an_837_file_with_the_spec_given_and_reports_its_header():
    batches = list(oxedi.stream(PROFESSIONAL, spec=oxedi.Spec.builtin()))
    diagnostics = [diagnostic for batch in batches for diagnostic in batch.diagnostics]
    assert any(diagnostic.element == 1 and diagnostic.segment == 2 for diagnostic in diagnostics), diagnostics
