from collections import Counter


def render(entries):
    summary = Summary()
    for entry in entries:
        summary.add(entry)
    return summary.render()


class Summary:
    def __init__(self):
        self.counts = Counter()
        self.latest = None

    def add(self, entry):
        self.counts[entry.level] += 1
        self.latest = entry.timestamp

    def render(self):
        lines = [f"{level:<8}{count:>6}" for level, count in sorted(self.counts.items())]
        lines.append(f"last entry: {self.latest or '-'}")
        return "\n".join(lines)
