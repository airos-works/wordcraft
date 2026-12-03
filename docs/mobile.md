# Mobile view (air/OS Mobile)

When air/OS Mobile (`MobileShell`) is running, or a 2-in-1 is folded into a
tablet with the shell enabled, WordCraft's document windows switch to a touch
layout built with Mobile Kit (version 3; `apps/wordcraft-haiku/native/mobile-kit/MobileKit.h`
is a copy of air/OS's `headers/os/MobileKit.h` for older sysroots). The
layout takes after Pages on the early, skeuomorphic iPad: brushed-metal bars,
glossy buttons and segments, grouped tables, and the system's action sheets
and toasts. The other Crafts use the same scheme.

The session, commands, dialogs and file panels are the desktop's; only the
drawing changes. Leaving the shell puts the ribbon, ruler, status bar, zoom
and view back exactly as they were.

## Layouts

A window narrower than 18 touch targets (810 pixels at the default font
size, so a 720-pixel phone) gets the phone layout; wider ones the tablet
layout.

| | Tablet | Phone |
| --- | --- | --- |
| Top bar | **Documents**, Undo, Redo, the title (• when unsaved), Format (paintbrush), Insert (+), ⋯ | **Documents**, the title, Undo, Redo, ⋯ |
| Tools | A popover column on the right: Text, Paragraph and Insert as segments | A bottom bar of Text, Paragraph and Insert segments; each opens a bottom sheet with Done |
| Page | Print layout fitted to the window's width | Print layout fitted to the width; **Reflow Text** in ⋯ switches to Web Layout (text wrapped to the window) and back |

- **Text**: paragraph style (an action sheet of the styles), font (recent
  fonts first), size with − and +, Bold/Italic/Underline/Strikethrough
  segments, text colour and highlight (action sheets).
- **Paragraph**: alignment segments, bullets, numbering and outline lists
  (check marks), outdent/indent, line spacing.
- **Insert**: table (sizes in an action sheet), picture (the file panel), page
  break, footnote, comment, link, date and time, equation. On a phone the
  sheet closes after an insert so the result shows.
- **⋯**: New Document, Open…, Save (a "Saved" toast), Save As…, Export PDF…,
  Print…, Find and Replace…, Word Count, Reflow Text (phone), Settings, and
  Close Document in red.
- **Documents** closes the document (asking to save it first) and shows the
  start screen.

### Start screen

Shown when no document is open and for File › Home: a **Documents** bar with
New (+) and Open (folder), recovered documents if any, the templates as
tiles, the recent documents as a grouped table (name and folder), **Open
Other Document…** and **Settings**. With a document open its bar has a back
button named after the document.

Backstage pages (Print, Settings, Save As, Export…) show under a metal bar
with **Done**.

### Touch

- A tap is a click; a finger that moves scrolls the page (the shell sends
  pixel-exact scroll gestures, which the canvas follows); a long press
  selects a word and the shell's edit menu offers Cut, Copy, Paste and
  Select All.
- The keyboard comes up once the page is tapped (a document just opened is
  read first) and goes while a phone's bottom sheet or an action sheet is
  open. The shell makes the window shorter for it, and the caret is scrolled
  into view once the finger has lifted.
- Widgets get touch spacing (`interact_size` and paddings from the touch
  target), dialogs included.

## How it works

- `resources/WordCraft.rdef` declares the support (`MOBV`).
- `native/host.cpp`: `BMobileKit::PrepareWindow` on each document window;
  `B_MOBILE_VIEW_CHANGED` lifts the window's size limits and pushes
  `WC_MOBILE_VIEW`; `wc_host_mobile_metrics` passes `TargetSize()` and the
  current skin's colours; `wc_host_action_sheet` opens an `ActionSheet`
  (answers come back as `WC_SHEET_ANSWER`; the keyboard is put away first and
  the sheet opens once the window has its height back); `wc_host_toast`.
  While mobile the canvas is `B_INPUT_METHOD_AWARE` only while the interface
  has a caret, which is what brings the shell's keyboard up and down; window
  moves, resizes and zooms wait for the desktop.
- `src/shell.rs` turns the events into `WordApp::touch` calls.
- `crates/ui-egui/src/touch.rs` and `touch/` (`metal.rs`: the Mobile Kit
  look in egui; `start.rs`; `editor.rs`) draw the layout. `app/frame.rs`
  hands the window to it when it is on. Kept apart so merges from upstream
  stay easy.

## Testing

In a VM with an air/OS image (see `docs/haiku.md` for the build):

```
$ cp WordCraft ~/config/non-packaged/apps/      # after quitting the installed one
$ /system/apps/MobileShell &                    # or a copy of the shell's build
$ screenmode 720 1280                           # phone; 1280 800 for a tablet
$ hey application/x-vnd.airOS-MobileShell quit  # back to the desktop
```

Open a .docx from the start screen, tap the page and type with the shell's
keyboard, try the Text, Paragraph and Insert groups and ⋯, then quit the
shell with the document open: the desktop window must look as it did.

## Not done

- Pinch to zoom: the shell's touch filter has one finger.
- Selection handles: long-press and drag again to change a selection.
- Desktop dialogs (Save Changes, Find and Replace, Settings pages) keep their
  desktop look, with touch spacing.
- The table, picture and equation tools have no touch-specific editing
  (resize handles are mouse-sized).
