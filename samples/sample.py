# header comment for the Python sample
import os
from typing import Optional

MAX_RETRIES: int = 3
TABLE = {"a": 1, "b": 2}


# a top-level function with a nested function that disappears
def abc(a: int) -> int:
    def helper(x: int) -> int:
        return x * 2

    y = helper(a) + 1
    return y


# single-line body
def one_liner(): return 42


@staticmethod
def decorated(x: int) -> int:
    return x + 1


class Foo:
    """A class whose structure must be kept."""

    count: int = 0

    def bar(self) -> int:
        self.count += 1
        return self.count

    async def fetch(self, path: str) -> str:
        with open(path) as f:
            return f.read()
