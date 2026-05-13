use serde::{Deserialize, Serialize};

const INPUT: &str = "\
x:
  s: 1E3
";

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct Document {
    x: X,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct X {
    s: String,
}

fn main() -> Result<(), serde_norway::Error> {
    let document: Document = serde_norway::from_str(INPUT)?;

    println!("input YAML:\n{INPUT}");
    println!("decoded Rust value: {document:#?}");
    println!("decoded x.s as a String: {:?}", document.x.s);

    let encoded = serde_norway::to_string(&document)?;
    println!("encoded back to YAML:\n{encoded}");

    Ok(())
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
}
