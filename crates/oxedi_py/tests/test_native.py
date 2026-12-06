import sys

import pytest

import oxedi
from conftest import LARGEST, parse_named


def test_the_835_figures_are_not_methods_of_result():
    for name in ("summary", "count_claims", "count_patients", "sum_payments", "payer", "payee"):
        assert not hasattr(oxedi.Result, name)


def test_a_table_reaches_polars_and_pandas():
    pl = pytest.importorskip("polars")
    pytest.importorskip("pandas")
    tables = parse_named(LARGEST).tables
    frame = tables["claims"].to_polars()
    assert frame.height == 1332
    assert frame.schema["charge_amount"] == pl.Decimal(38, 2)
    assert tables["claims"].to_pandas().shape == (1332, 28)
    frames = tables.to_polars()
    assert list(frames) == tables.keys()
    assert frames["services"].height == 6192
    assert list(tables.to_pandas()) == tables.keys()


@pytest.mark.parametrize("method, module, extra", [
    ("to_polars", "polars", "polars"),
    ("to_pandas", "pandas", "pandas"),
    ("to_pandas", "pyarrow", "pandas"),
])
@pytest.mark.parametrize("owner", ["Table", "Tables"])
def test_a_missing_extra_is_named(monkeypatch, owner, method, module, extra):
    tables = parse_named("edi835_test_file.RMT").tables
    target = tables["claims"] if owner == "Table" else tables
    monkeypatch.setitem(sys.modules, module, None)
    with pytest.raises(ImportError) as info:
        getattr(target, method)()
    assert str(info.value) == (
        f'{owner}.{method} needs {module}, which is not installed; '
        f'install it with: pip install "oxedi[{extra}]"'
    )
    assert isinstance(info.value.__cause__, ImportError)
