# Third-party licences

The project's own code is under the [MIT licence](LICENSE), as is the part it shares through
[steam-kit](https://github.com/SunkwiBOT/steam-kit), by the same author. The UI in `ui/` is built
into the desktop app and ships the components and assets below, plus rank artwork from the games
it displays ranks for.

## Lucide (icons)

- Icons from the npm package `lucide-react`.
- Copyright (c) 2026 Lucide Icons and Contributors. Licence: ISC. The icons derived from
  Feather are also Copyright (c) 2013-present Cole Bemis, under the MIT licence. Both texts
  and the list of these icons are [below](#isc-and-mit-licences-lucide-and-feather).

## Inter (font)

- The variable font from the npm package `@fontsource-variable/inter`, bundled and
  self-hosted (no remote request).
- Copyright 2016 The Inter Project Authors. Licence: SIL Open Font License 1.1,
  [text below](#sil-open-font-license-11-inter). The font is unmodified.

## shadcn/ui and Radix UI (UI components)

- The buttons, fields, dialogs, menus, tabs and other controls come from steam-kit. They follow the
  components of [shadcn/ui](https://ui.shadcn.com) and are built on the npm package `radix-ui`.
- Copyright (c) 2023 shadcn (shadcn/ui), Copyright (c) 2022 WorkOS (Radix UI). Licence: MIT,
  [text below](#mit-licence).

## Sonner (toasts)

- The toast notifications come from the npm package `sonner`.
- Copyright (c) 2023 Emil Kowalski. Licence: MIT, [text below](#mit-licence).

## React and the libraries of the interface

- `react`, `react-dom` and `scheduler`: Copyright (c) Meta Platforms, Inc. and affiliates. MIT.
- `@tanstack/react-query`: Copyright (c) 2021-present Tanner Linsley. MIT.
- `zustand`: Copyright (c) 2019 Paul Henschel. MIT.
- `tailwind-merge`: Copyright (c) 2021 Dany Castillo. MIT.
- `clsx`: Copyright (c) Luke Edwards. MIT.
- `tw-animate-css`: Copyright (c) 2025 Wombosvideo. MIT.
- `tailwindcss`: Copyright (c) Tailwind Labs, Inc. MIT.
- `class-variance-authority`: Copyright 2022 Joe Bell.
  [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0).

The MIT text is [below](#mit-licence).

## Tiptap and ProseMirror (notes editor)

- The editor of the account notes is built on the npm packages `@tiptap/*`, themselves
  built on the `prosemirror-*` packages.
- Copyright (c) 2025, Tiptap GmbH (Tiptap), Copyright (C) 2015-2017 by Marijn Haverbeke
  and others (ProseMirror). Licence: MIT, [text below](#mit-licence).

## Rank artwork

`ui/public/ranks/cs2/`, `ui/public/ranks/marvel-rivals/` and `ui/public/ranks/overwatch/`
contain rank-tier icons from Counter-Strike 2 (Valve), Marvel Rivals (NetEase Games) and
Overwatch (Blizzard Entertainment / Microsoft), used here only to let the app show an
account's rank for that game. These images, and the game names and marks, are the
property of their respective publishers and are not covered by this project's MIT
licence; they are not original work of this project.

Two of them are the exception: `ui/public/ranks/overwatch/master.png` and `champion.png` were
drawn for this project and are under its MIT licence.

## The author's artwork

The app icon (`ui/public/app-icon.svg`, `ui/public/app-icon.png` and the icons in
`src-tauri/icons/`) is by the author, Sunkwi, and is under the project's MIT licence.

## Libraries

The Rust crates and npm packages compiled into the app are used unmodified. They are under
permissive licences (mostly MIT and Apache-2.0, also ISC, BSD, Zlib, Unicode-3.0 and
similar), except five crates under the
[Mozilla Public License 2.0](https://mozilla.org/MPL/2.0/), whose source code is on
crates.io: [`cssparser`](https://crates.io/crates/cssparser),
[`cssparser-macros`](https://crates.io/crates/cssparser-macros),
[`dtoa-short`](https://crates.io/crates/dtoa-short),
[`option-ext`](https://crates.io/crates/option-ext) and
[`selectors`](https://crates.io/crates/selectors).

Each package ships its own licence text; `cargo metadata` lists the crates of
`Cargo.lock`, and `package-lock.json` gives the licence of each npm package.

## Licence texts

### ISC and MIT licences (Lucide and Feather)

```text
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

---

The following Lucide icons are derived from the Feather project:

airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out

The MIT License (MIT) (for the icons listed above)

Copyright (c) 2013-present Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

### SIL Open Font License 1.1 (Inter)

```text
Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter) Inter-Italic[opsz,wght].ttf: Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

### MIT licence

Of the packages above that name it, each under its own copyright line.

```text
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
