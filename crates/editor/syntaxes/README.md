# Languages

Every `.syntax` file describes one language that the editor colors. They are part of the program, so
nothing has to be installed next to it.

Each line is `key=value`. Lists are separated by spaces, and upper case matters in file names.

| Key | Meaning |
| --- | --- |
| `label` | The name people see. Required. |
| `lexer` | How to read it: `code`, `markdown`, `html`, `makefile`, `dockerfile`, `ignore`, `key_value` or `yaml`. Required. |
| `filenames`, `prefixes`, `extensions` | Which files it is for, tried in this order |
| `keywords` | Words with a color of their own |
| `case_insensitive_keywords` | `true` if they can be written in any case |
| `line_comment` | What begins a comment until the end of the line |
| `block_comment` | `true` for `/* */` |

To add one, write its file, then add it to `Language` and `SOURCES` in
[syntax.rs](../src/text/syntax.rs). The tests there tell when two languages claim the same file. A
language that none of the lexers can read needs a function of its own next to them.

The colors are in the theme of the app, not here.
