"""Tool entry point.

`python -m tools version` prints the tools version.
`python -m tools.<name> run` invokes one tool (WO4 ports them).
"""

import sys

from . import __version__


def main() -> int:
    args = sys.argv[1:]
    if args == ["version"]:
        print(f"jh-tools {__version__}")
        return 0
    print("usage: python -m tools version | python -m tools.<name> run", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
