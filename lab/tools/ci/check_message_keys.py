#!/usr/bin/env python3
"""ADR-0133 gate: L1 passes message keys, never text, as diagnostic messages.

Fails when a non-test file of 01_core/src passes a string literal or a
`format!` template as the message or hint of a diagnostic, the lexer, parser and
syntax-tree errors included. The scan lives in lab/tools/contracts/message_catalog.py.
"""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'contracts'))
import message_catalog  # noqa: E402


def main() -> int:
    return message_catalog.gate()


if __name__ == '__main__':
    sys.exit(main())
