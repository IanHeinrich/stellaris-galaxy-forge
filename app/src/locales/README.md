# The app's text

Each folder holds the app's text in one language, named by its language
tag: `en`, `zh-Hans`, `ru`, `es`, `pt-BR`, `de`, `fr`, `pl`, `ja`, `ko`.
English is the source. Every other language translates it.

Names from the game (systems, planets, empires, star classes) are not
here. The app reads them from your Stellaris install, in the language
Stellaris is set to.

## Files

A folder has one file per area of the app, named as the English one is:
`chrome.json` holds the top bar and its menus, and so on. Every key starts
with its area, then says what the text is for: `chrome.file.open` is the
File menu's Open command.

An English line is the text alone:

```json
"chrome.file.open": "Open…"
```

A translated line has the text and the fingerprint of the English it was
translated from:

```json
"chrome.file.open": { "text": "Открыть…", "from": "1f1d592b" }
```

When the English changes, its fingerprint changes too, and
`bash scripts/l10n.sh status` lists the line as stale until it is
translated again. To correct a translation whose English hasn't changed,
change `text` and keep `from` as it is.
`bash scripts/l10n.sh fingerprint <key>` prints the fingerprint of a
key's English.

A folder may hold `_meta.json`. `{ "machineTranslated": true }` marks the
language as translated by machine, and the app's language list says so,
with a link here for corrections.

`TERMS.md` in each folder is that language's word list and style: what the
game calls each thing, how the app addresses the player, and how to word
a line around a name or a count. Follow it in a correction, or change it
and every line that uses the term.

## Placeholders

`{name}` is replaced by a name, a number or another sentence when the app
shows the text. Keep every placeholder the English has, spelled the same,
and move it wherever the sentence needs it.

A number is written the way the language writes numbers, so 1600 shows as
1,600 in English and 1.600 in German. The app passes an id or a year as
text, so it shows as it is: planet #4294967295, the year 2200.

A name goes in as it is written, in the nominative. Write the sentence so
the name stands on its own rather than taking a case ending. In Russian,
"Переименовано: {old} → {new}" works where "Переименовал {old}" would
need `{old}` in the accusative.

A count goes in as it is written too, so write around its case: "Выбрано:
{systems}" reads as "Выбрано: 3 системы" whatever the number. The same
goes for a thing the app names, such as "a planet class" in "empty text
for: {what}".

`ops.delete_question` asks about a deletion in the words that
`ops.deleted`, `ops.with` and `ops.and_lanes` describe it with, so "Deleted
Sol, with 3 colonies" becomes "Delete Sol, with 3 colonies?". Keep what
`ops.with` and `ops.and_lanes` add free of verbs, so it fits both.

Some placeholders are lists, such as `{what}` in "{edit}, with {what}".
The app joins them the way the language does, "a, b и c" in Russian.

## Counts

A text with a count has one form per plural category, chosen by the
number `n`:

```json
"counts.planet": { "one": "{n} planet", "other": "{n} planets" }
```

A translation gives every category its language uses, from `zero`, `one`,
`two`, `few`, `many` and `other`. Russian needs `one`, `few`, `many` and
`other`. Japanese needs only `other`. The
[CLDR plural rules](https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html)
list them for each language, and `bash scripts/l10n.sh status` names any
that are missing.

An English `one` form can leave `{n}` out: "and a dig site". In Russian
`one` also covers 21, 31 and so on, so write `{n}` there. Japanese, Korean
and Chinese have only `other`, so it needs `{n}` as well.

A text that says a place in a row, such as "2nd", has `"type": "ordinal"`,
and its forms are the language's ordinal ones:

```json
"details.spawn.copy_line.moon": {
  "type": "ordinal",
  "one": "{n}st of {bounds} moons like this one",
  "two": "{n}nd of {bounds} moons like this one",
  "few": "{n}rd of {bounds} moons like this one",
  "other": "{n}th of {bounds} moons like this one"
}
```

Keep the `type` and give the forms your language uses for places. German,
Russian, Polish and Japanese need only `other`, and French needs `one` and
`other`. You may also word it without an ordinal, as "number {n} of
{bounds}" would.

## Texts that differ by one noun

Some texts come once for each kind of thing: `…some_games.planet`,
`…some_games.moon`, and so on. The English differs only in the noun. Yours
can change whatever else the noun's gender or case needs.

## Checking a language

From the repository's root:

    bash scripts/l10n.sh status

lists each language's missing keys, stale keys (the English changed),
orphaned keys (the English no longer has them) and broken lines (a
placeholder or plural form that doesn't match). `--check` fails while any
language has missing, stale or broken lines, as the release check does;
`--broken-only` limits it to broken lines, which every pull request checks.
A key missing from a translation shows its English in the app, and so does
a stale line whose placeholders no longer match the English.

`bash scripts/l10n.sh todo <tag>` lists the keys a language is missing or
has gone stale on, with their English. `bash scripts/l10n.sh glossary <tag>`
lists the game's own words for the terms those keys use, and
`bash scripts/l10n.sh apply <tag> <file>` writes a JSON file of keys and
translated texts into the language's files, fingerprints included.
