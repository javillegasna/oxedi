"""The names a package gives to what a map names in words: snake case, unique inside one scope."""

import re
from collections.abc import Sequence

from .model import PackageError

_WORDS = re.compile(r"[a-z0-9]+")
# A name does not start with a digit; the built-in packages have no prefix of their own for one.
_DIGIT_PREFIX = "n_"


def snake(text: str, where: str) -> str:
    """The ASCII letters and digits of `text` in lower case, each run of anything else one `_`.
    `where` says where the text comes from and what it names, for the error of a text that holds
    no word."""
    words = _WORDS.findall(text.lower())
    if not words:
        raise PackageError(where, f'"{text}" holds no ASCII letter or digit', "give it letters or digits")
    name = "_".join(words)
    return _DIGIT_PREFIX + name if name[0].isdigit() else name


def unique(names: Sequence[str]) -> tuple[str, ...]:
    """`names` in order, a name met again numbered `_2`, `_3`: the next number no name before it
    holds, so a written `x_2` is never given twice."""
    used: set[str] = set()
    numbers: dict[str, int] = {}
    result = []
    for name in names:
        candidate = name
        while candidate in used:
            numbers[name] = numbers.get(name, 1) + 1
            candidate = f"{name}_{numbers[name]}"
        used.add(candidate)
        result.append(candidate)
    return tuple(result)
