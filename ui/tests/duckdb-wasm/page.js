// The page of the DuckDB-WASM test. It starts the engine from same-origin files, loads the oxedi
// extension from the same origin and gives the driver one call per step as `window.oxediTest`.
// Every query comes from the queries.json the native side runs, so both builds answer the same SQL.
// Results are read cell by cell from the Arrow table the engine returns: Arrow's builders from JS
// arrays compile code with `new Function`, which the page's policy refuses.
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
    const mask = masked ? queries.mask : "";
    return (await rows(fill(queries.lines, { file, table, mask }))).map(([, line]) => line);
  },
  async copy(file) {
    const parts = (await tables()).filter((table) => !queries.copy_skips.includes(table));
    const list = parts.map((table) => fill(queries.copy_table, { file, table })).join(", ");
    const target = "oxedi-copy.835";
    await conn.query(fill(queries.copy, { tables: list, target }));
    return (await rows(fill(queries.copied, { target })))[0];
  },
  async pattern() {
    // The engine adds the statement and a caret under the call after the first line.
    const refused = (error) => error.message.split("\n")[0];
    return conn.query(queries.pattern).then(() => "the pattern was expanded", refused);
  },
};
