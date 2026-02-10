use sha2::{Digest, Sha256};
use ark_bn254::Fr;
use ark_ff::PrimeField;

// Parses each quad
// Produces 5 atomic elements per quad
// Hash each atom using SHA256
// Outputs Vec<Fr> (BN254 field elements)

/// Fixed semantics of positions (not by indexing, but by position of concatenation)

#[derive(Debug, Clone)]
pub struct Quad {
    pub subject: String,
    pub predicate: String,
    pub object_value: Option<String>,
    pub object_suffix: Option<String>, // datatype IRI or @lang tag
    pub graph_name: Option<String>,
}

/// Parse canonical n-quads line-by-line
fn parse_nquad_line(line: &str) -> Quad {
    let line = line.trim_end_matches(" .").trim();

    // Tokenize while respecting quoted literals
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for c in line.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                current.push(c);
            }
            ' ' if !in_quotes => {
                if !current.is_empty() {
                    tokens.push(current.clone());
                    current.clear();
                }
            }
            _ => current.push(c),
        }
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    assert!(
        tokens.len() == 4,
        "Expected 4 RDF terms, got {}: {:?}",
        tokens.len(),
        tokens
    );

    let subject = tokens[0].to_string();
    let predicate = tokens[1].to_string();
    let object = &tokens[2];
    let graph = tokens[3].to_string();

    let (object_value, object_suffix) = parse_object(object);

    Quad {
        subject,
        predicate,
        object_value,
        object_suffix,
        graph_name: Some(graph),
    }
}


/// Special handling of Objects (may contain one or two values)
fn parse_object(obj: &str) -> (Option<String>, Option<String>) {
    // IRI object
    if obj.starts_with('<') {
        return (Some(obj.to_string()), None);
    }

    // Literal
    if obj.starts_with('"') {
        // Split literal and suffix
        if let Some(idx) = obj.rfind('"') {
            let value = &obj[..=idx];
            let suffix = &obj[idx + 1..];

            let suffix = if suffix.is_empty() {
                None
            } else {
                Some(suffix.to_string())
            };

            return (Some(value.to_string()), suffix);
        }
    }

    println!("ParsedRDF object: {}", obj);

    panic!("Unsupported RDF object: {}", obj);
}


fn hash_quad_to_field(q: &Quad) -> Fr {
    let mut hasher = Sha256::new();

    hasher.update(q.subject.as_bytes());
    hasher.update(q.predicate.as_bytes());
    hasher.update(q.object_value.as_deref().unwrap_or("").as_bytes());
    hasher.update(q.object_suffix.as_deref().unwrap_or("").as_bytes());
    hasher.update(q.graph_name.as_deref().unwrap_or("").as_bytes());

    let hash = hasher.finalize();
    Fr::from_be_bytes_mod_order(&hash)
}

fn main() {
    println!("Hello, rdf to zk!");

    let dataset = r#"
<http://example/users#alice> <schema:birthDate> "1990-01-01"^^<http://www.w3.org/2001/XMLSchema#date> _:c14n0 .
<http://example/users#alice> <schema:citizenship> <did:example:DE> _:c14n0 .
<http://example/users#alice> <schema:issuer> <webid:example:issuer1> _:c14n0 .
<http://example/users#alice> <schema:status> "active" _:c14n0 .
"#;

    let quads: Vec<Quad> = dataset
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_nquad_line)
        .collect(); // returns Quad structure elements with positional semantics defined by concatenation order

    println!("Parsed Quads:\n{:#?}", quads);

    let field_elements: Vec<Fr> = quads.iter().map(hash_quad_to_field).collect();
    println!("Field Elements:\n{:?}", field_elements);
}
