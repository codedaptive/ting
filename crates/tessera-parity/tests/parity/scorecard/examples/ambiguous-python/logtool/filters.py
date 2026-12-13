LEVELS = ["DEBUG", "INFO", "WARNING", "ERROR"]
ALIASES = {"WARN": "WARNING", "ERR": "ERROR"}


def normalize(level):
    level = level.strip().upper()
    return ALIASES.get(level, level)


class Filter:
    def __init__(self, level, word):
        self.level = normalize(level)
        self.word = word

    def accepts(self, entry):
        level = normalize(entry.level)
        if level in LEVELS and LEVELS.index(level) < LEVELS.index(self.level):
            return False
        return self.word in entry.message.lower()


def parse(expression):
    def normalize(token):
        token = token.strip()
        return token[1:] if token.startswith("@") else token

    level, _, word = expression.partition(":")
    return Filter(normalize(level).upper() or "DEBUG", normalize(word).lower())
