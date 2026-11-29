"""The defaults the core chooses: one choice class per parameter."""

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

