## Prelude

- The css used by all `wtr` dictionaries can be found [here](https://github.com/Ajatt-Tools/wiktionary-to-rikaitan/blob/master/assets/styles/styles.css).
- Dictionaries made for non-Rikaitan formats may also contain this simplified Rikaitan-side [css](https://github.com/Ajatt-Tools/wiktionary-to-rikaitan/blob/master/assets/styles/styles_rikaitan.css).
- The original Rikaitan-side css can be found at this [folder](https://github.com/Ajatt-Tools/rikaitan/tree/main/ext/css), with secret css variables like `--text-color` at [material.css](https://github.com/Ajatt-Tools/rikaitan/blob/main/ext/css/material.css). Note that these variables will not work in Anki because Rikaitan does not support their extraction, and adding fallbacks in `styles.css` may interfere with the user theme.
- Rikaitan documentation contains [themes](https://rikaitan.github.io/tools-resources/?h=css#rikaitan-colored-css) and how to set them up.
- The sunset Yomichan has a still mostly valid [guide](https://tatsumoto.neocities.org/yomicss/) on how to customize css.

## Customize css

To add some custom css, follow the instructions from this [issue](https://github.com/Ajatt-Tools/wiktionary-to-rikaitan/issues/244):

1. Open your Rikaitan settings
2. Ensure `Advanced` is enabled at the bottom left
3. Select the `Appearance` section
4. Select the option `Configure custom CSS…`
5. In the `Popup CSS` section, paste the CSS code

---

The first thing to know, if you want the css to only affect a `wtr` dictionary, is to preface every declaration with: 

```css
[data-dictionary="dictionary-name"]
```

For example, this will only show the "Hokkien" pronunciation in `wtr-zh-en-ipa`:

```css
[data-dictionary="wtr-zh-en-ipa"] .pronunciation {
    display: none;
}
[data-dictionary="wtr-zh-en-ipa"] .pronunciation:has(.tag[data-details="Hokkien"]) {
    display: block;
}
```

!!! note "From now on, we will skip this declaration for simplicity."

## Main dictionary

### Sections

```css
/* Hide Grammar + Etymology sections on top */
div[data-sc-content="preamble"] {
  display: none;
}

/* Hide links at the bottom right */
div[data-sc-content="backlink"] {
  display: none;
}
```

### Tags

Here is a basic example on how to handle tags with your custom css.

```css
/* Hide inflections (~book icon, inflection tags) */
.inflection-rule-chains { display: none; }

/* Hide dictionary name (top-level tag) */
[data-category="dictionary"] { display: none; }
/* Hide gender tags (top-level tag) */
[data-category="gender"] { display: none; }

/* Hide inner topic tags (note the -sc-) */
[data-sc-category="topic"] { display: none; }
```

### Examples (Chinese)

Chinese examples usually come in pairs, one in traditional and one in simplified characters.

```css
/* Hide simplified examples (use zh-Hant to hide traditional ones instead) */
div[data-sc-content="extra-info"]:has([lang="zh-Hans"]) {
  display: none;
}
```

!!! warning "Hiding traditional examples"
    Examples that are identical in both scripts (e.g. 警犬) are only given once, marked as
    traditional, so hiding `zh-Hant` also hides them.

## Ipa dictionary

### Tags

This css will only show "Hokkien" and "Bopomofo" pronunciations:

```css
.pronunciation {
    display: none;
}
.pronunciation:has(.tag[data-details="Hokkien"]) {
    display: block;
}
.pronunciation:has(.tag[data-details="Bopomofo"]) {
    display: block;
}
```
