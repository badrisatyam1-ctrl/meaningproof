-- Hand-written DuckDB SQL verification of ERP->PIM product data.
-- Pairing key: case_id (= target file name). Raw JSON text is kept as VARCHAR so
-- json_type() can see string-vs-integer, JSON null vs missing key, and so that
-- json_valid()/json_keys() can detect truncation and duplicate keys.
-- {{DATA}} is replaced by the runner with the examples/supply-chain directory.

-- 1. Load raw text (no parsing, no type inference)
CREATE TABLE raw_source AS SELECT content AS txt FROM read_text('{{DATA}}/source.json');
CREATE TABLE raw_target AS
  SELECT regexp_extract(filename, '([^/]+)\.json$', 1) AS case_id, content AS txt
  FROM read_text('{{DATA}}/targets/*.json');
CREATE TABLE pairs AS
  SELECT t.case_id, s.txt AS s_txt, t.txt AS t_txt FROM raw_target t CROSS JOIN raw_source s;

-- 2. Rules (the "contract" lives here as data)
CREATE TABLE rules AS SELECT * FROM (VALUES
 ('sku-preserved',   'identity', '$.sku',            '$.product_id',     NULL,                  NULL,                  NULL, NULL, NULL::DECIMAL(10,4)),
 ('gtin-preserved',  'identity', '$.gtin',           '$.gtin',           NULL,                  NULL,                  NULL, NULL, NULL),
 ('net-weight',      'quantity', '$.net_weight',     '$.net_weight_g',   '$.net_weight_unit',   '$.net_weight_unit',   'kg', 'g',  1000),
 ('gross-weight',    'quantity', '$.gross_weight',   '$.gross_weight_g', '$.gross_weight_unit', '$.gross_weight_unit', 'kg', 'g',  1000),
 ('width',           'quantity', '$.width',          '$.width_cm',       '$.width_unit',        '$.width_unit',        'mm', 'cm', 0.1),
 ('units-per-case',  'identity', '$.units_per_case', '$.case_quantity',  NULL,                  NULL,                  NULL, NULL, NULL),
 ('category-code',   'identity', '$.category_code',  '$.category_code',  NULL,                  NULL,                  NULL, NULL, NULL)
) AS t(rule_id, kind, s_path, t_path, s_unit_path, t_unit_path, s_unit, t_unit, factor);

-- 3. Document-level checks (malformed input). Must run before any json_extract,
--    because DuckDB raises on invalid JSON instead of returning NULL.
CREATE TABLE doc_status AS
SELECT case_id, s_txt, t_txt,
  CASE
    WHEN NOT json_valid(s_txt) OR NOT json_valid(t_txt) THEN 'INVALID_JSON'
    WHEN len(list_distinct(json_keys(t_txt))) <> len(json_keys(t_txt)) THEN 'DUPLICATE_KEY'
    WHEN list_bool_or(list_transform(json_keys(t_txt), lambda k: json_type(t_txt, '$."' || k || '"') = 'DOUBLE'))
      THEN 'UNSUPPORTED_NUMBER'
  END AS doc_error
FROM pairs;

-- 4. Per-rule evaluation on loadable documents only
CREATE TABLE ev AS
SELECT d.case_id, r.rule_id, r.kind, r.factor, r.s_unit, r.t_unit,
  json_type(d.s_txt, r.s_path) AS s_type, json_type(d.t_txt, r.t_path) AS t_type,  -- NULL=missing, 'NULL'=json null
  json_extract(d.s_txt, r.s_path)::VARCHAR AS s_json, json_extract(d.t_txt, r.t_path)::VARCHAR AS t_json,
  json_extract_string(d.s_txt, r.s_path) AS s_str, json_extract_string(d.t_txt, r.t_path) AS t_str,
  json_extract_string(d.s_txt, r.s_unit_path) AS s_unit_actual, json_extract_string(d.t_txt, r.t_unit_path) AS t_unit_actual
FROM doc_status d CROSS JOIN rules r WHERE d.doc_error IS NULL;

-- Exact decimals only: strings of <=18 int digits and <=6 fraction digits. Anything else is
-- ERROR, never silently rounded (a plain CAST to DECIMAL(24,6) would round "2499.9999999").
CREATE TABLE ev2 AS
SELECT *,
  s_type = 'VARCHAR' AND regexp_full_match(s_str, '-?[0-9]{1,18}(\.[0-9]{1,6})?') AS s_wellformed,
  t_type = 'VARCHAR' AND regexp_full_match(t_str, '-?[0-9]{1,18}(\.[0-9]{1,6})?') AS t_wellformed,
  TRY_CAST(s_str AS DECIMAL(24,6)) * factor AS expected_dec,
  TRY_CAST(t_str AS DECIMAL(24,6)) AS actual_dec
FROM ev;

CREATE TABLE results AS
SELECT case_id, rule_id,
  CASE
    WHEN kind = 'identity' THEN CASE
      WHEN s_type IS NULL OR s_type = 'NULL' THEN 'ERROR'
      WHEN t_type IS NULL OR t_type = 'NULL' OR s_type <> t_type OR s_json <> t_json THEN 'FAIL'
      ELSE 'PASS' END
    ELSE CASE                                                  -- quantity
      WHEN NOT coalesce(s_wellformed, false) OR s_unit_actual IS DISTINCT FROM s_unit THEN 'ERROR'
      WHEN t_type IS NULL OR t_type = 'NULL' THEN 'FAIL'
      WHEN NOT t_wellformed THEN 'ERROR'
      WHEN t_unit_actual IS DISTINCT FROM t_unit THEN 'FAIL'
      WHEN actual_dec <> expected_dec THEN 'FAIL'
      ELSE 'PASS' END END AS outcome,
  CASE
    WHEN kind = 'identity' THEN CASE
      WHEN s_type IS NULL OR s_type = 'NULL' THEN 'SOURCE_ABSENT'
      WHEN t_type IS NULL THEN 'TARGET_ABSENT' WHEN t_type = 'NULL' THEN 'TARGET_NULL'
      WHEN s_type <> t_type THEN 'TYPE_MISMATCH' WHEN s_json <> t_json THEN 'VALUE_MISMATCH' ELSE 'OK' END
    ELSE CASE
      WHEN NOT coalesce(s_wellformed, false) OR s_unit_actual IS DISTINCT FROM s_unit THEN 'SOURCE_MALFORMED'
      WHEN t_type IS NULL THEN 'TARGET_ABSENT' WHEN t_type = 'NULL' THEN 'TARGET_NULL'
      WHEN NOT t_wellformed THEN 'MALFORMED_VALUE'
      WHEN t_unit_actual IS DISTINCT FROM t_unit THEN 'UNIT_MISMATCH'
      WHEN actual_dec <> expected_dec THEN 'VALUE_MISMATCH' ELSE 'OK' END END AS code,
  CASE WHEN kind = 'identity' THEN s_json ELSE s_str || ' ' || s_unit_actual END AS source_value,
  CASE WHEN kind = 'identity' THEN s_json ELSE expected_dec::VARCHAR || ' ' || t_unit END AS expected_target,
  CASE WHEN kind = 'identity' THEN t_json ELSE coalesce(t_json, '<missing>') || ' ' || coalesce(t_unit_actual, '<no unit>') END AS target_value
FROM ev2
UNION ALL
SELECT case_id, '(document)', 'ERROR', doc_error, NULL, NULL, NULL FROM doc_status WHERE doc_error IS NOT NULL;

-- 5. Output: one row per case/rule (non-PASS rows are the findings)
CREATE VIEW findings AS SELECT * FROM results WHERE outcome <> 'PASS' ORDER BY case_id, rule_id;
CREATE VIEW case_summary AS
SELECT case_id,
  CASE WHEN bool_or(rule_id='(document)') THEN 'ERROR' WHEN bool_or(outcome='FAIL') THEN 'FAIL'
       WHEN bool_or(outcome='ERROR') THEN 'ERROR' ELSE 'PASS' END AS headline,
  string_agg(rule_id || '=' || outcome || '/' || code, ', ' ORDER BY rule_id) FILTER (WHERE outcome <> 'PASS') AS non_pass
FROM results GROUP BY case_id ORDER BY case_id;
