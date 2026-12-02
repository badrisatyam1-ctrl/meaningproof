-- one row per target file, raw JSON text (no parsing)
select regexp_extract(filename, '([^/]+)\.json$', 1) as case_id, content as txt
from read_text('{{ var("data_dir") }}/targets/*.json')
