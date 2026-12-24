# TEMPORARY (JAV-18): run queries.sql in the R package's DuckDB (the mingw host).
args <- commandArgs(trailingOnly = TRUE)
extension <- args[1]; queries <- args[2]; out <- args[3]
dir.create(out, recursive = TRUE, showWarnings = FALSE)
library(DBI)
cat("R duckdb package:", as.character(packageVersion("duckdb")), "\n")
con <- dbConnect(duckdb::duckdb(config = list(allow_unsigned_extensions = "true")))
print(dbGetQuery(con, "SELECT version() AS version, (SELECT platform FROM pragma_platform()) AS platform"))
dbExecute(con, sprintf("LOAD '%s'", extension))
print(dbGetQuery(con, "SELECT extension_name, loaded, extension_version FROM duckdb_extensions() WHERE extension_name = 'oxedi'"))
for (line in readLines(queries, encoding = "UTF-8")) {
  if (nzchar(trimws(line))) dbExecute(con, gsub("{OUT}", out, line, fixed = TRUE))
}
cat("statements ok\n")
dbDisconnect(con, shutdown = TRUE)
