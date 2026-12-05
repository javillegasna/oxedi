"""The one error the map reader raises."""


class MapError(Exception):
    """A map cannot be read: where it failed, what failed and what to do."""
    def __init__(self, file: str, path: tuple[str, ...], problem: str, remedy: str) -> None:
        super().__init__(file, path, problem, remedy)
        self.file = file
        self.path = path
        self.problem = problem
        self.remedy = remedy

    def __str__(self) -> str:
        return f"{self.file} · {'/'.join(self.path)} · {self.problem} · {self.remedy}"
