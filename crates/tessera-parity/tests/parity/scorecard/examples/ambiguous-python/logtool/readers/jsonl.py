import json

from logtool.readers.text import Entry


def parse(line):
    record = json.loads(line)
    return Entry(record["ts"], record.get("level", "INFO").upper(), record["msg"])


def load(path):
    entries = []
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            if line.strip():
                entries.append(parse(line))
    return entries
