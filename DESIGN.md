# Little-Dove design language

The concept carried over from the original website: warm, plain, human.
Nothing here should look like it fell out of a template.

## Palette

| Name   | Value     | Use                                        |
| ------ | --------- | ------------------------------------------ |
| Paper  | `#f7f4ee` | Background                                 |
| Ink    | `#26241f` | Primary text, primary buttons              |
| Ink soft | `#3b3830` | Pressed / secondary emphasis             |
| Muted  | `#85806f` | Labels, hints, quiet text                   |
| Line   | `#ddd7c9` | Hairline rules and borders                 |
| Moss   | `#58603f` | The one accent: the dot, active markers     |
| Rust   | `#8a4231` | Errors only                                |

Incognito inverts the mood: ink-dark ground, paper text, the moss dot
turned muted grey. Same shapes, different light.

## Type

- Display and names: a serif - Iowan Old Style, Palatino, Georgia fallback.
- Everything else: a humanist sans - Avenir Next, Segoe, Helvetica fallback.
- Labels are small, uppercase, letter-spaced (`0.1em`), muted.
- The wordmark is always `Little-Dove` with a moss-colored full stop.
  The dot is the mark: it appears on the logo, as the loading
  indicator, and as the active-tab marker.

## Shape

- No gradients, no shadows, no rounded cards.
- Hairlines (`1px`, Line color) separate things instead of boxes.
- Corners are either square or barely rounded (2-3px max).
- Generous air: things sit far apart rather than close together.
- Buttons are ink rectangles with paper text - quiet, not glossy.

## Voice

Short, lowercase-ish, a little wry. The server said "The dove is awake."
The browser should speak the same way: "nothing here yet", "no tabs",
"signed in nowhere". Never exclamation marks.

## How it maps to the browser

- **Address line**: not a pill - a single underlined line across the
  top, serif text while idle, the dot at its left glowing moss while a
  page loads.
- **Tabs**: a thin row of small serif page names separated by
  hairlines; the active tab carries the moss dot. No chunky tab cards.
- **Menu**: a plain list that slides from the bottom sheet - History,
  Bookmarks, New tab, New incognito tab, Find in page, Settings - each
  row a hairline apart.
- **New tab page**: the wordmark, one quiet line, and the address bar
  focused. Nothing else.
- **Incognito**: dark ground, a small "incognito" label in the top
  corner, and the dot turned grey. No purple mask icon.
- **Loading**: the dot breathes (fades in and out) instead of a
  spinner.
