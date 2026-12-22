# Filters

A filter is one line of words, all of which must match. Type it in the filter bar (`/` in the app) or pass it to `anyherd list --filter`.

```
type:task  -archived
```

This shows the tasks that are not archived.

## Terms

Separate terms with spaces. Each term is `key:value` or `key=value`.

| Term | Matches |
|---|---|
| `key:value` | Contains the value, ignoring case |
| `key=value` | Equals the value, ignoring case |
| `-key:value` | Does not contain the value |

Put a value with spaces in quotes:

```
name:"road map"
```

A word with no key is an error.

## Keys

| Key | Matches | Notes |
|---|---|---|
| `type` | The object's type | Accepts a type's key (exact), its name, or part of its key or name. Use `type=` for an exact match only. Give one type term at most, and it cannot be negated. |
| `name` | The object's name | Ignores case. Objects with no name, such as notes, are not matched by `name:` yet, even though the list shows their first line. |
| `space` | The space's name | Ignores case. In `anyherd list`, it keeps only the objects of spaces whose name matches; every space is still read. In the app, it checks the open space's name only, so it cannot pick a space: use the Spaces pane for that. |
| `archived` | The Bin | `archived` shows the Bin of each space. Cannot be combined with a type term. `-archived` is accepted and changes nothing. |
| `tag` | Not supported yet | The app refuses it with a message. |
| `status` | Not supported yet | The app refuses it with a message. |

## Examples

| Filter | What it shows |
|---|---|
| `type:task` | Objects of a type whose key or name contains "task" |
| `type=task -archived` | Tasks, exact type key, not in the Bin |
| `name:"road map"` | Objects whose name contains "road map" |
| `space:Work` | Objects in a space whose name contains "work" (in `anyherd list`) |
| `archived` | Everything in each space's Bin |

## Known limitations

- **Quotes in Windows PowerShell.** Windows PowerShell 5.1 can split a quoted value before anyherd sees it. `anyherd list --filter 'space:"scratch term"'` then fails with "`term` is not key:value, key=value or a flag". Run the command through `cmd /c`, which passes the quotes through:

  ```
  cmd /c 'anyherd list --filter "space:\"scratch term\""'
  ```

  Or use a value with no space, such as `space:scratch`, which matches any space whose name contains "scratch". PowerShell 7 and other shells are not covered by this note.

## Errors

If the filter cannot be used, the bar stays open and says why. Common cases:

- An unknown key.
- A type term that matches no type, or matches more than one type. Use the type's key (`type=<key>`) to pick one.
- A type term combined with `archived`.
- `tag` or `status`.
