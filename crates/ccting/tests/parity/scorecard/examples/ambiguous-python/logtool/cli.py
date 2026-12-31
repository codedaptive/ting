import sys

import logtool.filters
from logtool.readers.text import load
from logtool.readers.jsonl import load as load_jsonl
from logtool.summary import render


def read_all(paths):
    entries = []
    for path in paths:
        if path.endswith(".jsonl"):
            entries.extend(load_jsonl(path))
        else:
            entries.extend(load(path))
    return entries


def main(argv):
    if len(argv) < 3:
        print("usage: logtool FILTER PATH...", file=sys.stderr)
        return 2
    chosen = logtool.filters.parse(argv[1])
    selected = [entry for entry in read_all(argv[2:]) if chosen.accepts(entry)]
    print(render(selected))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
