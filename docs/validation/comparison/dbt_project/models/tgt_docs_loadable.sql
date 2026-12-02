-- json_extract raises on invalid JSON, so unparseable files must be filtered out before extraction
select * from {{ ref('raw_docs') }} where json_valid(txt)
