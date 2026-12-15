# Ting's parsing kernel

The parsing kernel turns source text into syntax trees. Ting uses those trees to identify definitions
and references. The [kernel directory](../kernel/) contains the parser from
[Codedaptive's CodeGraph fork](https://github.com/codedaptive/codegraph).

## Provenance

The source is the `codegraph-kernel` directory on the fork's `ours` branch at commit `e338c28355`.
Send parser fixes to that fork. To update Ting, copy the directory from the chosen commit into
[kernel](../kernel/) unchanged and update the recorded commit here in the same change.

## How it is compiled

- [Ting's kernel crate](../crates/kernel/src/lib.rs) loads Rust modules from
  [the upstream source](../kernel/src/) and defines the stack guard used by recursive parsers.
- [The grammar build script](../kernel-grammars/build.rs) compiles the bundled C parsers from
  [the kernel](../kernel/grammars/) and [Ting's additional grammars](../kernel-grammars/grammars/).
  The [source list](../kernel-grammars/grammars/SOURCES) records the additional grammars' origins
  and build patches.
- [The extraction entry point](../crates/extract-base/src/kernel_parse/extract_file.rs) accepts a
  file path, source text and language. It returns the definitions and references used to build the graph.

## License and attribution

The kernel is MIT licensed. [NOTICE](../NOTICE) lists the third-party licenses for the kernel and
grammars. The upstream license follows.

    MIT License

    Copyright (c) 2026 Colby Mchenry

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.
