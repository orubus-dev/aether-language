use aether::{lexer::lex, parser::parse, runtime::execute, typecheck::TypeChecker};

#[test]
fn for_in_array() {
    let source = r#"
        let values = [2, 3, 5];
        for value in values {
            print(value);
        }
    "#;
    let program = parse(&lex(source).expect("lex")).expect("parse");
    TypeChecker::check(&program).expect("type-check");
    assert_eq!(execute(&program).expect("execute"), "2\n3\n5");
}

#[test]
fn for_in_string() {
    let source = r#"
        for ch in "ae" {
            print(ch);
        }
    "#;
    let program = parse(&lex(source).expect("lex")).expect("parse");
    TypeChecker::check(&program).expect("type-check");
    assert_eq!(execute(&program).expect("execute"), "a\ne");
}

#[test]
fn inclusive_range_handles_maximum_integer() {
    let source = "for i in 9223372036854775807..=9223372036854775807 { print(i); }";
    let program = parse(&lex(source).unwrap()).unwrap();
    TypeChecker::check(&program).unwrap();
    assert_eq!(execute(&program).unwrap(), "9223372036854775807");
}

#[test]
fn headers_allow_nested_structs_and_identifier_conditions() {
    let source = r#"
        struct Item { enabled: Bool }
        for item in [Item { enabled: true }] {
            let active = item.enabled;
            if active { print("yes"); }
        }
    "#;
    let program = parse(&lex(source).unwrap()).unwrap();
    TypeChecker::check(&program).unwrap();
    assert_eq!(execute(&program).unwrap(), "yes");
}
