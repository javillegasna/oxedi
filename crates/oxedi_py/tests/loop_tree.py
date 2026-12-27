"""The loops oxedi and pyx12 put each segment of a file in, compared."""

import collections
import io
import re
import xml.etree.ElementTree as ET

import pyx12.params
import pyx12.x12n_document

# pyx12's names of the envelope loops, as oxedi names them.
ENVELOPES = {"ISA_LOOP": "interchange", "GS_LOOP": "group", "ST_LOOP": "transaction"}
# pyx12's wrappers of the tables of a transaction, which name no loop of the guide.
TABLES = re.compile("HEADER|DETAIL|FOOTER|TABLE2.*")


def _pyx12_paths(data):
    """Each segment pyx12 reads, in order, as its id and its enclosing loops,
    outermost first, from pyx12's XML rendering. A loop is its id and its
    1-based ordinal among the loops of that id from the start of the file:
    pyx12 writes one element per loop instance."""
    xml = io.StringIO()
    pyx12.x12n_document.x12n_document(
        param=pyx12.params.ParamsBase(),
        src_file=io.StringIO(data.decode("ascii")),
        fd_997=None,
        fd_html=None,
        fd_xmldoc=xml,
    )
    found = []
    counts = collections.Counter()

    def walk(node, loops):
        for child in node:
            if child.tag == "loop":
                loop = child.get("id")
                counts[loop] += 1
                walk(child, loops + [(loop, counts[loop])])
            elif child.tag == "seg":
                found.append((child.get("id"), loops))

    walk(ET.fromstring(xml.getvalue()), [])
    return found


def assert_nested_as_pyx12(data, result):
    """Every segment of the transactions of `data` is in the same loops in `result`, oxedi's
    reading, and in pyx12's."""
    document = result.document
    read = _pyx12_paths(data)
    # The line break after the last terminator is a segment of its own, with no id.
    indexes = [i for i in range(len(document)) if bytes(document[i].id)]
    assert [segment_id for segment_id, _ in read] == [
        bytes(document[i].id).decode("ascii") for i in indexes
    ], "pyx12 and oxedi split the file into different segments"
    # The segments of a transaction's tables: from the one after ST to the one before SE.
    body = [
        (indexes[n], loops)
        for n, (_, loops) in enumerate(read)
        if any(TABLES.fullmatch(loop) for loop, _ in loops)
    ]
    assert body, "pyx12 placed no segment in a transaction"
    expected = [
        [(ENVELOPES.get(loop, loop), ordinal) for loop, ordinal in loops if not TABLES.fullmatch(loop)]
        for _, loops in body
    ]
    paths = document.loop_paths(result.spec, [index for index, _ in body])
    assert paths == expected
