use super::python_shebang;

#[test]
fn recognizes_the_first_line_interpreter() {
    for (source, expected) in [
        ("#!python", true),
        ("#! /usr/bin/python3 -O\nprint(1)", true),
        ("#!/opt/bin/python3.12\r\n", true),
        ("#!python12.34", true),
        ("#!/usr/bin/env python3", true),
        ("#!env\t-S VAR=x /opt/bin/python3.12 -u", true),
        ("#!env --split-string python", true),
        ("#!env -i -u PATH --unset HOME -C dir --chdir tmp -P bin python3", true),
        ("#!env -u python3 sh", false),
        ("#!env VAR=python3", false),
        ("#!env node python", false),
        ("#!env -S\npython", false),
        ("#!/bin/sh python3", false),
        ("#!python2", false),
        ("#!pythonista", false),
        ("#!python3.", false),
        ("#!python.12", false),
        ("#!python3.12a", false),
        ("#!python3.12.1", false),
        ("#!", false),
        ("", false),
        ("python3", false),
        (" #!python", false),
        ("\n#!python3", false),
    ] {
        assert_eq!(python_shebang(source), expected, "{source:?}");
    }
}
