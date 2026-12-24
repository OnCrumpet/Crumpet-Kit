"""What scripts/words.py takes for text a person is shown. Run by words.rs beside this,
or by itself: python3 tests/words.py"""
import os, sys, tempfile, unittest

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


if __name__ == "__main__":
    unittest.main()
