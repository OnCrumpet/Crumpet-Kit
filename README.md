# Crumpet-Kit

What [Crumpet Market](https://github.com/OnCrumpet/Crumpet-Market) and Crumpet Games
have in common, so that it is written once: how things look, the twelve languages, the
on-screen keyboard's keys, a game controller read as a remote, the quiet sounds, and an app
started once.

It is a library for those two apps and not an app. What finds, installs and starts
things is [Crumpet Fetch](https://github.com/OnCrumpet/Crumpet-Fetch).

| Where | What |
|---|---|
| `ui/` | Colours and sizes (`theme.slint`), buttons, chips, fields and marks (`widgets.slint`), a sign-in on another device (`sign-in.slint`), large cards, prices and the row they stand in (`cards.slint`), games given away (`giveaways.slint`), who streams a game and its videos (`streams.slint`), and what plays sound (`listen.slint`): the bar, tiles and episodes. `kit.slint` lists what an app may use |
| `src/` | The Rust side: languages, keyboard, controller, sounds, lists, one window at a time |
| `i18n/` | The words of what is here, in each language |
| `scripts/` | `i18n.py` checks those; `words.py` is what each app's own script uses |
| `trial/` | The smallest app that uses it, for the tests and to look at |

## Using it in an app

```toml
[dependencies]
crumpet-kit = { git = "https://github.com/OnCrumpet/Crumpet-Kit", tag = "…" }

[build-dependencies]
slint-build = { version = "=1.19.0", features = ["experimental-module-builds"] }
```

```slint
import { Theme, Button } from "@CrumpetKit";
```

The app and the kit must use the same exact version of Slint. An app builds the shared
`.slint` files into itself, so its own `.po` files must hold their translations too:
`scripts/words.py` puts them there.

## Checking a change

```sh
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
python3 scripts/i18n.py --check
cargo run -p crumpet-kit-trial     # to look at the parts
```

A change here reaches the apps through a new tag. Whatever an app needs to say of
itself is given by the app: nothing here knows which one it is in.

## Licence

GPL-3.0-only, as Crumpet Market. The sounds in `src/sounds/` were made for Crumpet from
recordings in the [Versilian Community Sample Library](https://github.com/sgossner/VCSL),
which are CC0.
