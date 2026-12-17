# Formats

The full list of available formats can be seen in the CLI passing the `--help` flag.

| Format     | Requires extra tools | Downloads | Used in                                                            |
|------------|----------------------|-----------|--------------------------------------------------------------------|
| `rikaitan` | ❌                   | ✅        | [Rikaitan](https://rikaitan.ajatt.top/)                            |
| `mdict`    | ❌                   | ✅        | [GoldenDict-ng](https://ajatt.top/blog/setting-up-goldendict.html) |
| `stardict` | ❌                   | ❌        | [KOReader](https://ajatt.top/blog/reading-books.html#koreader)     |

The remaining values (`html`, `ir`, `debug-forms`, `skip`) are debugging aids.

To make a dictionary in a certain format:

```console
# Defaults to rikaitan
$ wtr main ja en

# Glossary dictionary in mdict
$ wtr glossary de en --format=mdict

# Ipa dictionary in stardict
$ wtr ipa el el --format=stardict

# Several formats at once (the dump is read once)
$ wtr main ja en --format=rikaitan,mdict
```

---

## `rikaitan` *(default)*

Produces a zip archive importable into rikaitan. Downloads are available [here](download.md).

## `mdict`

Produces a `*.mdx` file and a `*.mdd` file holding the css, that can be imported as is. It is written with [rikaigloss](https://github.com/Ajatt-Tools/rikaigloss), so no external MDict conversion tool is needed. Downloads are available [here](download.md) as a zip with both files: unzip it and import the folder.

## `stardict`

Produces a folder with `*.ifo`, `*.dict` etc. files that can be directly imported.

KOReader dictionary install [guide](https://github.com/koreader/koreader/wiki/Dictionary-support).
