Work in progress: Not production-ready.

# Processing RDF for Noir ZK in Rust: Encoding RDF for ZK

Transforms input canonical RDF (N-quads) into Field elements.

## Semantic model

Each quad is interpreted as a 5-Tuple, to account for the granularity of Literal value space and lexical space:

```rust
(subject, predicate, object_value, object_suffix, graph_name)
````

where the suffix refers to either the datatype or the language tag.

A object_suffix, and a graph_name are both optional.

## Hashing

Each term of the 5-tuple is concatenated.

We hash "" if optional terms are not present (TODO ?).

Then we take the SHA-256 hash of this concatenation, resulting in ("random") 32 bytes.

```rust
H(subject || predicate || object_value || object_suffix || graph_name)

The output is mapped into the BN254 scalar field, generating an array of Field elements, using the `arkworks` library prime field reduction method `Fr::from_be_bytes_mod_order(&hash)`. The hash input are bytes from {0,1}^{256}, which are interpreted as an integer from big endian. FInally, the modulo r (BN254 Scalar Field modulus) is computed. This method matches Noir's `bytes32_to_field` method from the standard library.

# How to run

```rust
cargo run
````
