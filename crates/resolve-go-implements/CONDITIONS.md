# resolve-go-implements

- go_implements_edges links a matching public method → tests/go_implements_edges.rs::go_implements_edges
- Arity or parameter type disagreement prevents a link → tests/go_implements_edges.rs::go_implements_edges
- Private methods require the same package → tests/go_implements_edges.rs::go_implements_edges
- Empty interfaces are ignored → tests/go_implements_edges.rs::go_implements_edges
- Embedding the interface does not imply a new link → tests/go_implements_edges.rs::go_implements_edges
- Embedded implementation links follow direct links → tests/go_implements_edges.rs::go_implements_edges
- Parked standard-library embeddings must match the method arity → tests/go_implements_edges.rs::go_implements_edges
- A heuristic implements edge preserves line, provenance, interface and registration metadata → tests/go_implements_edges.rs::go_implements_edge_fields
