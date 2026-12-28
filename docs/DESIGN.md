# Look and feel

The window is a quiet workbench: rounded panes on a darker canvas, compact rows, and one warm light
that shows where you are. Everything here is in code, in [theme.rs](../src/ui/theme.rs) and
[widgets.rs](../src/ui/widgets.rs). The component gallery (**Help > Component gallery**) shows it
live.

![The gallery of components in the light theme](screenshots/controls-light.png)

## Color has a meaning

| Color | Roles in the palette | Means |
| --- | --- | --- |
| Yellow | `lamp`, `lamp_line`, `lamp_text`, `active` | Where you are, keyboard focus, and what waits for you |
| Blue | `accent`, `info` | What you can do, and what is running |
| Green, orange, red | `success`, `warning`, `error` | How something went |
| Red as a fill | `danger` | An action that destroys something |

- A selected row is never blue, and a button is never yellow.
- Color is never the only sign. An icon, a word or a shape says the same.
- Surfaces rise in steps: `canvas`, `pane`, `raise`, `over`. Only menus, dialogs and toasts cast a
  shadow.
- Code has colors of its own, in `syntax`. They only tell words apart, so nothing outside of the
  editor uses them. What was found has a yellow frame, thicker around the current one.
- There are three themes, and each defines every role. Tests check that text has a contrast of at
  least 4.5:1 and marks 3:1. When you combine two colors in a new way, add the pair to those tests.

## Measures

| | |
| --- | --- |
| Title bar, status line | 46, 30 |
| Between panes | 6 (`GUTTER`) |
| Corners of panes, controls, rows | 10, 7, 6 |
| Buttons and fields | 28 high |
| Rows | 28, or 34 when roomy: `theme::row_height()` |
| Lines of code | 18, 20 or 25: `theme::editor_text()` |
| Text | 19 page, 15 group or dialog, 13 body, 11.5 remarks |
| Smallest window | 680×460 |

Text is set in Instrument Sans: regular for reading, medium for names of controls, semibold for
titles. Code, keys and columns of numbers use JetBrains Mono.

## Components

Use the one that exists before you draw another.

| For | Use |
| --- | --- |
| The main action of a view, at most one | `primary` |
| Any other action | `ui.button` |
| Destroying something for good | `danger` |
| An action with a well-known icon | `icon_button`, or `small_icon` in rows and headers |
| Showing and hiding something | `toggle_button` |
| On or off, at once | `switch` |
| Something to include | `checkbox` |
| Two to four short values | `segmented` |
| More values | `choice` |
| Parts of one thing | `sections` |
| Text | `field`, `text_area`, `search_field`, `password_field` |
| Files, code and anything long | `Editor`, from `crates/editor` |
| A list | `list_row`, with `row_menu` for what can be done with a row |
| The top of a pane | `panel_header` |
| A pane without content | `empty`, with what to do next |

## Layout

- Titles stay at the left and their actions at the right, at every width. Long titles are cut off;
  they never wrap or push the actions away.
- When it gets narrow, words give way before controls do. The sidebar then makes room for the
  details, which were opened on purpose. Everything stays reachable from the menus and the palette.
- Panes resize by the gutter between them. A double click restores the usual size.
- The page is for work. Do not put cards inside of panes, or lines where space is enough.

## Behavior

- Every action has one name, and does the same from the menu, palette, shortcut and button.
- Results appear where they matter least while you work:

  | What | Where | How long |
  | --- | --- | --- |
  | A routine result | Status line | Fades after a few seconds |
  | A warning, or an offer such as Undo | Toast | Ten seconds, longer while you point at it |
  | An error | Toast | Until it is dismissed |

  All of them stay in the log and under the bell.
- Dialogs are for decisions and for losing work. Deleting offers Undo instead of asking.
- One question covers everything that would be lost, and names it: quitting never asks twice.
- Settings take effect and are saved at once.
- Controls move for at most 0.2 seconds, and not at all with **Reduce motion**: take durations from
  `theme::motion()`.

![Messages in the dark theme](screenshots/feedback-dark.png)

## Words

- Name buttons after what they do: Save, Delete, Open the checklist. Never OK or Yes.
- Write like a sentence, with a capital only at the beginning. An ellipsis means that a question
  follows.
- An error says what happened and what to do about it, in words the user knows.

## Keyboard and screen readers

- Everything works without a mouse, and what has the keyboard shows a yellow edge.
- In the editor, Tab indents. Escape first goes back to one caret and then leaves the text, so the
  keyboard is never caught in it.
- What takes the keyboard for a while, such as a dialog or the search, gives it back to the text.
- Every control has a name. For an icon it is the tooltip.
- ⌘ on macOS is Ctrl elsewhere. `widgets::shortcut` writes both.
