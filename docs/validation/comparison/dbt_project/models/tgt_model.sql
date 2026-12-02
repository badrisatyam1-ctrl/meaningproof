-- TARGET side, naive-but-reasonable typing: ids as text, weights/width as exact decimals (try_cast -> NULL if malformed)
select
  case_id,
  json_extract_string(txt, '$.product_id')                              as product_id,
  json_extract_string(txt, '$.gtin')                                    as gtin,
  try_cast(json_extract_string(txt, '$.net_weight_g')   as decimal(24,6)) as net_weight_g,
  try_cast(json_extract_string(txt, '$.gross_weight_g') as decimal(24,6)) as gross_weight_g,
  try_cast(json_extract_string(txt, '$.width_cm')       as decimal(24,6)) as width_cm,
  json_extract_string(txt, '$.case_quantity')                           as case_quantity,
  json_extract_string(txt, '$.category_code')                           as category_code
from {{ ref('tgt_docs_loadable') }}
