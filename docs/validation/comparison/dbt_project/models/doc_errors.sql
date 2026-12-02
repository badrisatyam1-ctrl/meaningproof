-- EXTRA hand-written SQL (not audit_helper): document-level malformed-input checks, same logic as verify.sql
select case_id,
  case when not json_valid(txt) then 'INVALID_JSON'
       when len(list_distinct(json_keys(txt))) <> len(json_keys(txt)) then 'DUPLICATE_KEY'
       when list_bool_or(list_transform(json_keys(txt), lambda k: json_type(txt, '$."' || k || '"') = 'DOUBLE')) then 'UNSUPPORTED_NUMBER'
  end as doc_error
from {{ ref('raw_docs') }}
