#!/usr/bin/env python3
"""The translations of what the Crumpet apps share.

    python3 scripts/i18n.py          gather the English into i18n/en.json
    python3 scripts/i18n.py --check  the same, but fail if anything would change or
                                     any translation is missing, left over or broken

How, and what the files hold: see words.py, which each app's own script uses too.
"""
import os

import words

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The on-screen keyboard's wide keys (src/osk.rs), which no @tr holds, and what the
# last one says where it does not search.
MESSAGES = ["space", "delete", "search", "shift", "enter", "done", "New line", "Write it on your phone"]

# What src/streams.rs counts.
COUNTED = [("{n} viewer", "{n} viewers")]

if __name__ == "__main__":
    words.gather(ROOT, os.path.join(ROOT, "i18n"), words.shared()["slint"], MESSAGES, COUNTED)
