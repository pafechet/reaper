"""
python_sample — a multi-file Python project with deliberate dead code.
This is the main entry point; it only uses a subset of the defined symbols.
"""

from utils import format_name, compute_score
from models import User


def main():
    user = User(name="Alice", age=30)
    label = format_name(user.name)
    score = compute_score(user.age)
    print(f"{label} has score {score}")


if __name__ == "__main__":
    main()
