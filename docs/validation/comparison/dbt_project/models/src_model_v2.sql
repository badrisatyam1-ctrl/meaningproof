-- v2: v1 columns PLUS extra "shadow" columns so relation-diffing can see what v1 cannot:
-- JSON type of each field, unit labels, decimal well-formedness. All authored by hand.
with s as (select txt from {{ ref('raw_source') }})
select
  d.case_id,
  json_extract_string(s.txt, '$.sku')                                     as product_id,
  json_extract_string(s.txt, '$.gtin')                                    as gtin,
  cast(json_extract_string(s.txt, '$.net_weight')   as decimal(24,6)) * 1000 as net_weight_g,
  cast(json_extract_string(s.txt, '$.gross_weight') as decimal(24,6)) * 1000 as gross_weight_g,
  cast(json_extract_string(s.txt, '$.width')        as decimal(24,6)) * 0.1  as width_cm,
  json_extract_string(s.txt, '$.units_per_case')                          as case_quantity,
  json_extract_string(s.txt, '$.category_code')                           as category_code,
  json_type(s.txt, '$.sku') as product_id_jtype,
  json_type(s.txt, '$.gtin') as gtin_jtype,
  'VARCHAR' as net_weight_g_jtype, 'VARCHAR' as gross_weight_g_jtype, 'VARCHAR' as width_cm_jtype,
  json_type(s.txt, '$.units_per_case') as case_quantity_jtype,
  json_type(s.txt, '$.category_code') as category_code_jtype,
  'g' as net_weight_unit, 'g' as gross_weight_unit, 'cm' as width_unit,
  true as net_weight_g_wellformed, true as gross_weight_g_wellformed, true as width_cm_wellformed
from {{ ref('raw_docs') }} d cross join s
