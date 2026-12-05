"""What the tests of the readers share."""

import pathlib
import tempfile
import unittest

from tools.packages.maps.errors import MapError


def raised_by(call, name, text):
    """The text of the `MapError` that `call` raises on a file `name` holding `text`."""
    with tempfile.TemporaryDirectory() as folder:
        path = pathlib.Path(folder) / name
        path.write_text(text)
        with unittest.TestCase().assertRaises(MapError) as raised:
            call(path)
    return str(raised.exception)
