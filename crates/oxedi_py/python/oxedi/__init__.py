"""Lossless, fast, data-driven X12 EDI parser and writer for the 835 and the 837P.

``parse`` reads a whole file into a document, typed tables and diagnostics.
``read_table`` reads one table alone.
``stream`` yields the tables in batches, one per closed loop instance.
``write`` turns tables back into an interchange.
Tables export to Arrow through the PyCapsule interface, so Polars, pyarrow
or DuckDB read them without copying.
"""

from __future__ import annotations

import importlib.metadata
import os
from typing import Optional, Union

from ._core import (
    Batch,
    ByAuto,
    Capability,
    CaseReport,
    Change,
    ChangeKind,
    DateMode,
    Delimiters,
    DelimitersAuto,
    Diagnostic,
    Document,
    ElementSource,
    Envelope,
    EnvelopeLoop,
    GroupAuto,
    GroupSource,
    GuideAuto,
    Invalid,
    KitBroken,
    KitDifference,
    KitDiffers,
    KitEnd,
    KitOutput,
    KitPassed,
    KitReport,
    Mask,
    ParseError,
    Result,
    Segment,
    SegmentRange,
    SegmentRangeAuto,
    Spec,
    SpecAuto,
    SpecError,
    Stream,
    Table,
    TableSet,
    Tables,
    TablesAuto,
    TransactionSet,
    Valid,
    Version,
    VersionAuto,
    WriteFinding,
    kit_files,
    parse,
    parse_document,
    read_table,
    run_kit,
    stream,
    validate_stack,
)
from ._json import JsonObject, JsonValue
from ._write import WriteError, write

__version__ = importlib.metadata.version("oxedi")

__all__ = [
    "Batch",
    "ByAuto",
    "Capability",
    "CaseReport",
    "Change",
    "ChangeKind",
    "DateMode",
    "Delimiters",
    "DelimitersAuto",
    "Diagnostic",
    "Document",
    "ElementSource",
    "Envelope",
    "EnvelopeLoop",
    "GroupAuto",
    "GroupSource",
    "GuideAuto",
    "Invalid",
    "JsonObject",
    "JsonValue",
    "KitBroken",
    "KitDifference",
    "KitDiffers",
    "KitEnd",
    "KitOutput",
    "KitPassed",
    "KitReport",
    "Mask",
    "ParseError",
    "Result",
    "Segment",
    "SegmentRange",
    "SegmentRangeAuto",
    "Spec",
    "SpecAuto",
    "SpecError",
    "Stream",
    "Table",
    "TableSet",
    "Tables",
    "TablesAuto",
    "TransactionSet",
    "Valid",
    "Version",
    "VersionAuto",
    "WriteError",
    "WriteFinding",
    "__version__",
    "kit_files",
    "parse",
    "parse_document",
    "parse_file",
    "read_table",
    "run_kit",
    "stream",
    "validate_stack",
    "write",
]


def parse_file(
    path: Union[str, "os.PathLike[str]"],
    spec: Union[Spec, SpecAuto] = SpecAuto.FROM_FILE,
    delimiters: Union[Delimiters, DelimitersAuto] = DelimitersAuto.FROM_HEADER,
    mask: Optional[Mask] = None,
    tables: TableSet = TableSet.DECLARED,
) -> Result:
    """Reads the file at ``path`` in binary mode and parses it."""
    with open(path, "rb") as handle:
        data = handle.read()
    return parse(data, spec=spec, delimiters=delimiters, mask=mask, tables=tables)
