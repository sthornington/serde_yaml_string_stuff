use fyaml::{Document, ValueRef};
use std::str::FromStr;

const INPUT: &str = "\
records:
  - value: 5E6
  - value: 7E8
  - value: 9E10
";

fn main() {
    let document = Document::parse_str(INPUT).expect("valid YAML");
    let records = document
        .root_value()
        .and_then(|root| root.at_path("/records"))
        .expect("records is a sequence");

    for record in records.seq_iter() {
        let value: String = value_at(record, "/value").expect("value is a string");
        println!("{value:?}");
    }
}

fn value_at<T: FromStr>(cursor: ValueRef<'_>, path: &str) -> Option<T> {
    cursor.at_path(path)?.as_str()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iterates_over_records_and_extracts_each_value_as_a_string() {
        let document = Document::parse_str(INPUT).unwrap();
        let records = document.root_value().unwrap().at_path("/records").unwrap();

        let strings: Vec<String> = records
            .seq_iter()
            .map(|record| value_at(record, "/value").unwrap())
            .collect();
        let numbers: Vec<f64> = records
            .seq_iter()
            .map(|record| value_at(record, "/value").unwrap())
            .collect();

        assert_eq!(strings, ["5E6", "7E8", "9E10"]);
        assert_eq!(numbers, [5e6, 7e8, 9e10]);
    }
}
