import csv
import sys

from .reports import reorder_report, summary
from .stock import find_item, load_items

COSTS = {'bolt-m4': 0.12, 'nut-m4': 0.05, 'washer-m4': 0.02, 'bracket-l': 1.80}


def read_rows(path):
    with open(path, newline='') as handle:
        return list(csv.DictReader(handle))


def main(argv=None):
    argv = argv if argv is not None else sys.argv[1:]
    items = load_items(read_rows(argv[0]), COSTS)
    if len(argv) > 1:
        item = find_item(items, argv[1])
        print(summary([item]) if item else f"unknown sku {argv[1]}")
        return
    print(summary(items))
    print(reorder_report(items))


if __name__ == '__main__':
    main()
