//! A typed `"x@en-US"^^rdf:PlainLiteral` is the pair ("x", "en-us"), not the
//! string "x@en-US" (rdf:PlainLiteral §3); and the one-character strings outside
//! xsd:normalizedString are TAB, LF and CR only (XSD 1.1 Part 2 §3.4.1), so
//! `U+0080-U+009F` and the supplementary characters are normalized.
use hermit_rs::{reasoner, structural::A};
use horned_owl::ontology::set::SetOntology;

fn ontology(axioms: &str) -> SetOntology<A> {
    let source = format!(
        r#"Prefix(:=<urn:typed-plain-literal:>)
Prefix(rdf:=<http://www.w3.org/1999/02/22-rdf-syntax-ns#>)
Prefix(xsd:=<http://www.w3.org/2001/XMLSchema#>)
Ontology(
Declaration(DataProperty(:p))
Declaration(NamedIndividual(:a))
Declaration(Class(:A))
{axioms}
)"#
    );
    horned_owl::io::ofn::reader::read(&mut std::io::Cursor::new(source), Default::default())
        .unwrap()
        .0
}

/// Consistency of an ontology with `a` asserted to be an `:A`.
fn consistent(axioms: &str) -> bool {
    reasoner::is_ontology_consistent(&ontology(&format!("ClassAssertion(:A :a)\n{axioms}"))).unwrap()
}

/// Whether `:A` with the axiom `SubClassOf(:A <body>)` can have an instance.
fn satisfiable(body: &str) -> bool {
    consistent(&format!("SubClassOf(:A {body})"))
}

/// `:p` has the value `value` and every `:p` value lies in `range`.
fn value_in(value: &str, range: &str) -> bool {
    satisfiable(&format!(
        "ObjectIntersectionOf(DataHasValue(:p {value}) DataAllValuesFrom(:p {range}))"
    ))
}

#[test]
fn typed_plain_literal_with_tag_is_a_pair() {
    let tagged = r#""x@en-US"^^rdf:PlainLiteral"#;
    // Sat1: an empty tag leaves the plain string.
    assert!(value_in(r#""x@"^^rdf:PlainLiteral"#, "xsd:string"));
    // Sat2: the language-tag syntax is not a string.
    assert!(value_in(r#""x"@en-US"#, "DataComplementOf(xsd:string)"));
    // Sat3: tags are case-insensitive.
    assert!(value_in(tagged, r#"DataOneOf("x@en-us"^^rdf:PlainLiteral)"#));
    // The typed and language-tag spellings are the same value.
    assert!(value_in(tagged, r#"DataOneOf("x"@en-US)"#));
    // Sat4: not a string.
    assert!(value_in(tagged, "DataComplementOf(xsd:string)"));
    // Unsat1-3: not an xsd:string, not a normalizedString, and the string part has length 1.
    assert!(!value_in(tagged, "xsd:string"));
    assert!(!value_in(tagged, "xsd:normalizedString"));
    assert!(!value_in(
        tagged,
        r#"DatatypeRestriction(rdf:PlainLiteral xsd:minLength "5"^^xsd:integer)"#
    ));
}

/// min `n` values of the one-character strings that are not normalizedString.
fn one_char_not_normalized(n: usize) -> bool {
    satisfiable(&format!(
        r#"DataMinCardinality({n} :p DataIntersectionOf(
            DatatypeRestriction(xsd:string xsd:length "1"^^xsd:integer)
            DataComplementOf(xsd:normalizedString)))"#
    ))
}

#[test]
fn only_tab_lf_and_cr_are_one_character_strings_outside_normalized_string() {
    assert!(one_char_not_normalized(3));
    for n in [4, 35, 36, 100] {
        assert!(!one_char_not_normalized(n), "min {n}");
    }
}

#[test]
fn normalized_string_holds_c1_controls_and_supplementary_characters() {
    for value in ["\u{85}", "\u{9F}", "\u{10000}", "\u{10FFFF}"] {
        assert!(hermit_rs::datatype_value::is_valid_normalized_string(value), "{value:?}");
    }
    for value in ["\t", "\n", "\r"] {
        assert!(!hermit_rs::datatype_value::is_valid_normalized_string(value), "{value:?}");
    }
}
