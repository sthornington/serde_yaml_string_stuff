use serde::Deserialize;
use std::collections::HashMap;

const INPUT: &str = "\
records:
  example:
    value: 5E6
";

#[derive(Debug, Deserialize)]
struct Document {
    records: HashMap<String, Record>,
}

#[derive(Debug, Deserialize)]
struct Record {
    value: String,
}

fn main() -> Result<(), serde_saphyr::Error> {
    let document: Document = serde_saphyr::from_str(INPUT)?;
    let value: String = document.records["example"].value.clone();

    println!("{value}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_an_unquoted_number_like_value_as_a_string() {
        let document: Document = serde_saphyr::from_str(INPUT).unwrap();
        let value: String = document.records["example"].value.clone();

        assert_eq!(value, "5E6");
    }
}
