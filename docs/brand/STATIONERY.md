# Stationery and documents

What leaves the building on paper, and what arrives in an inbox. Every artefact
here is a template in `templates/` and a rule in this document. Nothing is drawn
by hand: the templates read the same tokens the interface reads, and the LaTeX
class reads colours generated from `design-tokens/colors.json`.

Two constraints decide most of what follows. Stationery carries one chromatic
element, the 0.35 mm cyan rule, and one warm element, the amber cell inside the
mark; everything else is ink on paper. And no page may be recognised as Omera
before it is read — the system signs a page in the header line and one rule, not
in a field of colour.

---

## 1. Sizes

| Surface | Trim | Bleed | Safe area | Template |
| --- | --- | --- | --- | --- |
| Letter, report | 210 × 297 mm | none | 26 mm margins | `templates/latex/document.tex` |
| Paper, preprint | 210 × 297 mm | none | 19 mm margins, 7 mm gutter | `templates/latex/paper.tex` |
| Slide | 1600 × 900 px | none | 64 / 80 px margins | `templates/slides/index.html` |
| Business card | 85 × 55 mm | 3 mm | 5 mm | `templates/card/index.html` |
| Envelope, DL | 220 × 110 mm | 3 mm | 8 mm | `templates/envelope/index.html` |
| Envelope, C5 | 229 × 162 mm | 3 mm | 8 mm | scale the DL file by 1.47 |
| Envelope, C4 | 324 × 229 mm | 3 mm | 10 mm | scale the DL file by 2.08 |

A4 is the only page size the system prints. A5 exists as a fold of A4, never as
a separate master: two A5 pages imposed on one A4 sheet keep the margins of the
parent.

Bleed is 3 mm on everything trimmed. The two envelope sizes above C5 are
scaled from the DL master rather than redrawn, so the mark keeps its distance
from the trim edge in proportion, not in millimetres.

---

## 2. The A4 grid

| | Report | Paper |
| --- | --- | --- |
| Body size | 11 pt / 1.22 | 10 pt / 1.18 |
| Measure | 158 mm, one column | 82.5 mm, two columns |
| Left, right | 26 mm | 19 mm |
| Top, bottom | 26 mm, 28 mm | 20 mm, 24 mm |
| Header baseline | 17 mm from trim | 13 mm from trim |
| Footer baseline | 15 mm from trim | 13 mm from trim |

The header is one line: `omera` in Inter 600 at 7.5 pt, a 3 mm hairline, the
document name in Inter 400 at 7 pt, and the document ID in JetBrains Mono at
6.5 pt pushed to the right edge. The footer is `Apache-2.0 · omera.app` on the
left and the folio on the right, both in mono at 6.5 pt. No rule closes the
header or the footer: the whitespace does that.

Headings are Inter 600, tight. A report section is 13 pt with its number set in
cyan at 8 pt in the margin; the section rule is 0.4 pt `omruleprint`, full
measure. A paper section is 12 pt with an inline number, because a two-column
page has no margin to spare.

---

## 3. Letterhead

The letterhead is the report template with the date block filled and no
document ID.

- Mark: 8 mm wide, 20 mm from the left trim, 18 mm from the top trim.
- Header line at 32 mm: document name replaced by the correspondent's reference,
  or left empty.
- First paragraph starts 44 mm from the top trim, so the letter can be filed
  without the text colliding with the printed head.
- Signature block: name in Inter 600 at 10 pt, role in Inter 400 at 8 pt, both
  above a 40 mm rule at 0.4 pt. Nothing is set below the rule.

Continuous letterhead is printed on uncoated 100 gsm. A letter longer than two
pages moves to blank stock with the header line only; the mark appears on the
first page and the last, never on the middle pages.

---

## 4. Documents

The report mode of `omera.cls` is the master for anything that is not a letter
and not a paper: specifications, decision records, release notes, contracts.

| Element | Command | Setting |
| --- | --- | --- |
| Kicker | `\omtitle{}` | Inter 600, 7 pt, uppercase, cyan 700, 3.5 mm below |
| Headline | `\omheadline{}` | Inter 600, 26 / 30 pt, tracking −0.02 em |
| Standfirst | `\omstandfirst{}` | Inter 400, 12 / 18 pt, ink 600, closed by a 0.4 pt rule |
| Note | `omnote` | 1.2 pt amber 700 rule at the left, 3 mm gap, body at 10 pt |
| Code | `\omcode{}` | JetBrains Mono 9 pt, no background, no border |
| Label | `\omlabel{}` | Inter 600, 7 pt, uppercase, ink 500 |

Tables are `booktabs` with 0.4 pt rules top and bottom and no vertical lines.
Numbers are right-aligned; every table carries a caption above it, in mono at
7 pt, beginning with its number.

Notes are rare by design: one per document is the budget. A second note means the
body is not carrying its own argument.

---

## 5. Papers

`\documentclass[paper]{omera}` is the preprint mode. It exists so that a paper
posted to arXiv and a specification read in a meeting look like the same
institution without looking like the same document.

- Kicker reads `PREPRINT · <FIELD>`, in cyan 700.
- Title, authors, affiliation and contact stack in a single column across the
  full measure, then the abstract spans both columns under a 0.4 pt rule.
- Sections are numbered inline. Two columns at 82.5 mm with a 7 mm gutter; no
  column rule.
- Figures bleed to the column, never to the page.
- References are `plain`-style, 8 pt, hanging 4 mm.

The sample in `templates/latex/paper.tex` is a real two-page paper with a table
and a reference list; it is the test case, not a mock-up.

---

## 6. Slides

16:9, 1600 × 900 px, five layouts. The file prints to PDF at the same size, so a
slide shown and a slide filed are the same artefact.

| Layout | Headline | Body | Use |
| --- | --- | --- | --- |
| Cover | 68 / 70 pt, −0.035 em | lede 21 / 33 pt | first slide only |
| Section | 68 / 70 pt | kicker only | one per chapter |
| Content | 44 / 48 pt | two columns of four bullets | the argument |
| Data | 44 / 48 pt | three statistics, one table | the evidence |
| Close | 68 / 70 pt | wordmark and one URL | last slide only |

Rules for the deck and for any deck built from it:

- One idea per slide, stated in the headline as a sentence with a full stop.
- Margins are 80 px left and right, 64 px top, 56 px bottom. The header line
  carries the chapter and the slide's role; the folio is the slide number.
- Six bullets maximum, two columns, 16 pt on a 26 pt leading.
- Dark slides open and close the deck and mark chapters. A dark slide in the
  middle of an argument means the argument changed.
- Statistics are mono at 40 pt. Every number on a slide appears in the notes with
  its source or its measurement date.
- No slide carries a logo larger than 26 px high, and no slide carries two.

---

## 7. Business card

85 × 55 mm, 3 mm bleed, 5 mm safe. Offset on 400 gsm uncoated, no laminate, no
spot UV: the card should feel like paper, not like plastic.

Front, graphite 950: the mark alone at 9 mm, top left, 8 mm from the trim; a
14 mm cyan rule and `Local-first · Apache-2.0` at the bottom left, `omera.app` at
the bottom right, both mono at 6.6 pt.

Back, paper 50: the primary lockup at 4.4 mm top left; name in Inter 600 at
12 pt, role in Inter 400 at 7.5 pt, then email, site and GitHub in mono at
6.6 pt. No phone number, no address, no QR code. If a card needs a QR code it is
not a business card, it is a flyer.

---

## 8. Envelope

DL, 220 × 110 mm, 3 mm bleed, 8 mm safe. No window: the address is printed.

- A 1.4 mm graphite band runs along the top edge, full bleed. It is the only
  place an envelope carries colour at scale.
- The primary lockup sits 20 mm from the left trim and 18 mm from the top, at
  7 mm high.
- The return address is three lines of mono at 6.6 pt, 20 mm from the left trim
  and 20 mm from the bottom.
- The recipient block begins 96 mm from the left trim / 93 mm from the top and is
  set in Inter 400 at 10 / 15 pt, opened by a 14 mm cyan rule.
- C5 and C4 scale the master; the band stays 1.4 mm, the type does not grow.

---

## 9. Email

Mail is the one surface the system cannot set. The signature is therefore a
table with inline styles, system fonts, and no image: mail clients strip
stylesheets, block remote fonts and often block images.

| Element | Setting |
| --- | --- |
| Name | 14 px, 600, `#101014` |
| Role | 12 px, 400, `#5F6070` |
| Links | 12 px, `#0E97A9`, no underline |
| Footer line | 11 px, `#5F6070`, `Local-first · Apache-2.0 · no telemetry` |
| Left border | 2 px solid `#0E97A9`, 12 px padding |

The hex values are the palette's print-safe ends, written literally because a
mail client cannot resolve a custom property. Do not substitute a webfont: the
fallback stack is `-apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica,
Arial`.

Plain text is the default for mail sent from the project. Three paragraphs at
most, one link, no signature image. `templates/email/message.txt` is the shape;
`signature.txt` is the fallback where HTML is not available.

---

## 10. Production

| Stock | Use | Weight |
| --- | --- | --- |
| Uncoated white | Letterhead, documents | 100 gsm |
| Uncoated white | Papers, duplex | 120 gsm |
| Uncoated white | Business card | 400 gsm |
| Uncoated white | DL envelope | 100 gsm |

Ink is CMYK. Cyan 700 (`#0C6F7C`) converts acceptably in four-colour; amber 700
(`#8A5F00`) does not, and on an offset run the amber cell is printed as a spot
mixed to the swatch. Digital short runs print both in CMYK and accept the shift,
because the cell is 3 mm wide and the eye reads its position, not its warmth.

Colours in `design-tokens/colors.json` are sRGB. Print values are converted at
the press from that file; they are never typed by hand into an artwork.

Nothing on stationery is laminated, foiled, embossed or varnished. The system
has one material: paper.

---

## 11. Files

| Path | What it is |
| --- | --- |
| `templates/latex/omera.cls` | Document class: report and paper modes |
| `templates/latex/omera-colors.tex` | Generated print roles, eleven colours |
| `templates/latex/document.tex` | Two-page report sample |
| `templates/latex/paper.tex` | Two-page preprint sample |
| `templates/slides/index.html` | Five slide layouts, 16:9 |
| `templates/card/index.html` | Business card, front and back |
| `templates/envelope/index.html` | DL envelope master |
| `templates/email/signature.html` | Mail signature |
| `templates/email/signature.txt` | Plain-text signature |
| `templates/email/message.txt` | Message shape |

Build the two LaTeX samples from `templates/latex/` with `xelatex` run twice;
the class resolves fonts by relative path, so the working directory matters.
Print the HTML templates from Chrome with `--no-pdf-header-footer`; each file
declares its own `@page` size in millimetres.
