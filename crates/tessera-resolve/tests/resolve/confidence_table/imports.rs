//! Confidence of import resolutions through real indexed projects.

use super::{check, store_found, Row};

pub(crate) const CASES: &[crate::Case] = &[
    ("zit_confidence_imports", || {
        let rows: &[Row] = &[
            Row {
                method: "Import", case: "namespace import to module file", value: 0.9, by: "import",
                fork: "IR:3959", rust: "rb/resolve_module_import_to_file.rs:49",
                files: &[("src/lib.ts", "export function work() {}\n"), ("src/main.ts", "import * as lib from './lib';\n")],
                from: "src/main.ts", target: "src/lib.ts", imports: true,
            },
            Row {
                method: "Import", case: "named class import member", value: 0.9, by: "import",
                fork: "IR:3454", rust: "rb/resolve_import_binding.rs:74,118-119",
                files: &[("src/lib.ts", "export class Service { static work() {} }\n"), ("src/main.ts", "import { Service } from './lib';\nfunction run() { Service.work(); }\n")],
                from: "src/main.ts", target: "Service::work", imports: true,
            },
            Row {
                method: "Import", case: "barrel re-export source", value: 0.9, by: "import",
                fork: "IR:3528", rust: "rb/resolve_via_import.rs:110-114",
                files: &[("src/index.ts", "export { Button } from './button';\n"), ("src/button.ts", "export function Button() {}\n")],
                from: "src/index.ts", target: "Button", imports: true,
            },
            Row {
                method: "Import", case: "C quoted sibling include", value: 0.92, by: "import",
                fork: "IR:3223", rust: "rb/resolve_c_include.rs:11,35",
                files: &[("src/main.c", "#include \"config.h\"\nint main(void) { return 0; }\n"), ("src/config.h", "int value;\n")],
                from: "src/main.c", target: "src/config.h", imports: true,
            },
            Row {
                method: "Import", case: "C include directory", value: 0.9, by: "import",
                fork: "IR:3234", rust: "rb/resolve_c_include.rs:13,39",
                files: &[("app/main.cpp", "#include <net/socket>\nint main() { return 0; }\n"), ("include/net/socket.hpp", "int socket_fn();\n")],
                from: "app/main.cpp", target: "include/net/socket.hpp", imports: true,
            },
            Row {
                method: "Import", case: "COBOL copybook", value: 0.9, by: "import",
                fork: "IR:3257", rust: "rb/resolve_cobol_copybook.rs:9,36",
                files: &[("app/cbl/SOURCE.cbl", "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. SOURCE.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY COCOM01Y.\n       PROCEDURE DIVISION.\n           STOP RUN.\n"), ("app/cpy/cocom01y.cpy", "       01 BOOK-RECORD PIC X(10).\n")],
                from: "app/cbl/SOURCE.cbl", target: "app/cpy/cocom01y.cpy", imports: true,
            },
            Row {
                method: "Import", case: "Python named exported symbol", value: 0.9, by: "import",
                fork: "IR:3505", rust: "rb/resolve_python_import.rs:68",
                files: &[("main.py", "from pkg import foo\n\ndef run():\n    foo()\n"), ("pkg/__init__.py", "from .impl import foo\n"), ("pkg/impl.py", "def foo():\n    return 1\n")],
                from: "main.py", target: "foo", imports: true,
            },
            Row {
                method: "Import", case: "Python absolute dotted module", value: 0.9, by: "import",
                fork: "IR:3985", rust: "rb/resolve_python_module_import.rs:17,42",
                files: &[("main.py", "from pkg.mod import foo\n"), ("pkg/__init__.py", ""), ("pkg/mod.py", "def foo(): pass\n")],
                from: "main.py", target: "pkg/mod.py", imports: true,
            },
            Row {
                method: "Import", case: "Python module member", value: 0.85, by: "import",
                fork: "IR:3720", rust: "rb/resolve_python_module_member.rs:42",
                files: &[("pkg/__init__.py", ""), ("pkg/ledger.py", "def append(x):\n    return x\n"), ("pkg/main.py", "from pkg import ledger\n\ndef run():\n    ledger.append(1)\n")],
                from: "pkg/main.py", target: "append", imports: true,
            },
            Row {
                method: "Import", case: "Python submodule import", value: 0.9, by: "import",
                fork: "IR:3953", rust: "rb/resolve_python_submodule_import.rs:55",
                files: &[("main.py", "from pkg import certs\n"), ("pkg/__init__.py", "from . import certs\n"), ("pkg/certs.py", "def where():\n    return 1\n")],
                from: "main.py", target: "pkg/certs.py", imports: true,
            },
            Row {
                method: "Import", case: "JVM fully qualified declaration", value: 0.95, by: "import",
                fork: "IR:2694", rust: "rb/jvm/resolve_jvm_import.rs:31",
                files: &[("src/Thing.java", "package com.example;\npublic class Thing {}\n"), ("src/Main.java", "import com.example.Thing;\nclass Main {}\n")],
                from: "src/Main.java", target: "com.example::Thing", imports: true,
            },
            Row {
                method: "Import", case: "Java import of Kotlin facade file", value: 0.9, by: "import",
                fork: "IR:2681", rust: "rb/jvm/resolve_jvm_import.rs:51",
                files: &[("src/Utils.kt", "package com.example\nfun useful() {}\n"), ("src/Main.java", "import com.example.UtilsKt;\nclass Main {}\n")],
                from: "src/Main.java", target: "src/Utils.kt", imports: true,
            },
            Row {
                method: "Import", case: "Java imported static member", value: 0.9, by: "import",
                fork: "IR:4142", rust: "rb/jvm/resolve_java_imported_reference.rs:47",
                files: &[("src/Thing.java", "package com.example;\npublic class Thing { public static void work() {} }\n"), ("src/Main.java", "import com.example.Thing;\nclass Main { void run() { Thing.work(); } }\n")],
                from: "src/Main.java", target: "com.example::Thing::work", imports: true,
            },
            Row {
                method: "Import", case: "Lua require module file", value: 0.9, by: "import",
                fork: "IR:3882", rust: "r/driver/match_lua_require.rs:26",
                files: &[("main.lua", "local mod = require('mod')\n"), ("mod.lua", "local M = {}\nreturn M\n")],
                from: "main.lua", target: "mod.lua", imports: false,
            },
            Row {
                method: "Import", case: "Lua local alias target", value: 0.9, by: "import",
                fork: "NM:2531", rust: "r/name_match/lua/lua_alias_target.rs:25",
                files: &[("main.lua", "local adapt = require('utils').adapt\nadapt()\n"), ("utils.lua", "local function adapt() end\nreturn { adapt = adapt }\n")],
                from: "main.lua", target: "adapt", imports: false,
            },
            Row {
                method: "Import", case: "named import's exported symbol", value: 0.9, by: "import",
                fork: "IR:3505", rust: "rb/resolve_import_binding.rs:75",
                files: &[("src/a.ts", "export function aFn(): void {}\n"), ("src/b.ts", "import { aFn } from './a';\nexport function bFn(): void { aFn(); }\n")],
                from: "src/b.ts", target: "aFn", imports: true,
            },
            Row {
                method: "Import", case: "module import to file", value: 0.9, by: "import",
                fork: "IR:3959", rust: "rb/resolve_via_import.rs:69-73",
                files: &[("src/main.ts", "import './polyfills';\n"), ("src/polyfills.ts", "export {};\n")],
                from: "src/main.ts", target: "src/polyfills.ts", imports: true,
            },
            Row {
                method: "Import", case: "Dart directive URI", value: 0.9, by: "import",
                fork: "IR:3198", rust: "r/name_match/dart_scope/decide_dart_reference.rs:36",
                files: &[("lib/src/internal_style.dart", "abstract class InternalStyle {}\n"), ("lib/src/style/url.dart", "import '../internal_style.dart';\nclass UrlStyle extends InternalStyle {}\n")],
                from: "lib/src/style/url.dart", target: "lib/src/internal_style.dart", imports: true,
            },
            Row {
                method: "Import", case: "Dart prefixed call", value: 0.9, by: "import",
                fork: "NM:5280", rust: "r/name_match/dart_scope/members/match_dart_prefixed_call.rs:39",
                files: &[("pubspec.yaml", "name: path\n"), ("lib/path.dart", "String normalize(String path) => path;\n"), ("test/url_test.dart", "import 'package:path/path.dart' as path;\nvoid main() { path.normalize('a'); }\n")],
                from: "test/url_test.dart", target: "normalize", imports: true,
            },
            Row {
                method: "Import", case: "Razor using simple name", value: 0.9, by: "import",
                fork: "IX:3950", rust: "r/driver/razor/resolve_razor_using.rs:34",
                files: &[("Lib/Other/Widget.cs", "namespace Lib.Other\n{\n public class Widget {}\n}\n"), ("Lib/Models/Widget.cs", "namespace Lib.Models\n{\n public class Widget {}\n}\n"), ("Pages/Index.razor", "@using Lib.Models\n\n<Widget />\n")],
                from: "Pages/Index.razor", target: "Lib.Models::Widget", imports: false,
            },
        ];
        check(rows, store_found);
    }),
];
