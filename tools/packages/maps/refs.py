"""The one spelling of an element reference."""


def pos(position: int) -> str:
    """A 1-based element or component position as a map spells it: two digits."""
    return f"{position:02d}"


def ref(segment: str, *path: int) -> str:
    """The reference of an element or component: `N102`, and `SV107-01` for a component. The
    path is the element's position, then its component's."""
    return segment + "-".join(pos(position) for position in path)
