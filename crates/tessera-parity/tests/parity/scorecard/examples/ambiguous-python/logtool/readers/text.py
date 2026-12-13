import re
from dataclasses import dataclass

LINE = re.compile(r"^(\S+ \S+) \[(\w+)\] (.*)$")


@dataclass
class Entry:
    timestamp: str
    level: str
    message: str


def parse(line):
    match = LINE.match(line.strip())
    if match is None:
        return None
    timestamp, level, message = match.groups()
    return Entry(timestamp, level.upper(), message)


def load(path):
    with open(path, encoding="utf-8") as handle:
        return [entry for entry in map(parse, handle) if entry is not None]
