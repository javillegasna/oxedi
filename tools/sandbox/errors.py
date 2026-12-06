"""The one error the sandbox raises: what failed, where, and what to do about it."""


class SandboxError(Exception):
    """A reason the sandbox stops; printed as one line, exit status 2."""

    def __init__(self, what: str, where: str, todo: str):
        super().__init__(f"sandbox: {what} · {where} · {todo}")
