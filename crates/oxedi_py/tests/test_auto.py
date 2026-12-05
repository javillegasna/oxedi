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


def test_an_837p_file_reads_with_the_837p_built_in_and_has_no_tables_yet(tmp_path):
    path = tmp_path / "claims.837"
    path.write_bytes(PROFESSIONAL)
    for result in (oxedi.parse(PROFESSIONAL), oxedi.parse_file(path)):
        assert result.spec.to_json() == builtin_837p().to_json()
        assert result.tables.keys() == []
        with pytest.raises(KeyError):
            result.tables["claims"]
    assert oxedi.parse_document(PROFESSIONAL)[1].to_json() == builtin_837p().to_json()
    for batch in oxedi.stream(PROFESSIONAL):
        assert batch.tables.spec.to_json() == builtin_837p().to_json()
        assert batch.tables.keys() == []
