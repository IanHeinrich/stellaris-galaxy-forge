# Known problems

`known-problems.json` turns off an edit that is broken, or warns about it,
without a new release of Galaxy Forge. The app reads it from `main`. Delete
an entry to turn the edit back on.

## When a Stellaris patch comes out

You need only this repository and the patch notes. You don't need Stellaris
or a build.

1. Read the official patch notes, the modding section too. Note the new
   version number.
2. Look up each change in [patch-topics.md](patch-topics.md). It lists the
   edits each topic can break.
3. Add an entry for each edit at risk, with `"harm": "unchecked"` and
   `"game": [">=<new version>"]`:

   ```json
   {
     "ops": ["SetLeaderLevel"],
     "game": [">=4.7"],
     "level": "off",
     "harm": "unchecked",
     "title": "Changing a leader's level"
   }
   ```

   Use `off` where a wrong edit could crash the game or lose something. Use
   `warn` for the rest. If you can't tell which, use `off`.
4. Leave `checked` as it is. It means the edits were tested in the game, and
   nothing has been yet. CI refuses a guess that covers that version.
5. Write the pull request's title and text. For each entry, quote the line of
   the patch notes that led to it.
6. If you are doing this for the maintainer, stop here. Don't commit, push or
   open the pull request. Reply with the whole new `known-problems.json`, the
   title and the text, each ready to copy, and this link:
   <https://github.com/IanHeinrich/stellaris-galaxy-forge/edit/main/compat/known-problems.json>
7. The maintainer pastes the file in there, picks "Create a new branch for
   this commit and start a pull request", and adds the `skip-changelog`
   label. CI checks the file.

The entries reach players once the pull request is merged. Keep the title,
the text and the commit message to the change itself, with no co-author lines
or footers.

Patch notes don't mention changes to the save format. A topic they leave out
can still be broken, so say in the pull request which topics you found and
don't call the rest safe.

## After testing in the game

- If the edit works, delete its entry.
- If it doesn't, change `harm` to what you saw, add the `issue`, and use
  `off` for a crash or a damaged save. Narrow `game` if only some versions
  have the problem.
- When every edit has passed on the new version, raise `checked` to it.
- When a Galaxy Forge release fixes a problem, add `app` with the versions
  before it, such as `["<0.33.0"]`. Players on those versions are told to
  update. Keep the entry, because some players never do.

## The fields

This example is made up:

```json
{
  "format": 1,
  "checked": "4.6.2",
  "problems": [
    {
      "ops": ["DeleteMegastructure"],
      "game": [">=4.6, <4.6.3", ">=4.7"],
      "app": ["<0.33.0"],
      "level": "off",
      "harm": "crash",
      "title": "Deleting a megastructure",
      "issue": 317
    }
  ]
}
```

| Field | What to write | If you leave it out |
|---|---|---|
| `ops` | The edits, by their names in [patch-topics.md](patch-topics.md) | Required |
| `game` | The installed Stellaris versions with the problem | Every version. Required for `unchecked` |
| `save` | The Stellaris versions that wrote the save | Every version |
| `app` | The Galaxy Forge versions with the problem | Every version |
| `content` | A game key the edit must name, such as `gateway_ruined`. `*` stands for any text, as in `gateway_*` | Anything |
| `level` | `off` refuses the edit, and the player can't get past it. `warn` leaves it on | Required |
| `harm` | `crash`: the save can crash. `lost`: the edit can remove things it shouldn't. `wrong`: the edit doesn't work properly in the game. `unchecked`: nobody has tested it yet | Required |
| `title` | The edit in a player's words, in English | Required |
| `issue` | The number of the GitHub issue | Required, except for `unchecked` |

An entry applies when every field in it matches.

- The app can send one edit in several forms. Moving a system is
  `MoveSystem`, or `MoveSystems` with symmetry on. List every form.
  patch-topics.md keeps them together.
- `game`, `save` and `app` each take a list of ranges, and any of them may
  match. A comma inside a range means "and", so `">=4.6, <4.6.3"` is 4.6.0
  to 4.6.2.
- Start a range with `>=`, `<` or `=`, or write `4.6.*`. A bare `4.6.2` is
  refused, because it would match 4.7 too.
- If no installed Stellaris is found, `game` is tested on the version that
  wrote the save. A scenario has no such version, so an entry with `save`
  never applies to one.
- `content` looks at the text the edit carries. Some edits carry only an id,
  such as deleting a megastructure, and `content` never matches those.

The app skips an entry it can't read, and the edit stays on. CI fails on
such an entry. To run the same check on a computer:

    cargo test -p sgf-core --test integration known_problems
