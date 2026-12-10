use drunk_lexer::tokenize;

use std::fs;
use std::path::Path;

#[test]
fn lexer_for_code_examples() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut checked = 0;

    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();

        if path.extension().is_some_and(|ext| ext == "drunk") {
            let drunk = fs::read_to_string(&path).unwrap();
            let result = tokenize(&drunk);

            assert!(
                result.is_ok(),
                "lexer failed for {}: result {:?}",
                path.display(),
                result
            );
            checked += 1;
        }
    }

    assert_eq!(checked, 6);
}
