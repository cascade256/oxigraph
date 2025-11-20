//! Comprehensive tests for SPARQL query and update parsing.
//!
//! These tests verify that the spargebra parser correctly handles valid SPARQL 1.1 queries.

use spargebra::{Query, SparqlParser, Update};

// =============================================================================
// Helper macros
// =============================================================================

/// Test that a query parses successfully
macro_rules! test_query {
    ($name:ident, $query:expr) => {
        #[test]
        fn $name() {
            let query_str = $query;
            let result = SparqlParser::new().parse_query(query_str);
            assert!(
                result.is_ok(),
                "Failed to parse query: {}\nError: {:?}",
                query_str,
                result.err()
            );
        }
    };
}

/// Test that an update parses successfully
macro_rules! test_update {
    ($name:ident, $update:expr) => {
        #[test]
        fn $name() {
            let update_str = $update;
            let result = SparqlParser::new().parse_update(update_str);
            assert!(
                result.is_ok(),
                "Failed to parse update: {}\nError: {:?}",
                update_str,
                result.err()
            );
        }
    };
}

// =============================================================================
// Basic SELECT queries
// =============================================================================

test_query!(
    select_simple,
    "SELECT ?s ?p ?o WHERE { ?s ?p ?o }"
);

test_query!(
    select_star,
    "SELECT * WHERE { ?s ?p ?o }"
);

test_query!(
    select_distinct,
    "SELECT DISTINCT ?s WHERE { ?s ?p ?o }"
);

test_query!(
    select_reduced,
    "SELECT REDUCED ?s WHERE { ?s ?p ?o }"
);

test_query!(
    select_with_limit,
    "SELECT ?s WHERE { ?s ?p ?o } LIMIT 10"
);

test_query!(
    select_with_offset,
    "SELECT ?s WHERE { ?s ?p ?o } OFFSET 5"
);

test_query!(
    select_with_limit_offset,
    "SELECT ?s WHERE { ?s ?p ?o } LIMIT 10 OFFSET 5"
);

test_query!(
    select_with_order_by,
    "SELECT ?s ?name WHERE { ?s <http://example.org/name> ?name } ORDER BY ?name"
);

test_query!(
    select_with_order_by_desc,
    "SELECT ?s ?name WHERE { ?s <http://example.org/name> ?name } ORDER BY DESC(?name)"
);

test_query!(
    select_with_order_by_asc,
    "SELECT ?s ?name WHERE { ?s <http://example.org/name> ?name } ORDER BY ASC(?name)"
);

test_query!(
    select_with_multiple_order_by,
    "SELECT ?s WHERE { ?s ?p ?o } ORDER BY ?s DESC(?p) ASC(?o)"
);

test_query!(
    select_with_from,
    "SELECT ?s FROM <http://example.org/graph> WHERE { ?s ?p ?o }"
);

test_query!(
    select_with_from_named,
    "SELECT ?s FROM NAMED <http://example.org/graph> WHERE { ?s ?p ?o }"
);

test_query!(
    select_with_multiple_from,
    "SELECT ?s FROM <http://example.org/g1> FROM <http://example.org/g2> WHERE { ?s ?p ?o }"
);

test_query!(
    select_expression,
    "SELECT (?x + ?y AS ?sum) WHERE { ?s <http://example.org/x> ?x ; <http://example.org/y> ?y }"
);

test_query!(
    select_multiple_expressions,
    "SELECT ?s (?x * 2 AS ?double) (STR(?name) AS ?nameStr) WHERE { ?s <http://example.org/x> ?x ; <http://example.org/name> ?name }"
);

// =============================================================================
// CONSTRUCT queries
// =============================================================================

test_query!(
    construct_simple,
    "CONSTRUCT { ?s ?p ?o } WHERE { ?s ?p ?o }"
);

test_query!(
    construct_with_template,
    "CONSTRUCT { ?s <http://example.org/knows> ?o } WHERE { ?s <http://example.org/friend> ?o }"
);

test_query!(
    construct_where,
    "CONSTRUCT WHERE { ?s ?p ?o }"
);

test_query!(
    construct_with_multiple_patterns,
    "CONSTRUCT { ?s <http://example.org/type> <http://example.org/Person> . ?s <http://example.org/name> ?name } WHERE { ?s <http://example.org/name> ?name }"
);

test_query!(
    construct_with_blank_node,
    "CONSTRUCT { _:b <http://example.org/value> ?v } WHERE { ?s <http://example.org/value> ?v }"
);

// =============================================================================
// DESCRIBE queries
// =============================================================================

test_query!(
    describe_uri,
    "DESCRIBE <http://example.org/resource>"
);

test_query!(
    describe_variable,
    "DESCRIBE ?s WHERE { ?s <http://example.org/type> <http://example.org/Person> }"
);

test_query!(
    describe_multiple,
    "DESCRIBE <http://example.org/r1> <http://example.org/r2>"
);

test_query!(
    describe_star,
    "DESCRIBE * WHERE { ?s ?p ?o }"
);

// =============================================================================
// ASK queries
// =============================================================================

test_query!(
    ask_simple,
    "ASK { ?s ?p ?o }"
);

test_query!(
    ask_with_pattern,
    "ASK { <http://example.org/s> <http://example.org/p> <http://example.org/o> }"
);

test_query!(
    ask_with_filter,
    "ASK { ?s <http://example.org/age> ?age FILTER(?age > 18) }"
);

// =============================================================================
// Graph patterns
// =============================================================================

test_query!(
    pattern_basic_graph_pattern,
    "SELECT ?s WHERE { ?s <http://example.org/p1> ?o1 . ?s <http://example.org/p2> ?o2 }"
);

test_query!(
    pattern_optional,
    "SELECT ?s ?name WHERE { ?s <http://example.org/type> <http://example.org/Person> OPTIONAL { ?s <http://example.org/name> ?name } }"
);

test_query!(
    pattern_multiple_optional,
    "SELECT ?s ?name ?age WHERE { ?s <http://example.org/type> <http://example.org/Person> OPTIONAL { ?s <http://example.org/name> ?name } OPTIONAL { ?s <http://example.org/age> ?age } }"
);

test_query!(
    pattern_union,
    "SELECT ?s WHERE { { ?s <http://example.org/type> <http://example.org/Person> } UNION { ?s <http://example.org/type> <http://example.org/Organization> } }"
);

test_query!(
    pattern_minus,
    "SELECT ?s WHERE { ?s <http://example.org/type> <http://example.org/Person> MINUS { ?s <http://example.org/deceased> true } }"
);

test_query!(
    pattern_graph,
    "SELECT ?s ?g WHERE { GRAPH ?g { ?s ?p ?o } }"
);

test_query!(
    pattern_graph_iri,
    "SELECT ?s WHERE { GRAPH <http://example.org/graph> { ?s ?p ?o } }"
);

test_query!(
    pattern_nested,
    "SELECT ?s WHERE { { SELECT ?s WHERE { ?s ?p ?o } } }"
);

test_query!(
    pattern_bind,
    "SELECT ?s ?label WHERE { ?s <http://example.org/name> ?name BIND(CONCAT(\"Name: \", ?name) AS ?label) }"
);

test_query!(
    pattern_values_single_var,
    "SELECT ?s WHERE { VALUES ?x { 1 2 3 } ?s <http://example.org/value> ?x }"
);

test_query!(
    pattern_values_multiple_vars,
    "SELECT ?s WHERE { VALUES (?x ?y) { (1 2) (3 4) } ?s <http://example.org/x> ?x ; <http://example.org/y> ?y }"
);

test_query!(
    pattern_values_with_undef,
    "SELECT ?s WHERE { VALUES (?x ?y) { (1 UNDEF) (UNDEF 2) } ?s <http://example.org/x> ?x }"
);

test_query!(
    pattern_service,
    "SELECT ?s WHERE { SERVICE <http://example.org/sparql> { ?s ?p ?o } }"
);

test_query!(
    pattern_service_silent,
    "SELECT ?s WHERE { SERVICE SILENT <http://example.org/sparql> { ?s ?p ?o } }"
);

test_query!(
    pattern_service_variable,
    "SELECT ?s WHERE { ?endpoint <http://example.org/type> <http://example.org/Endpoint> SERVICE ?endpoint { ?s ?p ?o } }"
);

// =============================================================================
// FILTER expressions
// =============================================================================

test_query!(
    filter_comparison,
    "SELECT ?s WHERE { ?s <http://example.org/age> ?age FILTER(?age > 18) }"
);

test_query!(
    filter_equality,
    "SELECT ?s WHERE { ?s <http://example.org/name> ?name FILTER(?name = \"John\") }"
);

test_query!(
    filter_not_equals,
    "SELECT ?s WHERE { ?s <http://example.org/status> ?status FILTER(?status != \"deleted\") }"
);

test_query!(
    filter_logical_and,
    "SELECT ?s WHERE { ?s <http://example.org/age> ?age FILTER(?age >= 18 && ?age <= 65) }"
);

test_query!(
    filter_logical_or,
    "SELECT ?s WHERE { ?s <http://example.org/type> ?type FILTER(?type = <http://example.org/A> || ?type = <http://example.org/B>) }"
);

test_query!(
    filter_logical_not,
    "SELECT ?s WHERE { ?s <http://example.org/active> ?active FILTER(!?active) }"
);

test_query!(
    filter_bound,
    "SELECT ?s ?name WHERE { ?s <http://example.org/type> <http://example.org/Person> OPTIONAL { ?s <http://example.org/name> ?name } FILTER(BOUND(?name)) }"
);

test_query!(
    filter_not_bound,
    "SELECT ?s WHERE { ?s <http://example.org/type> <http://example.org/Person> OPTIONAL { ?s <http://example.org/email> ?email } FILTER(!BOUND(?email)) }"
);

test_query!(
    filter_isiri,
    "SELECT ?s WHERE { ?s ?p ?o FILTER(ISIRI(?o)) }"
);

test_query!(
    filter_isblank,
    "SELECT ?s WHERE { ?s ?p ?o FILTER(ISBLANK(?o)) }"
);

test_query!(
    filter_isliteral,
    "SELECT ?s WHERE { ?s ?p ?o FILTER(ISLITERAL(?o)) }"
);

test_query!(
    filter_isnumeric,
    "SELECT ?s WHERE { ?s <http://example.org/value> ?v FILTER(ISNUMERIC(?v)) }"
);

test_query!(
    filter_str,
    "SELECT ?s WHERE { ?s <http://example.org/name> ?name FILTER(STR(?name) = \"John\") }"
);

test_query!(
    filter_lang,
    "SELECT ?s WHERE { ?s <http://example.org/label> ?label FILTER(LANG(?label) = \"en\") }"
);

test_query!(
    filter_datatype,
    "SELECT ?s WHERE { ?s <http://example.org/value> ?v FILTER(DATATYPE(?v) = <http://www.w3.org/2001/XMLSchema#integer>) }"
);

test_query!(
    filter_regex,
    "SELECT ?s WHERE { ?s <http://example.org/name> ?name FILTER(REGEX(?name, \"^John\")) }"
);

test_query!(
    filter_regex_flags,
    "SELECT ?s WHERE { ?s <http://example.org/name> ?name FILTER(REGEX(?name, \"john\", \"i\")) }"
);

test_query!(
    filter_contains,
    "SELECT ?s WHERE { ?s <http://example.org/description> ?desc FILTER(CONTAINS(?desc, \"important\")) }"
);

test_query!(
    filter_strstarts,
    "SELECT ?s WHERE { ?s <http://example.org/name> ?name FILTER(STRSTARTS(?name, \"Dr.\")) }"
);

test_query!(
    filter_strends,
    "SELECT ?s WHERE { ?s <http://example.org/email> ?email FILTER(STRENDS(?email, \".com\")) }"
);

test_query!(
    filter_strlen,
    "SELECT ?s WHERE { ?s <http://example.org/code> ?code FILTER(STRLEN(?code) = 10) }"
);

test_query!(
    filter_in,
    "SELECT ?s WHERE { ?s <http://example.org/status> ?status FILTER(?status IN (\"active\", \"pending\", \"review\")) }"
);

test_query!(
    filter_not_in,
    "SELECT ?s WHERE { ?s <http://example.org/type> ?type FILTER(?type NOT IN (<http://example.org/Deleted>, <http://example.org/Archived>)) }"
);

test_query!(
    filter_exists,
    "SELECT ?s WHERE { ?s <http://example.org/type> <http://example.org/Person> FILTER EXISTS { ?s <http://example.org/email> ?email } }"
);

test_query!(
    filter_not_exists,
    "SELECT ?s WHERE { ?s <http://example.org/type> <http://example.org/Person> FILTER NOT EXISTS { ?s <http://example.org/deleted> true } }"
);

test_query!(
    filter_if,
    "SELECT ?s (IF(?age >= 18, \"adult\", \"minor\") AS ?category) WHERE { ?s <http://example.org/age> ?age }"
);

test_query!(
    filter_coalesce,
    "SELECT ?s (COALESCE(?name, ?label, \"Unknown\") AS ?display) WHERE { ?s <http://example.org/type> <http://example.org/Thing> OPTIONAL { ?s <http://example.org/name> ?name } OPTIONAL { ?s <http://example.org/label> ?label } }"
);

test_query!(
    filter_same_term,
    "SELECT ?s WHERE { ?s <http://example.org/sameAs> ?o FILTER(SAMETERM(?s, ?o)) }"
);

// =============================================================================
// String functions
// =============================================================================

test_query!(
    func_concat,
    "SELECT (CONCAT(?first, \" \", ?last) AS ?name) WHERE { ?s <http://example.org/firstName> ?first ; <http://example.org/lastName> ?last }"
);

test_query!(
    func_substr,
    "SELECT (SUBSTR(?str, 1, 5) AS ?prefix) WHERE { ?s <http://example.org/value> ?str }"
);

test_query!(
    func_ucase,
    "SELECT (UCASE(?name) AS ?upper) WHERE { ?s <http://example.org/name> ?name }"
);

test_query!(
    func_lcase,
    "SELECT (LCASE(?name) AS ?lower) WHERE { ?s <http://example.org/name> ?name }"
);

test_query!(
    func_encode_for_uri,
    "SELECT (ENCODE_FOR_URI(?name) AS ?encoded) WHERE { ?s <http://example.org/name> ?name }"
);

test_query!(
    func_replace,
    "SELECT (REPLACE(?str, \"old\", \"new\") AS ?result) WHERE { ?s <http://example.org/value> ?str }"
);

test_query!(
    func_strbefore,
    "SELECT (STRBEFORE(?email, \"@\") AS ?username) WHERE { ?s <http://example.org/email> ?email }"
);

test_query!(
    func_strafter,
    "SELECT (STRAFTER(?email, \"@\") AS ?domain) WHERE { ?s <http://example.org/email> ?email }"
);

test_query!(
    func_strlang,
    "SELECT (STRLANG(?label, \"en\") AS ?englishLabel) WHERE { ?s <http://example.org/label> ?label }"
);

test_query!(
    func_strdt,
    "SELECT (STRDT(?value, <http://www.w3.org/2001/XMLSchema#integer>) AS ?intValue) WHERE { ?s <http://example.org/value> ?value }"
);

// =============================================================================
// Numeric functions
// =============================================================================

test_query!(
    func_abs,
    "SELECT (ABS(?value) AS ?absValue) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    func_round,
    "SELECT (ROUND(?value) AS ?rounded) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    func_ceil,
    "SELECT (CEIL(?value) AS ?ceiling) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    func_floor,
    "SELECT (FLOOR(?value) AS ?floored) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    func_rand,
    "SELECT (RAND() AS ?random) WHERE { ?s ?p ?o }"
);

// =============================================================================
// Date/Time functions
// =============================================================================

test_query!(
    func_now,
    "SELECT (NOW() AS ?currentTime) WHERE { ?s ?p ?o }"
);

test_query!(
    func_year,
    "SELECT (YEAR(?date) AS ?y) WHERE { ?s <http://example.org/date> ?date }"
);

test_query!(
    func_month,
    "SELECT (MONTH(?date) AS ?m) WHERE { ?s <http://example.org/date> ?date }"
);

test_query!(
    func_day,
    "SELECT (DAY(?date) AS ?d) WHERE { ?s <http://example.org/date> ?date }"
);

test_query!(
    func_hours,
    "SELECT (HOURS(?time) AS ?h) WHERE { ?s <http://example.org/time> ?time }"
);

test_query!(
    func_minutes,
    "SELECT (MINUTES(?time) AS ?m) WHERE { ?s <http://example.org/time> ?time }"
);

test_query!(
    func_seconds,
    "SELECT (SECONDS(?time) AS ?sec) WHERE { ?s <http://example.org/time> ?time }"
);

test_query!(
    func_timezone,
    "SELECT (TIMEZONE(?dt) AS ?tz) WHERE { ?s <http://example.org/datetime> ?dt }"
);

test_query!(
    func_tz,
    "SELECT (TZ(?dt) AS ?tz) WHERE { ?s <http://example.org/datetime> ?dt }"
);

// =============================================================================
// Hash functions
// =============================================================================

test_query!(
    func_md5,
    "SELECT (MD5(?value) AS ?hash) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    func_sha1,
    "SELECT (SHA1(?value) AS ?hash) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    func_sha256,
    "SELECT (SHA256(?value) AS ?hash) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    func_sha384,
    "SELECT (SHA384(?value) AS ?hash) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    func_sha512,
    "SELECT (SHA512(?value) AS ?hash) WHERE { ?s <http://example.org/value> ?value }"
);

// =============================================================================
// Other functions
// =============================================================================

test_query!(
    func_iri,
    "SELECT (IRI(CONCAT(\"http://example.org/\", ?id)) AS ?uri) WHERE { ?s <http://example.org/id> ?id }"
);

test_query!(
    func_bnode,
    "SELECT (BNODE() AS ?blank) WHERE { ?s ?p ?o }"
);

test_query!(
    func_bnode_with_label,
    "SELECT (BNODE(?label) AS ?blank) WHERE { ?s <http://example.org/label> ?label }"
);

test_query!(
    func_uuid,
    "SELECT (UUID() AS ?id) WHERE { ?s ?p ?o }"
);

test_query!(
    func_struuid,
    "SELECT (STRUUID() AS ?id) WHERE { ?s ?p ?o }"
);

// =============================================================================
// Aggregates
// =============================================================================

test_query!(
    aggregate_count,
    "SELECT (COUNT(*) AS ?count) WHERE { ?s ?p ?o }"
);

test_query!(
    aggregate_count_var,
    "SELECT (COUNT(?s) AS ?count) WHERE { ?s ?p ?o }"
);

test_query!(
    aggregate_count_distinct,
    "SELECT (COUNT(DISTINCT ?s) AS ?count) WHERE { ?s ?p ?o }"
);

test_query!(
    aggregate_sum,
    "SELECT (SUM(?value) AS ?total) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    aggregate_avg,
    "SELECT (AVG(?value) AS ?average) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    aggregate_min,
    "SELECT (MIN(?value) AS ?minimum) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    aggregate_max,
    "SELECT (MAX(?value) AS ?maximum) WHERE { ?s <http://example.org/value> ?value }"
);

test_query!(
    aggregate_group_concat,
    "SELECT (GROUP_CONCAT(?name) AS ?names) WHERE { ?s <http://example.org/name> ?name }"
);

test_query!(
    aggregate_group_concat_separator,
    "SELECT (GROUP_CONCAT(?name; SEPARATOR=\", \") AS ?names) WHERE { ?s <http://example.org/name> ?name }"
);

test_query!(
    aggregate_group_concat_distinct,
    "SELECT (GROUP_CONCAT(DISTINCT ?name; SEPARATOR=\"; \") AS ?names) WHERE { ?s <http://example.org/name> ?name }"
);

test_query!(
    aggregate_sample,
    "SELECT (SAMPLE(?value) AS ?example) WHERE { ?s <http://example.org/value> ?value }"
);

// =============================================================================
// GROUP BY
// =============================================================================

test_query!(
    group_by_simple,
    "SELECT ?type (COUNT(*) AS ?count) WHERE { ?s <http://example.org/type> ?type } GROUP BY ?type"
);

test_query!(
    group_by_multiple,
    "SELECT ?type ?status (COUNT(*) AS ?count) WHERE { ?s <http://example.org/type> ?type ; <http://example.org/status> ?status } GROUP BY ?type ?status"
);

test_query!(
    group_by_having,
    "SELECT ?type (COUNT(*) AS ?count) WHERE { ?s <http://example.org/type> ?type } GROUP BY ?type HAVING (COUNT(*) > 10)"
);

test_query!(
    group_by_having_multiple,
    "SELECT ?type (COUNT(*) AS ?count) (AVG(?value) AS ?avg) WHERE { ?s <http://example.org/type> ?type ; <http://example.org/value> ?value } GROUP BY ?type HAVING (COUNT(*) > 5 && AVG(?value) > 100)"
);

test_query!(
    group_by_expression,
    "SELECT ?year (COUNT(*) AS ?count) WHERE { ?s <http://example.org/date> ?date BIND(YEAR(?date) AS ?year) } GROUP BY ?year"
);

// =============================================================================
// Property paths
// =============================================================================

test_query!(
    path_sequence,
    "SELECT ?person ?grandparent WHERE { ?person <http://example.org/parent>/<http://example.org/parent> ?grandparent }"
);

test_query!(
    path_alternative,
    "SELECT ?s ?related WHERE { ?s <http://example.org/knows>|<http://example.org/worksWith> ?related }"
);

test_query!(
    path_inverse,
    "SELECT ?child ?parent WHERE { ?child ^<http://example.org/hasChild> ?parent }"
);

test_query!(
    path_zero_or_more,
    "SELECT ?person ?ancestor WHERE { ?person <http://example.org/parent>* ?ancestor }"
);

test_query!(
    path_one_or_more,
    "SELECT ?person ?ancestor WHERE { ?person <http://example.org/parent>+ ?ancestor }"
);

test_query!(
    path_zero_or_one,
    "SELECT ?s ?target WHERE { ?s <http://example.org/link>? ?target }"
);

test_query!(
    path_negation,
    "SELECT ?s ?o WHERE { ?s !<http://example.org/type> ?o }"
);

test_query!(
    path_negation_set,
    "SELECT ?s ?o WHERE { ?s !(<http://example.org/type>|<http://example.org/class>) ?o }"
);

test_query!(
    path_complex,
    "SELECT ?person ?connection WHERE { ?person (<http://example.org/knows>|<http://example.org/worksWith>)+ ?connection }"
);

test_query!(
    path_with_inverse_in_sequence,
    "SELECT ?sibling WHERE { ?person <http://example.org/parent>/^<http://example.org/parent> ?sibling }"
);

// =============================================================================
// Subqueries
// =============================================================================

test_query!(
    subquery_simple,
    "SELECT ?s ?name WHERE { { SELECT ?s WHERE { ?s <http://example.org/type> <http://example.org/Person> } LIMIT 10 } ?s <http://example.org/name> ?name }"
);

test_query!(
    subquery_with_aggregate,
    "SELECT ?type ?count WHERE { { SELECT ?type (COUNT(*) AS ?count) WHERE { ?s <http://example.org/type> ?type } GROUP BY ?type } FILTER(?count > 5) }"
);

test_query!(
    subquery_nested,
    "SELECT ?s WHERE { { SELECT ?s WHERE { { SELECT ?s WHERE { ?s ?p ?o } } } } }"
);

// =============================================================================
// Prefixes and base
// =============================================================================

test_query!(
    prefix_simple,
    "PREFIX ex: <http://example.org/> SELECT ?s WHERE { ?s ex:name ?name }"
);

test_query!(
    prefix_multiple,
    "PREFIX ex: <http://example.org/> PREFIX foaf: <http://xmlns.com/foaf/0.1/> SELECT ?s WHERE { ?s ex:type foaf:Person }"
);

test_query!(
    base_iri,
    "BASE <http://example.org/> SELECT ?s WHERE { ?s <name> ?name }"
);

test_query!(
    base_and_prefix,
    "BASE <http://example.org/> PREFIX foaf: <http://xmlns.com/foaf/0.1/> SELECT ?s WHERE { ?s a foaf:Person ; <name> ?name }"
);

test_query!(
    prefix_colon_only,
    "PREFIX : <http://example.org/> SELECT ?s WHERE { ?s :name ?name }"
);

// =============================================================================
// Literals
// =============================================================================

test_query!(
    literal_string,
    "SELECT ?s WHERE { ?s <http://example.org/name> \"John\" }"
);

test_query!(
    literal_string_lang,
    "SELECT ?s WHERE { ?s <http://example.org/label> \"Hello\"@en }"
);

test_query!(
    literal_integer,
    "SELECT ?s WHERE { ?s <http://example.org/count> 42 }"
);

test_query!(
    literal_decimal,
    "SELECT ?s WHERE { ?s <http://example.org/price> 19.99 }"
);

test_query!(
    literal_double,
    "SELECT ?s WHERE { ?s <http://example.org/value> 1.23e4 }"
);

test_query!(
    literal_boolean_true,
    "SELECT ?s WHERE { ?s <http://example.org/active> true }"
);

test_query!(
    literal_boolean_false,
    "SELECT ?s WHERE { ?s <http://example.org/deleted> false }"
);

test_query!(
    literal_typed,
    "SELECT ?s WHERE { ?s <http://example.org/date> \"2023-01-01\"^^<http://www.w3.org/2001/XMLSchema#date> }"
);

test_query!(
    literal_multiline,
    "SELECT ?s WHERE { ?s <http://example.org/description> \"\"\"This is a\nmultiline\nstring\"\"\" }"
);

test_query!(
    literal_single_quotes,
    "SELECT ?s WHERE { ?s <http://example.org/name> 'John' }"
);

// =============================================================================
// Blank nodes
// =============================================================================

test_query!(
    blank_node_labeled,
    "SELECT ?o WHERE { _:b1 <http://example.org/value> ?o }"
);

test_query!(
    blank_node_anonymous,
    "SELECT ?name WHERE { [ <http://example.org/name> ?name ] <http://example.org/type> <http://example.org/Person> }"
);

test_query!(
    blank_node_property_list,
    "SELECT ?s WHERE { ?s <http://example.org/address> [ <http://example.org/city> \"New York\" ; <http://example.org/country> \"USA\" ] }"
);

// =============================================================================
// Collections (RDF lists)
// =============================================================================

test_query!(
    collection_simple,
    "SELECT ?s WHERE { ?s <http://example.org/items> (1 2 3) }"
);

test_query!(
    collection_mixed,
    "SELECT ?s WHERE { ?s <http://example.org/data> (\"a\" 1 <http://example.org/x>) }"
);

// =============================================================================
// Syntactic shortcuts
// =============================================================================

test_query!(
    shortcut_semicolon,
    "SELECT ?s WHERE { ?s <http://example.org/p1> ?o1 ; <http://example.org/p2> ?o2 }"
);

test_query!(
    shortcut_comma,
    "SELECT ?s WHERE { ?s <http://example.org/value> 1, 2, 3 }"
);

test_query!(
    shortcut_a,
    "SELECT ?s WHERE { ?s a <http://example.org/Person> }"
);

// =============================================================================
// UPDATE operations
// =============================================================================

test_update!(
    update_insert_data,
    "INSERT DATA { <http://example.org/s> <http://example.org/p> <http://example.org/o> }"
);

test_update!(
    update_insert_data_multiple,
    "INSERT DATA { <http://example.org/s1> <http://example.org/p> <http://example.org/o1> . <http://example.org/s2> <http://example.org/p> <http://example.org/o2> }"
);

test_update!(
    update_delete_data,
    "DELETE DATA { <http://example.org/s> <http://example.org/p> <http://example.org/o> }"
);

test_update!(
    update_delete_where,
    "DELETE WHERE { ?s <http://example.org/deprecated> true }"
);

test_update!(
    update_delete_insert,
    "DELETE { ?s <http://example.org/status> ?old } INSERT { ?s <http://example.org/status> \"active\" } WHERE { ?s <http://example.org/status> ?old }"
);

test_update!(
    update_insert_only,
    "INSERT { ?s <http://example.org/processed> true } WHERE { ?s <http://example.org/type> <http://example.org/Item> }"
);

test_update!(
    update_delete_only,
    "DELETE { ?s <http://example.org/temp> ?o } WHERE { ?s <http://example.org/temp> ?o }"
);

test_update!(
    update_with_graph,
    "WITH <http://example.org/graph> DELETE { ?s <http://example.org/old> ?o } INSERT { ?s <http://example.org/new> ?o } WHERE { ?s <http://example.org/old> ?o }"
);

test_update!(
    update_using,
    "DELETE { ?s ?p ?o } INSERT { ?s ?p ?newO } USING <http://example.org/source> WHERE { ?s ?p ?o BIND(UCASE(?o) AS ?newO) }"
);

test_update!(
    update_using_named,
    "INSERT { GRAPH <http://example.org/target> { ?s ?p ?o } } USING NAMED <http://example.org/source> WHERE { GRAPH <http://example.org/source> { ?s ?p ?o } }"
);

test_update!(
    update_load,
    "LOAD <http://example.org/data.ttl>"
);

test_update!(
    update_load_into,
    "LOAD <http://example.org/data.ttl> INTO GRAPH <http://example.org/graph>"
);

test_update!(
    update_load_silent,
    "LOAD SILENT <http://example.org/data.ttl>"
);

test_update!(
    update_clear_graph,
    "CLEAR GRAPH <http://example.org/graph>"
);

test_update!(
    update_clear_default,
    "CLEAR DEFAULT"
);

test_update!(
    update_clear_named,
    "CLEAR NAMED"
);

test_update!(
    update_clear_all,
    "CLEAR ALL"
);

test_update!(
    update_clear_silent,
    "CLEAR SILENT GRAPH <http://example.org/graph>"
);

test_update!(
    update_drop_graph,
    "DROP GRAPH <http://example.org/graph>"
);

test_update!(
    update_drop_default,
    "DROP DEFAULT"
);

test_update!(
    update_drop_named,
    "DROP NAMED"
);

test_update!(
    update_drop_all,
    "DROP ALL"
);

test_update!(
    update_drop_silent,
    "DROP SILENT GRAPH <http://example.org/graph>"
);

test_update!(
    update_create,
    "CREATE GRAPH <http://example.org/newgraph>"
);

test_update!(
    update_create_silent,
    "CREATE SILENT GRAPH <http://example.org/newgraph>"
);

test_update!(
    update_copy,
    "COPY <http://example.org/source> TO <http://example.org/target>"
);

test_update!(
    update_copy_default,
    "COPY DEFAULT TO <http://example.org/target>"
);

test_update!(
    update_copy_silent,
    "COPY SILENT <http://example.org/source> TO <http://example.org/target>"
);

test_update!(
    update_move,
    "MOVE <http://example.org/source> TO <http://example.org/target>"
);

test_update!(
    update_move_default,
    "MOVE DEFAULT TO <http://example.org/target>"
);

test_update!(
    update_add,
    "ADD <http://example.org/source> TO <http://example.org/target>"
);

test_update!(
    update_add_default,
    "ADD DEFAULT TO <http://example.org/target>"
);

test_update!(
    update_multiple_operations,
    "INSERT DATA { <http://example.org/s> <http://example.org/p> \"value1\" } ; INSERT DATA { <http://example.org/s> <http://example.org/p> \"value2\" }"
);

test_update!(
    update_with_prefix,
    "PREFIX ex: <http://example.org/> INSERT DATA { ex:s ex:p ex:o }"
);

test_update!(
    update_insert_data_graph,
    "INSERT DATA { GRAPH <http://example.org/graph> { <http://example.org/s> <http://example.org/p> <http://example.org/o> } }"
);

test_update!(
    update_delete_data_graph,
    "DELETE DATA { GRAPH <http://example.org/graph> { <http://example.org/s> <http://example.org/p> <http://example.org/o> } }"
);

// =============================================================================
// Complex queries
// =============================================================================

test_query!(
    complex_federated_query,
    "PREFIX foaf: <http://xmlns.com/foaf/0.1/> SELECT ?name ?interest WHERE { SERVICE <http://people.example.org/sparql> { ?person foaf:name ?name } SERVICE <http://interests.example.org/sparql> { ?person foaf:interest ?interest } }"
);

test_query!(
    complex_analytical_query,
    "SELECT ?category (COUNT(?item) AS ?itemCount) (AVG(?price) AS ?avgPrice) (SUM(?price) AS ?totalValue) WHERE { ?item <http://example.org/category> ?category ; <http://example.org/price> ?price } GROUP BY ?category HAVING (COUNT(?item) > 5) ORDER BY DESC(?totalValue) LIMIT 10"
);

test_query!(
    complex_recursive_path,
    "SELECT ?employee ?manager WHERE { ?employee <http://example.org/reportsTo>+ ?manager . ?manager <http://example.org/title> \"CEO\" }"
);

test_query!(
    complex_conditional_aggregation,
    "SELECT ?dept (SUM(IF(?status = \"active\", ?salary, 0)) AS ?activeSalaries) (COUNT(IF(?status = \"active\", ?employee, 1/0)) AS ?activeCount) WHERE { ?employee <http://example.org/department> ?dept ; <http://example.org/status> ?status ; <http://example.org/salary> ?salary } GROUP BY ?dept"
);

// =============================================================================
// Parser options tests
// =============================================================================

#[test]
fn parser_with_base_iri() {
    let parser = SparqlParser::new()
        .with_base_iri("http://example.org/")
        .unwrap();
    let query = parser.parse_query("SELECT ?s WHERE { ?s <name> ?name }");
    assert!(query.is_ok());
}

#[test]
fn parser_with_prefix() {
    let parser = SparqlParser::new()
        .with_prefix("ex", "http://example.org/")
        .unwrap();
    let query = parser.parse_query("SELECT ?s WHERE { ?s ex:name ?name }");
    assert!(query.is_ok());
}

#[test]
fn parser_with_multiple_prefixes() {
    let parser = SparqlParser::new()
        .with_prefix("ex", "http://example.org/")
        .unwrap()
        .with_prefix("foaf", "http://xmlns.com/foaf/0.1/")
        .unwrap();
    let query = parser.parse_query("SELECT ?s WHERE { ?s a foaf:Person ; ex:name ?name }");
    assert!(query.is_ok());
}

// =============================================================================
// Roundtrip tests (parse -> to_string -> parse)
// =============================================================================

#[test]
fn roundtrip_select_query() {
    let query_str = "SELECT ?s ?p ?o WHERE { ?s ?p ?o }";
    let query = SparqlParser::new().parse_query(query_str).unwrap();
    let query_str2 = query.to_string();
    let query2 = SparqlParser::new().parse_query(&query_str2).unwrap();
    assert_eq!(query, query2);
}

#[test]
fn roundtrip_construct_query() {
    // Test that CONSTRUCT queries can be parsed, serialized, and re-parsed
    let query_str = "CONSTRUCT { ?s <http://example.org/knows> ?o } WHERE { ?s <http://example.org/friend> ?o }";
    let query = SparqlParser::new().parse_query(query_str).unwrap();
    let query_str2 = query.to_string();
    let query2 = SparqlParser::new().parse_query(&query_str2).unwrap();
    // Double roundtrip should be stable
    let query_str3 = query2.to_string();
    let query3 = SparqlParser::new().parse_query(&query_str3).unwrap();
    assert_eq!(query2, query3);
}

#[test]
fn roundtrip_update() {
    let update_str = "INSERT DATA { <http://example.org/s> <http://example.org/p> <http://example.org/o> }";
    let update = SparqlParser::new().parse_update(update_str).unwrap();
    let update_str2 = update.to_string();
    let update2 = SparqlParser::new().parse_update(&update_str2).unwrap();
    assert_eq!(update, update2);
}

// =============================================================================
// FromStr trait tests
// =============================================================================

#[test]
fn fromstr_query() {
    let query: Result<Query, _> = "SELECT * WHERE { ?s ?p ?o }".parse();
    assert!(query.is_ok());
}

#[test]
fn fromstr_update() {
    let update: Result<Update, _> = "CLEAR ALL".parse();
    assert!(update.is_ok());
}

// =============================================================================
// SSE format tests
// =============================================================================

#[test]
fn sse_format_select() {
    let query = SparqlParser::new()
        .parse_query("SELECT ?s WHERE { ?s ?p ?o }")
        .unwrap();
    let sse = query.to_sse();
    assert!(sse.contains("project"));
    assert!(sse.contains("?s"));
}

#[test]
fn sse_format_construct() {
    let query = SparqlParser::new()
        .parse_query("CONSTRUCT { ?s ?p ?o } WHERE { ?s ?p ?o }")
        .unwrap();
    let sse = query.to_sse();
    assert!(sse.contains("construct"));
}

#[test]
fn sse_format_update() {
    let update = SparqlParser::new()
        .parse_update("INSERT DATA { <http://example.org/s> <http://example.org/p> <http://example.org/o> }")
        .unwrap();
    let sse = update.to_sse();
    assert!(sse.contains("insertData") || sse.contains("insert"));
}
