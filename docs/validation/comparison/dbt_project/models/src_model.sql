-- SOURCE side, already converted to target units. Conversion logic (x1000, x0.1) is authored HERE, in SQL.
-- Source is replicated per case_id (pairing key) so every case has a row pair.
with s as (select txt from {{ ref('raw_source') }})
select
  d.case_id,
  json_extract_string(s.txt, '$.sku')                                     as product_id,
  json_extract_string(s.txt, '$.gtin')                                    as gtin,
  cast(json_extract_string(s.txt, '$.net_weight')   as decimal(24,6)) * 1000 as net_weight_g,
  cast(json_extract_string(s.txt, '$.gross_weight') as decimal(24,6)) * 1000 as gross_weight_g,
  cast(json_extract_string(s.txt, '$.width')        as decimal(24,6)) * 0.1  as width_cm,
  json_extract_string(s.txt, '$.units_per_case')                          as case_quantity,
  json_extract_string(s.txt, '$.category_code')                           as category_code
from {{ ref('raw_docs') }} d cross join s
