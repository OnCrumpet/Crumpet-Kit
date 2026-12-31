"""What scripts/words.py takes for text a person is shown. Run by words.rs beside this,
or by itself: python3 tests/words.py"""
import contextlib, io, json, os, sys, tempfile, unittest
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "scripts"))
import words


def gathered(source, **how):
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "some.rs")
        with open(path, "w", encoding="utf-8") as file:
            file.write(source)
        return words.rust_filled([path], **how) if how else words.rust_strings([path])


class Gathering(unittest.TestCase):
    def test_sentences_that_were_taken_for_code(self):
        for text in (
            "Linked against glibc; this system uses musl",
            "Choose a PIN",
            "GOG's website",
            "it gave no reason",
            "Couldn't check: {}",
            "refills in 1 minute",
            "Added “{}”: {}",
            "Repair needs 150 MB on a /boot of its own.",
        ):
            self.assertEqual(gathered(f'let said = "{text}";'), [text])

    def test_what_is_for_a_machine(self):
        for text in (
            "apt-get -s autoremove",
            "winget uninstall --id {name} --exact",
            "umask 022; $R/bin/sh",
            "torrent:{id}",
            "https://example.org/a page",
            'class=\\"package-header\\" href',
            "unset a;b c",
        ):
            self.assertEqual(gathered(f'let run = "{text}";'), [])
        self.assertEqual(gathered('let kept = "for the log"; // (not shown)'), [])

    def test_one_thing_only_tests_use_does_not_end_the_file(self):
        code = 'impl A {\n    #[cfg(all(test, unix))]\n    fn b() {}\n    fn c() { d("Not signed in"); }\n}'
        self.assertEqual(gathered(code), ["Not signed in"])

    def test_tests_are_not_read(self):
        for mark in ("#[cfg(test)]", "#[cfg(all(test, unix))]"):
            self.assertEqual(gathered(f'let a = "Not signed in";\n{mark}\nmod tests {{ let b = "Some words"; }}'), ["Not signed in"])

    def test_a_gap_says_by_its_name_that_it_takes_a_word_of_ours(self):
        source = 'a = "New version {age}, {}."; b = "{name} is here";'
        self.assertEqual(gathered(source, fills={"age": ["today"]}), {"New version {}, {}.": ["today"]})


def an_app(own_words):
    """An app with a Play of its own beside the shared one, with these translations into
    German: its .po file, and what was said of its words."""
    with tempfile.TemporaryDirectory() as folder:
        def put(name, text):
            path = os.path.join(folder, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as file:
                file.write(text)
            return path

        app = put("app.slint", 'component Game {\n    text: @tr("Play");\n    other: @tr("Stop");\n}\n')
        kit = put("kit.slint", 'component SongButton {\n    text: @tr("Play");\n    other: @tr("Stop");\n}\n')
        put("shared/en.json", json.dumps({"interface": ["Play", "Stop"], "counted": [["{n} viewer", "{n} viewers"]], "messages": ["done"]}))
        put("shared/de.json", json.dumps({"Play": "Abspielen", "Stop": "Halt", "done": "fertig"}))
        put("i18n/de.json", json.dumps(own_words))
        said = io.StringIO()
        with mock.patch.dict(words.LANGUAGES, {"de": words.LANGUAGES["de"]}, clear=True), contextlib.redirect_stdout(said):
            uses = {"slint": [kit], "i18n": os.path.join(folder, "shared")}
            words.gather(folder, os.path.join(folder, "i18n"), [app], ["done"], [], package="app", uses=uses)
        with open(os.path.join(folder, "i18n/po/de/LC_MESSAGES/app.po"), encoding="utf-8") as file:
            return file.read(), said.getvalue()


class Shared(unittest.TestCase):
    def test_an_app_and_what_is_shared_each_keep_their_own_word(self):
        po, said = an_app({"Play": "Spielen"})
        for context, text, translated in (
            ("Game", "Play", "Spielen"),
            ("SongButton", "Play", "Abspielen"),
            # One without a word of the app's own has the shared one in both.
            ("Game", "Stop", "Halt"),
            ("SongButton", "Stop", "Halt"),
        ):
            self.assertIn(f'msgctxt "{context}"\nmsgid "{text}"\nmsgstr "{translated}"\n', po)
        self.assertNotIn("no longer used", said)

    def test_the_same_word_again_and_another_for_what_the_shared_code_says_are_left_over(self):
        for left in ({"Stop": "Halt"}, {"done": "erledigt"}, {"Gone": "Weg"}):
            self.assertIn("1 no longer used", an_app(left)[1], left)


if __name__ == "__main__":
    unittest.main()
