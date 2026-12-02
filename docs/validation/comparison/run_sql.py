"""Runs verify.sql (DuckDB) against examples/supply-chain and prints per-case results.

usage: python run_sql.py <path-to-examples/supply-chain>
"""
import pathlib
import sys

import duckdb

data = sys.argv[1]
sql = (pathlib.Path(__file__).parent / "verify.sql").read_text().replace("{{DATA}}", data)
con = duckdb.connect()
con.execute(sql)
print("--- case_summary")
for row in con.sql("select * from case_summary").fetchall():
    print(row)
print("--- findings")
for row in con.sql("select * from findings").fetchall():
    print(row)
print("--- pass rows", con.sql("select count(*) from results where outcome='PASS'").fetchall())
