---
template: viewer.html
hide:
  - navigation
  - toc
---

# Try it in your browser

Read an 835, an 837P or a file of any other [built-in guide](../customize/packages.md#guides-with-automatic-tables-only)
here, without installing anything. Drop a file on the viewer, choose one, or press **Try the sample**,
which opens a small synthetic 835.

<div>
<oxedi-viewer><p>The viewer has not loaded. It needs JavaScript and Chrome or Edge 123, Firefox 120, Safari 17.5, or a later version.</p></oxedi-viewer>
</div>

The first file you open starts the engine: DuckDB, compiled to WebAssembly, with the
[oxedi extension](../duckdb/index.md). Its files are about 36 MB before compression and come from
this site. A file over 20 MiB makes the viewer ask before it reads it. Opening another file
replaces the one that is open.

## What you see

A bar over the views draws the file's loops and diagnostics along the file, and you can zoom it.
Under it, the file opens in four views:

| View | What it shows |
|---|---|
| Loops | The file's facts (transaction set, version, segments, bytes, delimiters) and its loops as a tree you can fold. Choose a segment to see its elements, each with its position and name. |
| Diagnostics | Each problem oxedi found, as a card with its level, rule, place and value. You can filter them by level, and **Show in Loops** opens the segment a card names. The first 200 are drawn. |
| Text | The file, one segment per line, in file order. |
| SQL | Your own statement over the file's tables, the ones [`read_x12`](../duckdb/reading.md) gives, run in the page. The view lists the file's tables with their rows, those with none under one line, and offers examples made from them; a result shows up to 10,000 rows and downloads as CSV. |

The tables of every set but the 835 are the [automatic ones](../reference/tables.md#automatic-tables):
they have many columns, and a name that starts with a digit needs double quotes, as in `FROM "2300"`.
With the mask on, their amounts read NULL. The examples are made from the tables that hold rows in your
file: the rows of the largest, a table joined to the one above it through its reference column, and
[an element that repeats](../duckdb/reading.md#read-elements-that-repeat), one row per repetition. Such
an element is one cell in a result, a list of its repetitions.

## The mask

**Mask patient data** is on when the page opens, and the viewer reads the file with the
[same mask](../python/without-patient-data.md) as the Python package and `read_x12`. While it is on:

- Loops and Text show each segment's identifier and not its text, and a segment's elements show
  their names and not their values.
- The tables of the SQL view hold tokens and years where the spec says patient data sits, and the values the diagnostics quote hold them everywhere but at the places it declares clear.
  Columns the spec declares clear, such as the payer's name and address or the payee's name, stay as they are.

The mask keeps those values out of what the viewer shows; it does not change your file. Its key is
random, made in the page and kept only in memory. Switch the mask off to read the file as it is.

A malformed segment can still show data while the mask is on: the identifier shown is whatever
comes first in the segment, and a diagnostic can quote it. Look before you share a screenshot.

## Where your file goes

There is no server behind this page: the site is static files, and the engine that reads your
file runs in your browser. You can check that the file is not sent anywhere:

1. Open the browser's developer tools and go to the **Network** tab.
2. Open a file. The first one makes three requests to this site, for the engine's files.
3. After those, no request appears: change views, run a statement, switch the mask, open
   another file.

Like every page of this site, the page itself asks for the site's files when it loads, and its
theme asks Google Fonts for its fonts and GitHub for the repository's figures. That happens
before you choose a file.

## What it does not do

- It only reads. It does not edit or write a file.
- It opens one file at a time.
- It does not validate with pyx12, which is a Python library. Use the
  [Python package](../python/pyx12.md) for that.

## Next

- [Get started](index.md): parse the same file in Python.
- [The 835 in five minutes](the-835.md): what the segments and loops mean.
