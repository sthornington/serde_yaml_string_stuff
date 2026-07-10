use fyaml::Document;
use std::str::FromStr;

const INPUT: &str = "\
records:
  example:
    value: 5E6
";

fn main() {
    let document = Document::parse_str(INPUT).expect("valid YAML");
    let path = "/records/example/value";

    let text: String = value_at(&document, path).expect("value is a string");
    let number: f64 = value_at(&document, path).expect("value is a number");

    println!("String: {text:?}");
    println!("f64: {number}");
}

fn value_at<T: FromStr>(document: &Document, path: &str) -> Option<T> {
    document.at_path(path)?.scalar_str().ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extraction_type_is_chosen_at_the_call_site() {
        let document = Document::parse_str(INPUT).unwrap();
        let path = "/records/example/value";

        let text: String = value_at(&document, path).unwrap();
        let number: f64 = value_at(&document, path).unwrap();

        assert_eq!(text, "5E6");
        assert_eq!(number, 5_000_000.0);
    }
}
