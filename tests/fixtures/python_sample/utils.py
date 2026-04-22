"""
utils.py — some helpers. format_name and compute_score are used.
           sanitize_input, retry_request, and legacy_parse are DEAD CODE.
"""


def format_name(name: str) -> str:
    """Used in main.py — should NOT be flagged."""
    return name.strip().title()


def compute_score(age: int) -> float:
    """Used in main.py — should NOT be flagged."""
    return round(age * 1.5, 2)


def sanitize_input(text: str) -> str:
    """DEAD CODE — defined here, never called anywhere."""
    return text.strip().lower().replace(" ", "_")


def retry_request(url: str, max_retries: int = 3) -> str:
    """DEAD CODE — was used in an old HTTP module, now orphaned."""
    for attempt in range(max_retries):
        try:
            return f"response from {url}"
        except Exception:
            if attempt == max_retries - 1:
                raise
    return ""


def legacy_parse(raw: bytes) -> dict:
    """DEAD CODE — leftover from a migration, never called."""
    return {"raw": raw.decode("utf-8")}
