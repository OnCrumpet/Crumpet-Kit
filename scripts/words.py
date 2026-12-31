"""The words of a Crumpet app: gathering the English, and checking the translations.

Not run by itself. This crate's `scripts/i18n.py` uses it for the words of what is
shared, and each app's for its own; an app finds it where Cargo put this crate.

The English text is written once, where it is used:
  * `@tr("...")` in the .slint files (the interface);
  * string literals in Rust code (notices, errors, what an install did).

It is gathered into `en.json` in the app's i18n folder. Each other language is a file
beside it, English text to translated text (a list of forms for text that counts
things). From those, `po/<language>/LC_MESSAGES/<package>.po` is written for Slint
(which looks for the package's own name), and Slint builds the translations into the
program. What is shared is translated once, here: an app's .po files get those texts
too, since an app builds the shared parts into itself.
"""
import json, os, re, sys

# Code: (its own name, gettext's rule for which form goes with a number, forms).
LANGUAGES = {
    "es": ("Español", "nplurals=2; plural=(n != 1);", 2),
    "fr": ("Français", "nplurals=2; plural=(n > 1);", 2),
    "de": ("Deutsch", "nplurals=2; plural=(n != 1);", 2),
    "pt": ("Português (Brasil)", "nplurals=2; plural=(n > 1);", 2),
    "it": ("Italiano", "nplurals=2; plural=(n != 1);", 2),
    "ru": ("Русский", "nplurals=3; plural=(n%10==1 && n%100!=11 ? 0 : n%10>=2 && n%10<=4 && (n%100<12 || n%100>14) ? 1 : 2);", 3),
    "zh": ("简体中文", "nplurals=1; plural=0;", 1),
    "ja": ("日本語", "nplurals=1; plural=0;", 1),
    "ko": ("한국어", "nplurals=1; plural=0;", 1),
    "hi": ("हिन्दी", "nplurals=2; plural=(n != 1);", 2),
    "ar": ("العربية", "nplurals=6; plural=(n==0 ? 0 : n==1 ? 1 : n==2 ? 2 : n%100>=3 && n%100<=10 ? 3 : n%100>=11 ? 4 : 5);", 6),
}
COUNTED_CALL = re.compile(r'\b(?:counted|trn|trn_shown)\(\s*(?:[^"()]*?,\s*)?"((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"', re.S)
LITERAL = re.compile(r'"((?:[^"\\]|\\.)*)"')


def unescape(text):
    return (text.replace('\\"', '"').replace("\\n", "\n").replace("\\'", "'").replace("\\\\", "\\"))


def shared():
    """This crate's own .slint files and its translations, for an app that uses it."""
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    ui = os.path.join(root, "ui")
    return {
        "slint": sorted(os.path.join(ui, name) for name in os.listdir(ui) if name.endswith(".slint")),
        "i18n": os.path.join(root, "i18n"),
    }


def slint_strings(paths):
    """(context, text, plural or None) for every @tr in these .slint files."""
    found = []
    for path in paths:
        component = ""
        for line in open(path, encoding="utf-8"):
            declared = re.match(r"\s*(?:export\s+)?(?:component|global)\s+([A-Za-z0-9_-]+)", line)
            if declared and not line.startswith((" ", "\t")):
                component = declared.group(1)
            if line.strip().startswith("//"):
                continue
            for at in re.finditer(r"@tr\(", line):
                rest = line[at.end():]
                first = LITERAL.match(rest)
                if not first:
                    raise SystemExit(f"{path}: @tr without a text: {line.strip()[:80]}")
                context, text, after = component, first.group(1), rest[first.end():]
                arrow = re.match(r"\s*=>\s*", after)
                if arrow:
                    second = LITERAL.match(after[arrow.end():])
                    context, text, after = text, second.group(1), after[arrow.end() + second.end():]
                bar = re.match(r"\s*\|\s*", after)
                plural = LITERAL.match(after[bar.end():]).group(1) if bar else None
                found.append((unescape(context), unescape(text), unescape(plural) if plural else None))
    return found


def gap(text):
    """Rust's "{name}" and "{:?}" are all one kind of gap to a translator: "{}"."""
    text = text.replace("{{", "\x00").replace("}}", "\x01")
    text = re.sub(r"\{[^{}]*\}", "{}", text)
    return text.replace("\x00", "{").replace("\x01", "}")


# Two words of text, or a word beside something filled in ("{} ratings", "Couldn't
# check: {}"). A single letter between or after a word is no end to it: "Choose a PIN",
# "GOG's website", "refills in 1 minute".
WORDS = re.compile(
    r"[A-Za-z]{2,}(?:['’]s)?(?: a| \d+)?[ ’'][A-Za-z]{2,}|\{[^{}]*\} ?[A-Za-z]{3,}|[A-Za-z]{3,}(?: ?[“(]?|[:…] +)\{[^{}]*\}"
)
# Marks that are for a machine and not for a person: commands, addresses, markup.
MARKS = re.compile(r"[=$<>|\\]|--|\./| -[A-Za-z]|&&")


def for_people(text):
    """Is this literal something a person is told, and not a command, a file's contents
    or the like? A text that only might be is taken for one: that shows at once as a text
    with no translation, to be translated or marked "(not shown)" where it is written. The
    other way round it would stand in English in every language with nothing saying so,
    as every text with a semicolon did, and every reason that began with two small words
    ("it gave no reason")."""
    if "\n" in text or not WORDS.search(text):
        return False
    # A semicolon belongs to a sentence where a word comes after it, and to code elsewhere.
    return not (MARKS.search(text) or re.search(r";(?! [A-Za-z{])", text))


def rust_strings(paths, one_word=lambda path: False):
    """Text these Rust files put on screen: literals of two words or more outside tests.
    `one_word` says of a file whether a word by itself counts there too."""
    return [gap(text) for text in rust_literals(paths, one_word)]


def rust_filled(paths, fills):
    """Which of those texts have a gap that takes a word of the app's own, and which
    words: `fills` says it by the gap's name in the code. With {"age": ["today"]},
    "new version {age}" is known to be filled with "today", which is translated there; a
    single word in any other gap is a name, and stays as it is."""
    filled = {}
    for text in rust_literals(paths):
        names = re.findall(r"\{([^{}]*)\}", text.replace("{{", "").replace("}}", ""))
        words = sorted({word for name in names for word in fills.get(name.split(":")[0], [])})
        if words:
            filled[gap(text)] = words
    return filled


def without_tests(source):
    """A Rust file up to its tests, those for one system only among them
    (`#[cfg(all(test, unix))]`): they stand at the end of it, at the start of a line. (One
    thing further in that only tests use does not end the file.)"""
    tests = re.search(r"^#\[cfg\((?:test|all\(test\b[^\]]*)\)\]", source, re.MULTILINE)
    return source[:tests.start()] if tests and tests.start() > 0 else source


def rust_literals(paths, one_word=lambda path: False):
    """The same, with each gap still under its name in the code."""
    found = []
    for path in paths:
        with open(path, encoding="utf-8") as file:
            source = without_tests(file.read())
        # A literal may run over several lines with a trailing backslash.
        source = re.sub(r"\\\n\s*", "", source)
        own = one_word(path)
        for line in source.split("\n"):
            stripped = line.strip()
            if stripped.startswith(("//", "#[", "eprintln!", "println!", "debug_assert", "assert")) or ".expect(" in line:
                continue
            # Names of folders and marks in files, which nobody is shown.
            if "(not shown)" in line:
                continue
            for literal in LITERAL.finditer(line):
                text = unescape(literal.group(1))
                alone = own and re.fullmatch(r"[A-Z][a-z]{2,}(…|\.)?", text)
                if not (alone or for_people(text)) or text.startswith(("http", "/", "bilby ", "crumpet-market: ", "crumpet-games: ")):
                    continue
                found.append(text)
    return found


def rust_counted(paths):
    """(singular, plural) for every count these Rust files name both forms of."""
    found = []
    for path in paths:
        with open(path, encoding="utf-8") as file:
            source = without_tests(file.read())
        found += [(unescape(one), unescape(many)) for one, many in COUNTED_CALL.findall(source)]
    return found


def gaps_of(text):
    """How many things are filled in. "{}" and "{0}" are the same gap written two ways."""
    names = re.findall(r"\{([^{}]*)\}", text)
    return (len([n for n in names if n != "n"]), "n" in names)


def po_text(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'


def po_for(code, translations, interface, others={}, own=()):
    """`others`: the translations of what `own` does not hold, which is said elsewhere."""
    name, rule, forms = LANGUAGES[code]
    out = ['msgid ""', 'msgstr ""', f'"Language: {code}\\n"', '"Content-Type: text/plain; charset=UTF-8\\n"', f'"Plural-Forms: {rule}\\n"', ""]
    for context, text, plural in interface:
        translated = (others if own and (context, text, plural) not in own else translations).get(text)
        if plural:
            if not (isinstance(translated, list) and len(translated) == forms):
                continue
            out += [f"msgctxt {po_text(context)}", f"msgid {po_text(text)}", f"msgid_plural {po_text(plural)}"]
            out += [f"msgstr[{n}] {po_text(form)}" for n, form in enumerate(translated)]
        else:
            if not (isinstance(translated, str) and translated):
                continue
            out += [f"msgctxt {po_text(context)}", f"msgid {po_text(text)}", f"msgstr {po_text(translated)}"]
        out.append("")
    return "\n".join(out)


def gather(root, i18n, slint, messages, counted, package=None, uses=None, filled=None):
    """Write `en.json` and the .po files in `i18n`, or with --check say what would change
    and what is missing, left over or broken.

    slint, messages, counted: the app's own .slint files, its messages, and its counts.
    package: the app's name, for its .po files; None where none are wanted.
    uses: `shared()`, for an app: what is translated there already.
    filled: which messages take a word of the app's own (see `rust_filled`).
    """
    check = "--check" in sys.argv
    own = sorted(set(slint_strings(slint)), key=lambda entry: (entry[1], entry[0]))
    interface = sorted(set(own) | set(slint_strings(uses["slint"]) if uses else ()), key=lambda entry: (entry[1], entry[0]))
    plurals = sorted({(text, plural) for _, text, plural in own if plural} | set(counted))
    counts = {text for text, _ in plurals}
    ui = sorted({text for _, text, plural in own if not plural})
    # A count is translated as one, in each form, not as a message as well.
    forms = {gap(form) for pair in plurals for form in pair}
    said = sorted(m for m in set(messages) if m not in forms and m not in counts)
    english = {"interface": ui, "counted": [list(pair) for pair in plurals], "messages": said}
    if filled:
        english["filled"] = {text: filled[text] for text in said if text in filled}
        unknown = sorted({word for words in english["filled"].values() for word in words} - set(said))
        if unknown:
            raise SystemExit("filled into messages and not a message itself: " + ", ".join(unknown))
    wanted = {os.path.join(i18n, "en.json"): json.dumps(english, ensure_ascii=False, indent=1) + "\n"}
    every = set(ui) | set(said) | counts
    there = json.load(open(os.path.join(uses["i18n"], "en.json"), encoding="utf-8")) if uses else {}
    said_there = set(there.get("messages", [])) | {one for one, _ in there.get("counted", [])}
    problems = []
    for code in LANGUAGES:
        path = os.path.join(i18n, code + ".json")
        translations = json.load(open(path, encoding="utf-8")) if os.path.exists(path) else {}
        for text, translated in sorted(translations.items()):
            for form in translated if isinstance(translated, list) else [translated]:
                if gaps_of(text) != gaps_of(form):
                    problems.append(f"{code}: the gaps differ: {text!r} -> {form!r}")
            if isinstance(translated, list) != (text in counts) or (text in counts and len(translated) != LANGUAGES[code][2]):
                problems.append(f"{code}: {text!r} needs {LANGUAGES[code][2] if text in counts else 'one'} form(s)")
        known = json.load(open(os.path.join(uses["i18n"], code + ".json"), encoding="utf-8")) if uses else {}
        missing = sorted(every - set(translations) - set(known))
        # A text that is translated where it is shared is not translated here again, unless the
        # app means something else by it: "Play" is said of a game in one, of a song in another.
        # The app's word is then for its own .slint files and messages, and the shared parts
        # keep theirs. (Nobody notices here that a shared word means something else in the app:
        # its own is added by hand.) What the shared code says itself has one translation: a
        # message is found by its text alone, whoever says it.
        stale = sorted(t for t, words in translations.items() if t not in every or known.get(t) == words or t in said_there)
        if missing or stale:
            problems.append(f"{code}: {len(missing)} not translated, {len(stale)} no longer used")
            problems += [f"    {text!r}" for text in (missing + stale)[:10]]
        # In order of the English, whatever order it was written in: with each new text put
        # at the end, any two changes that added one were in conflict in every language.
        wanted[path] = json.dumps(dict(sorted(translations.items())), ensure_ascii=False, indent=1) + "\n"
        if package:
            wanted[os.path.join(i18n, "po", code, "LC_MESSAGES", package + ".po")] = po_for(code, {**known, **translations}, interface, known, own)
    changed = []
    for path, text in wanted.items():
        if not os.path.exists(path) or open(path, encoding="utf-8").read() != text:
            changed.append(os.path.relpath(path, root))
            if not check:
                os.makedirs(os.path.dirname(path), exist_ok=True)
                open(path, "w", encoding="utf-8").write(text)
    print(f"{len(ui)} interface texts, {len(plurals)} counted, {len(said)} messages")
    for problem in problems:
        print(problem)
    if check and changed:
        problems.append("out of date, run scripts/i18n.py: " + ", ".join(changed))
    # Every problem fails the check, not only files out of date: a translation with
    # a gap missing shows the person a broken sentence.
    if check and problems:
        raise SystemExit(problems[-1] if len(problems) == 1 else f"{len(problems)} problems, listed above")
