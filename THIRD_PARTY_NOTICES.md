# Third-party notices

Hatboo is distributed under the Apache License 2.0 (see `LICENSE`). Its
dependency tree includes third-party crates under their own licenses; the
exact versions are pinned in `Cargo.lock` and each crate ships its license
text.

## Copyleft components

- **ansi_colours** (LGPL-3.0-or-later), pulled in transitively by **bat**
  (terminal syntax highlighting). Source and license text:
  <https://github.com/mina86/ansi_colours>. The full Hatboo source, including
  the build configuration that links it, is available at
  <https://github.com/egosocratico-star/Hatboo>, so the library can be studied,
  modified and relinked. If you need a build with a modified ansi_colours,
  rebuild from source with your replacement in place. Replacing `bat` with a
  permissively licensed highlighter is tracked as a future task.

## Adapted material

- **Hatboo Shell** (<https://github.com/Hatboo-Programming/hatboo-shell>, MIT;
  its skill files declare Apache-2.0). Six skills were adapted into
  `crates/hatboo/src/skills/builtins`: work-unit-commits, chained-pr,
  skill-creator, comment-writer, cognitive-doc-design and tui-design. The shared
  sensitive-path policy in `hatboo::security::sensitive_paths` is adapted from
  its `runtime/sensitive-paths.mjs`.

## Attribution

Hatboo derives from the Goose project (Apache-2.0). See `NOTICE`.
