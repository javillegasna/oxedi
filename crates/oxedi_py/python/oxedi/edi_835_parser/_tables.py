"""The compat spec, and its tables as Python columns split per transaction."""

from __future__ import annotations

import functools
from collections import defaultdict
from typing import Optional, Tuple

from .. import ParseError, parse
from ._convert import STRIPPED, ints
from ._patch import TABLES, spec
from ._unpad import any_padded as _padded
from ._unpad import unpad


@functools.cache
def interchange_trigger() -> bytes:
    """The segment id that opens the compat spec's outermost envelope loop (an interchange)."""
    return spec().envelope()[0].trigger


def position(table: str, column: str) -> Tuple[int, Optional[int]]:
    """The element and component (``None`` for a whole element) that
    ``column`` of ``table`` reads, as the compat spec compiles it."""
    source = spec().column_source(table, column)
    return source.element, source.component


SERVICE_DATE, _ = position("rows_service_dates", "date")
CLAIM_DATE, _ = position("rows_claim_dates", "date")


class Rows:
    """One table's rows of one transaction: an Arrow table, read as columns of
    Python values on demand."""

    def __init__(self, table):
        self.table = table
        self._columns = {}
        self._groups = {}

    @classmethod
    def empty(cls):
        """A table with no rows, whose every column reads as empty."""
        return cls(None)

    def __len__(self):
        return 0 if self.table is None else self.table.num_rows

    def __getitem__(self, column):
        if column not in self._columns:
            self._columns[column] = [] if self.table is None else self.table.column(column).to_pylist()
        return self._columns[column]

    def under(self, parent, key):
        """Positions of the rows whose ``parent`` column is ``key``, in file
        order: the join from one loop level's table to the level it nests in."""
        if parent not in self._groups:
            groups = defaultdict(list)
            for at, value in enumerate(self[parent]):
                groups[value].append(at)
            self._groups[parent] = groups
        return self._groups[parent].get(key, [])


BOM = b"\xef\xbb\xbf"


def opening(view, trigger):
    """The offset of ``trigger`` when ``view`` is a UTF-8 byte order mark, then
    optional whitespace (any ASCII byte ``str.strip`` removes), then
    ``trigger``; otherwise ``None``. Parsing starts at that offset, so the
    parser never sees the mark or the whitespace."""
    if bytes(view[:len(BOM)]) != BOM:
        return None
    at = len(BOM)
    while at < len(view) and view[at] in STRIPPED:
        at += 1
    return at if bytes(view[at:at + len(trigger)]) == trigger else None


def _floats(table):
    """``table`` with its decimal columns as float64, the library's ``float``
    of each value: the decimal's exact text read as the nearest double."""
    import pyarrow as pa

    for at, field in enumerate(table.schema):
        if pa.types.is_decimal(field.type):
            column = table.column(at).cast(pa.string()).cast(pa.float64())
            table = table.set_column(at, pa.field(field.name, pa.float64(), field.nullable), column)
    return table


def _split(table, column, keys):
    """For each key, the slice of ``table`` whose ``column`` equals it; rows
    are in file order, so each transaction's rows are contiguous."""
    import numpy as np
    import pyarrow as pa

    ids = ints(table.column(column))
    if len(ids) and np.any(ids[1:] < ids[:-1]):
        return [table.filter(pa.array(ids == key)) for key in keys]
    starts = np.searchsorted(ids, keys, side="left")
    ends = np.searchsorted(ids, keys, side="right")
    return [table.slice(int(a), int(b - a)) for a, b in zip(starts, ends)]


def load(data):
    """Parses ``data`` (bytes or any buffer) with the compat spec, with the GIL
    released, and returns the document and, per transaction, the tables
    limited to its rows (split in one pass over each table). A table column
    cannot read a value from an enclosing loop, so each loop level is its own
    table, gathered through the parent-row columns (``payment``, ``claim``,
    ``service``).

    The library builds one transaction set from any file, reading whatever
    segments it recognises:
    - input that does not start with the interchange's opening segment gives
      one part with every table empty and no document;
    - a UTF-8 byte order mark before that segment (with or without
      whitespace between them) stays glued to the first segment in the
      library, which then misses only the interchange, so the input is parsed
      from that segment on and the interchange rows are left out; if that
      parse fails, the result is the part with every table empty, since the
      library never reads the segment that failed;
    - an interchange without transactions gives one part with only its
      interchange rows.
    Any other ``ParseError`` (an opening segment that cannot be read, with
    no mark before it) propagates.

    The work runs in stages: find where parsing starts, parse, convert the
    compat tables, leave out the interchange rows after a mark, then split
    per transaction."""
    view = memoryview(data)
    trigger = interchange_trigger()
    start = opening(view, trigger)
    body = view if start is None else view[start:]
    try:
        result = parse(body, spec=spec())
    except ParseError:
        if start is None and bytes(view[:len(trigger)]) == trigger:
            raise
        return None, [{name: Rows.empty() for name in TABLES}]
    arrow = _arrow(result, body)
    if start is not None:
        arrow["rows_interchanges"] = arrow["rows_interchanges"].slice(0, 0)
    return result.document, _per_transaction(arrow)


def _arrow(result, body):
    """The compat tables of ``result`` as Arrow tables, decimals as floats
    and the cells the library strips unpadded; ``body`` is the parsed input."""
    import pyarrow as pa

    tables = {name: _floats(pa.table(result.tables[name])) for name in TABLES}
    padded = _padded(body, result.document.delimiters)
    return unpad(result.document, result.diagnostics, tables, padded)


# The column each table is split on: the payment's own row, else the payment
# it hangs from.
_SPLIT_BY = {"rows_payments": "row"}


def _per_transaction(arrow):
    """One part per payment, each table limited to that payment's rows and
    the interchange rows to its interchange; without payments, one part
    with only the interchange rows."""
    import pyarrow as pa

    interchanges = arrow.pop("rows_interchanges")
    payments = arrow["rows_payments"]
    if not payments.num_rows:
        empty = {name: table.slice(0, 0) for name, table in arrow.items()}
        return [_part(empty, interchanges)]
    keys = ints(payments.column("row"))
    split = {
        name: _split(table, _SPLIT_BY.get(name, "payment"), keys) for name, table in arrow.items()
    }
    rows = ints(interchanges.column("row"))
    return [
        _part(
            {name: tables[at] for name, tables in split.items()},
            interchanges.filter(pa.array(rows == interchange)),
        )
        for at, interchange in enumerate(ints(payments.column("interchange")))
    ]


def _part(tables, interchanges):
    """One transaction's tables as ``Rows``, its interchange rows last."""
    part = {name: Rows(table) for name, table in tables.items()}
    part["rows_interchanges"] = Rows(interchanges)
    return part
