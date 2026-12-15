## wiktionary to rikaitan (wtr)

[![Build status](https://github.com/Ajatt-Tools/wiktionary-to-rikaitan/workflows/ci/badge.svg)](https://github.com/Ajatt-Tools/wiktionary-to-rikaitan/actions)
[![Crates.io](https://img.shields.io/crates/v/wtr.svg)](https://crates.io/crates/wtr)
[![Chat](https://img.shields.io/badge/chat-join-green.svg)](https://tatsumoto-ren.github.io/blog/join-our-community.html)
[![Patreon](https://img.shields.io/badge/donate-black?logo=monero)](https://ajatt.top/blog/donating-to-tatsumoto.html)

Converts wiktionary data from [kaikki](https://kaikki.org/) ([wiktextract](https://github.com/tatuylonen/wiktextract)) to [rikaitan](https://github.com/Ajatt-Tools/rikaitan)-compatible dictionaries.

Converted dictionaries can be found on the [downloads](https://Ajatt-Tools.github.io/wiktionary-to-rikaitan/download/) page.

## Usage

This example use German (de) to English (en).

```console
$ cargo install wtr
$ wtr main de en
...
✓ Wrote rikaitan dict @ data/dict/de/en/wtr-de-en.zip (20.94 MB)
```

A list of supported languages isos can be found [here](https://Ajatt-Tools.github.io/wiktionary-to-rikaitan/language/).

For more information, see the [documentation](https://Ajatt-Tools.github.io/wiktionary-to-rikaitan).
