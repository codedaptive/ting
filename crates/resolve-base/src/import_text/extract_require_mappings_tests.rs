// codechi:test zut
//! CommonJS `require` bindings: default, destructured, aliased, a member, and each declarator of a list.

use super::extract_require_mappings::extract_require_mappings;

fn found(source: &str) -> Vec<String> {
    extract_require_mappings(source)
        .iter()
        .map(|m| {
            format!(
                "{}<{}@{}{}",
                m.local_name,
                m.exported_name,
                m.source,
                if m.is_default { " default" } else { "" }
            )
        })
        .collect()
}

#[test]
fn a_whole_module_and_a_member_of_it() {
    assert_eq!(
        found("const express = require('express');"),
        ["express<default@express default"]
    );
    assert_eq!(
        found("var methods = require('./utils').methods;"),
        ["methods<methods@./utils"]
    );
    assert_eq!(found("let m = require( \"./m\" ) . run;"), ["m<run@./m"]);
}

#[test]
fn destructuring_with_aliases() {
    assert_eq!(
        found("const { a, b: c, d } = require('./r');"),
        ["a<a@./r", "c<b@./r", "d<d@./r"]
    );
}

#[test]
fn every_declarator_of_a_list_counts() {
    let source = "var express = require('../'),\n  request = require('supertest');";
    assert_eq!(
        found(source),
        [
            "express<default@../ default",
            "request<default@supertest default"
        ]
    );
}

#[test]
fn a_require_that_is_not_bound_is_not_a_mapping() {
    assert!(found("require('./side');\nmodule.exports = require('./lib/express');").is_empty());
    assert!(found("const x = other('./a');").is_empty());
}
