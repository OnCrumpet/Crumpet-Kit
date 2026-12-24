# Crumpet Kit

What Crumpet Market and Crumpet Games share. Start with the README. Written the way Crumpet
Market is (see its CONTRIBUTING.md): comments say why, in plain words, and call whoever uses
an app "the person".

## Check before saying something is done

```sh
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
python3 scripts/i18n.py --check
```

If it can be seen or pressed, look at it too: `cargo run -p crumpet-kit-trial`.

## Review before asking for a merge

- A change to code is read by a Claude that did not write it before the maintainer is asked
  to merge: `/code-review high`, which follows `REVIEW.md` as it is on `main`. Where that file
  asks for two reviewers, start one for security and one for the tests, with the file as
  their list, and then a third that tries to prove their findings wrong. Words, pictures and
  translations alone need none.
- Mend what is Important, and have the mend read again: mends have faults of their own.
- **A new test must be seen to fail.** Run it once with the fault put back, and say so.
- The pull request says what the review found and what was left, except a security problem,
  which goes to the maintainer in private. It also lists what you decided without asking:
  what, why, and how to undo it.
- A fault that got past the review sharpens a line of `REVIEW.md`, or adds one.

## What needs the maintainer's word

Pushing, merging, tagging and releasing.
