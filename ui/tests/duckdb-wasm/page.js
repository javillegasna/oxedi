// The test page: the engine and the extension from the same origin, one call per step in
// `window.oxediTest`, every query from the queries.json the native side runs. Results are read cell
// by cell: Arrow's builders from JS arrays use `new Function`, which the page's policy refuses.
import { AsyncDuckDB, VoidLogger } from "@duckdb/duckdb-wasm";

import queries from "../../../crates/oxedi_duckdb/test/wasm/queries.json";

const db = new AsyncDuckDB(new VoidLogger(), new Worker("/duckdb/duckdb-browser-base.worker.js"));
await db.instantiate(new URL("/duckdb/duckdb-base.wasm", location.href).href);
await db.open({ extensionRepository: `${location.origin}/extensions`, allowUnsignedExtensions: true });
const conn = await db.connect();
await conn.query("LOAD oxedi");

const fill = (template, values) =>
  Object.entries(values).reduce((sql, [name, value]) => sql.replaceAll(`$${name}`, value), template);

// The rows of a result as arrays of cells, a BIGINT as a Number.
async function rows(sql) {
  const table = await conn.query(sql);
  return table.toArray().map((row) => table.schema.fields.map((field) => {
    const cell = row[field.name];
    return typeof cell === "bigint" ? Number(cell) : cell;
  }));
}

async function tables() {
  return (await rows(queries.tables)).map(([name]) => name);
}

window.oxediTest = {
  async info() {
    const [[platform]] = await rows("SELECT platform FROM pragma_platform()");
    return { version: await db.getVersion(), platform };
  },
  async register(name, base64) {
    await db.registerFileBuffer(name, Uint8Array.from(atob(base64), (char) => char.charCodeAt(0)));
  },
  async read(file, masked) {
    const read = {};
    for (const table of await tables()) {
      const mask = masked ? queries.mask : "";
      [read[table]] = await rows(fill(queries.rows, { lines: queries.lines, file, table, mask }));
    }
    return read;
  },
  async lines(file, table, masked) {
    return (await rows(fill(queries.lines, { file, table, mask: masked ? queries.mask : "" }))).map(([, l]) => l);
  },
  async copy(file) {
    const parts = (await tables()).filter((table) => !queries.copy_skips.includes(table));
    const list = parts.map((table) => fill(queries.copy_table, { file, table })).join(", ");
    const target = "oxedi-copy.835";
    // A file DuckDB-WASM was not told about starts as one uninitialised byte that the extension's
    // writes do not truncate, and DuckDB writes through tmp_<target> once the target exists.
    for (const name of [target, `tmp_${target}`]) await db.registerFileBuffer(name, new Uint8Array(0));
    await conn.query(fill(queries.copy, { tables: list, target }));
    return (await rows(fill(queries.copied, { target })))[0];
  },
  async ranged() {
    // The file, the table and the range are bound, as a page that takes them from a user must;
    // the engine binds a JS number as a DOUBLE, which the query casts.
    const read = {};
    const statement = await conn.prepare(queries.ranged);
    for (const table of queries.range_tables) {
      const result = await statement.query(queries.range_file, table, ...queries.range);
      read[table] = result.toArray().flatMap((row) => [Number(row.rows), row.digest]);
    }
    await statement.close();
    return read;
  },
  async pattern() {
    // The first line: the engine adds the statement and a caret under the call after it.
    return conn.query(queries.pattern).then(() => "the pattern was expanded", (e) => e.message.split("\n")[0]);
  },
};
