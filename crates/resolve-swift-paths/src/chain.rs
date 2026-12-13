//! `Chain`: supertype paths in walk order, each with its nodes.

use shared_model::Node;

/// Type paths in the order a walk reached them, each with the nodes of the type at that path (its declaration and its
/// extensions). The fork keeps a `Map`, whose iteration order is insertion order; a list keeps that order.
pub type Chain = Vec<(String, Vec<Node>)>;
