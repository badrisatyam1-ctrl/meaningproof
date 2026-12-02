{# usage: dbt run-operation run_audit --args '{mode: all_columns, suffix: ""}' #}
{% macro run_audit(mode, suffix='') %}
  {% set a = ref('src_model' ~ suffix) %}
  {% set b = ref('tgt_model' ~ suffix) %}
  {% if mode == 'all_columns' %}
    {% set q %}select * from ({{ audit_helper.compare_all_columns(a, b, primary_key='case_id', summarize=false) }}) where not perfect_match order by primary_key, column_name{% endset %}
  {% elif mode == 'all_columns_summary' %}
    {% set q = audit_helper.compare_all_columns(a, b, primary_key='case_id', summarize=true) %}
  {% elif mode == 'relations' %}
    {% set q = audit_helper.compare_relations(a, b, primary_key='case_id', summarize=true) %}
  {% elif mode == 'relations_rows' %}
    {% set q = audit_helper.compare_relations(a, b, primary_key='case_id', summarize=false) %}
  {% elif mode == 'row_counts' %}
    {% set q = audit_helper.compare_row_counts(a, b) %}
  {% elif mode == 'which_differ' %}
    {% set q = audit_helper.compare_which_relation_columns_differ(a, b, primary_key_columns=['case_id']) %}
  {% elif mode == 'classify' %}
    {% set q = audit_helper.compare_and_classify_relation_rows(a, b, primary_key_columns=['case_id'], sample_limit=100) %}
  {% elif mode == 'relation_columns' %}
    {% set q = audit_helper.compare_relation_columns(a, b) %}
  {% endif %}
  {% set res = run_query(q) %}
  {% do res.print_table(max_rows=200, max_columns=None, max_column_width=40) %}
{% endmacro %}
