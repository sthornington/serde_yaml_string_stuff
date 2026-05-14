use serde::{Deserialize, Serialize};
use std::error::Error;

const INPUT: &str = "\
x:
  s: 1E3
";

const TAGGED_STRING_INPUT: &str = "\
x:
  s: !!str 1E3
";

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct Document {
    x: X,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct X {
    s: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let document: Document = serde_norway::from_str(INPUT)?;

    println!("input YAML:\n{INPUT}");
    println!("decoded Rust value: {document:#?}");
    println!("decoded x.s as a String: {:?}", document.x.s);

    let encoded = serde_norway::to_string(&document)?;
    println!("encoded back to YAML:\n{encoded}");

    let norway_value: serde_norway::Value = serde_norway::from_str(INPUT)?;
    println!("serde_norway dynamic Value: {norway_value:#?}");
    println!(
        "serde_norway accessor-site String decode: {:?}",
        serde_norway::from_value::<String>(norway_value["x"]["s"].clone())
    );
    println!(
        "serde_norway explicit scalar-to-string fallback: {:?}",
        norway_scalar_to_string(&norway_value["x"]["s"])
    );
    let tagged_norway_value: serde_norway::Value = serde_norway::from_str(TAGGED_STRING_INPUT)?;
    println!(
        "serde_norway tagged dynamic String decode: {:?}",
        serde_norway::from_value::<String>(tagged_norway_value["x"]["s"].clone())
    );

    let yaml_value: serde_yaml::Value = serde_yaml::from_str(INPUT)?;
    println!("serde_yaml dynamic Value: {yaml_value:#?}");
    println!(
        "serde_yaml accessor-site String decode: {:?}",
        serde_yaml::from_value::<String>(yaml_value["x"]["s"].clone())
    );
    println!(
        "serde_yaml explicit scalar-to-string fallback: {:?}",
        yaml_scalar_to_string(&yaml_value["x"]["s"])
    );
    let tagged_yaml_value: serde_yaml::Value = serde_yaml::from_str(TAGGED_STRING_INPUT)?;
    println!(
        "serde_yaml tagged dynamic String decode: {:?}",
        serde_yaml::from_value::<String>(tagged_yaml_value["x"]["s"].clone())
    );

    Ok(())
}

fn norway_scalar_to_string(value: &serde_norway::Value) -> Option<String> {
    match value {
        serde_norway::Value::String(s) => Some(s.clone()),
        serde_norway::Value::Number(n) => Some(n.to_string()),
        serde_norway::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn yaml_scalar_to_string(value: &serde_yaml::Value) -> Option<String> {
    match value {
        serde_yaml::Value::String(s) => Some(s.clone()),
        serde_yaml::Value::Number(n) => Some(n.to_string()),
        serde_yaml::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaml_scalar_is_decoded_using_the_target_field_type() {
        let document: Document = serde_norway::from_str(INPUT).unwrap();

        assert_eq!(
            document,
            Document {
                x: X {
                    s: "1E3".to_owned(),
                },
            },
        );
    }

    #[test]
    fn serde_knows_the_same_token_is_a_float_when_the_target_field_is_a_float() {
        #[derive(Debug, Deserialize, PartialEq)]
        struct FloatDocument {
            x: FloatX,
        }

        #[derive(Debug, Deserialize, PartialEq)]
        struct FloatX {
            s: f64,
        }

        let document: FloatDocument = serde_norway::from_str(INPUT).unwrap();

        assert_eq!(document.x.s, 1000.0);
    }

    #[test]
    fn serde_yaml_decodes_the_plain_scalar_as_a_string_when_the_target_field_is_string() {
        let document: Document = serde_yaml::from_str(INPUT).unwrap();

        assert_eq!(
            document,
            Document {
                x: X {
                    s: "1E3".to_owned(),
                },
            },
        );
    }

    #[test]
    fn serde_yaml_decodes_the_same_plain_scalar_as_a_float_when_the_target_field_is_float() {
        #[derive(Debug, Deserialize, PartialEq)]
        struct FloatDocument {
            x: FloatX,
        }

        #[derive(Debug, Deserialize, PartialEq)]
        struct FloatX {
            s: f64,
        }

        let document: FloatDocument = serde_yaml::from_str(INPUT).unwrap();

        assert_eq!(document.x.s, 1000.0);
    }

    #[test]
    fn serde_norway_can_parse_to_a_dynamic_value() {
        let value: serde_norway::Value = serde_norway::from_str(INPUT).unwrap();

        assert!(matches!(value["x"]["s"], serde_norway::Value::Number(_)));
    }

    #[test]
    fn serde_norway_does_not_coerce_a_dynamic_number_back_to_string_with_from_value() {
        let value: serde_norway::Value = serde_norway::from_str(INPUT).unwrap();

        let result = serde_norway::from_value::<String>(value["x"]["s"].clone());

        assert!(result.is_err());
        assert_eq!(norway_scalar_to_string(&value["x"]["s"]).unwrap(), "1000.0");
    }

    #[test]
    fn serde_norway_can_decode_a_tagged_dynamic_scalar_as_string_at_the_accessor_site() {
        let value: serde_norway::Value = serde_norway::from_str(TAGGED_STRING_INPUT).unwrap();

        let s = serde_norway::from_value::<String>(value["x"]["s"].clone()).unwrap();

        assert_eq!(s, "1E3");
    }

    #[test]
    fn serde_yaml_can_parse_to_a_dynamic_value() {
        let value: serde_yaml::Value = serde_yaml::from_str(INPUT).unwrap();

        assert!(matches!(value["x"]["s"], serde_yaml::Value::Number(_)));
    }

    #[test]
    fn serde_yaml_does_not_coerce_a_dynamic_number_back_to_string_with_from_value() {
        let value: serde_yaml::Value = serde_yaml::from_str(INPUT).unwrap();

        let result = serde_yaml::from_value::<String>(value["x"]["s"].clone());

        assert!(result.is_err());
        assert_eq!(yaml_scalar_to_string(&value["x"]["s"]).unwrap(), "1000.0");
    }

    #[test]
    fn serde_yaml_can_decode_a_tagged_dynamic_scalar_as_string_at_the_accessor_site() {
        let value: serde_yaml::Value = serde_yaml::from_str(TAGGED_STRING_INPUT).unwrap();

        let s = serde_yaml::from_value::<String>(value["x"]["s"].clone()).unwrap();

        assert_eq!(s, "1E3");
    }
}
