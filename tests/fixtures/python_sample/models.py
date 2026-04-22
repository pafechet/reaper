"""
models.py — data models. User is used. AdminUser and AuditLog are DEAD CODE.
"""


class User:
    """Used in main.py — should NOT be flagged."""

    def __init__(self, name: str, age: int):
        self.name = name
        self.age = age

    def __repr__(self):
        return f"User(name={self.name!r}, age={self.age})"


class AdminUser:
    """DEAD CODE — defined but never instantiated or referenced."""

    def __init__(self, name: str, permissions: list):
        self.name = name
        self.permissions = permissions

    def has_permission(self, perm: str) -> bool:
        return perm in self.permissions


class AuditLog:
    """DEAD CODE — planned feature, never wired up."""

    entries: list = []

    def record(self, event: str) -> None:
        self.entries.append(event)

    def export(self) -> str:
        return "\n".join(self.entries)
