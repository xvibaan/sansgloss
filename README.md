# sansgloss — Rust Scanner That Detects AI-Generated-Looking UI

**Find the patterns that make a website or admin panel look
AI-generated, then rebuild it around a real design decision.**

Ask an AI model for a landing page and you usually get the same page:
a purple gradient, the Inter font, a centered hero, three identical
icon cards, and glass panels everywhere. Ask it to look "less AI" and
you often get the next same page: a cream background with a terracotta
accent, near-black with one neon signal color, all-caps monospace
labels, and features numbered 01 / 02 / 03.

sansgloss catches both sets of defaults. It has two parts:

1. **A Rust command-line scanner** that checks your source code for
   the tells that can be proven from code alone.
2. **An agent skill** ([SKILL.md](SKILL.md)) that an AI coding agent
   can follow to audit a page, plan a direction that comes from the
   product itself, rewrite the interface, and re-scan it.

A finding means "a default nobody chose." It is never proof that a
model made the page. Judge the **stack** — the number of distinct
tells in one file — not a single hit. Six or more distinct tells in
one file reads as a template.

## Status

- **Free listing, traction stage:** sansgloss is currently offered free while it gathers real-world feedback. It is early — useful today, but not yet proven at scale, and no paid tier is being claimed.
- **Licence:** MIT (see `LICENSE`).
- A clean scan is a floor, not a verdict: the scanner reads code, not pixels (see [Limitations](#limitations)).

## What it catches

[CATALOG.md](CATALOG.md) lists **90 tells**, grouped by second-order
defaults, typography, color, layout, components, spacing, motion,
icons, copy, imagery, product UI (onboarding, empty states, errors,
dashboards, KPI rows), build fingerprints, and cross-page drift.

The scanner checks the **73 code-certain tells**: 63 pattern rules
plus 10 color and absence checks (cream with terracotta, near-black
with a neon signal, vendor-named palettes, one-hue palettes, text
contrast below WCAG AA, stock section order, fonts that are declared
but never loaded, missing keyboard focus styles, and motion that
ignores `prefers-reduced-motion`).

Every finding has a severity:

| Severity | Meaning |
|---|---|
| `P0` | Anyone can see it: purple gradient, Inter everywhere, gradient headline text, centered hero over three cards, an untouched component theme. |
| `P1` | A designer or developer can see it: second-order color clusters, glass by reflex, icon chips, vague error copy, an overstuffed dashboard. |
| `P2` | A craft gap: flat spacing, the same fade-up on every section, bounce easing, generic button labels. |

## Install

You need a Rust toolchain (install it from
[rustup.rs](https://rustup.rs) if you do not have one). Then clone
this repository and build:

```bash
git clone https://github.com/xvibaan/sansgloss.git
cd sansgloss
cargo build --release
```

The binary is `target/release/sansgloss`. To install it on your
`PATH` instead:

```bash
cargo install --path .
```

## Usage

```bash
# Scan a frontend folder and an admin folder
sansgloss path/to/frontend path/to/admin

# Scan the current folder (the default when no path is given)
sansgloss

# Machine-readable output for scripts and CI
sansgloss --json path/to/app

# Only report P0 and P1 findings
sansgloss --min=P1 path/to/app

# List every rule the scanner knows
sansgloss --rules

# Also scan example, fixture, and story folders (skipped by default)
sansgloss --include-examples path/to/app
```

You can also run it without installing, from inside this repository:

```bash
cargo run --release -- path/to/frontend path/to/admin
```

The scanner reads HTML, CSS, SCSS, Sass, Less, JavaScript, TypeScript,
JSX/TSX, Vue, Svelte, Astro, MDX, and JSON files. It skips build
output and dependency folders (`node_modules`, `dist`, `build`,
`.next`, `target`, and similar) and, unless `--include-examples` is
given, example and fixture folders.

### Exit codes

| Code | Meaning |
|---|---|
| `0` | No `P0` or `P1` findings. |
| `2` | At least one `P0` or `P1` finding. Use this as a CI gate. |
| `1` | An error, such as a path that does not exist or a bad option. |

### Example output

Scanning the deliberately generic page in
[fixtures/slop.html](fixtures/slop.html):

```text
$ sansgloss fixtures/slop.html
sansgloss scan: 1 file(s), 13 finding(s)
A finding is a default nobody chose, not proof a model made the page.

fixtures/slop.html  (13 distinct tells)  <-- stack of 6+: reads as a template
  P0 T1 line 2: Inter as the only face (1 hit(s))
      why: Inter is the default of nearly every AI tool and component library.
      fix: Choose faces for this product and pair them by role.
  P0 C1 line 3: Purple / indigo gradient (1 hit(s))
      why: The canonical unchosen gradient.
      fix: One dominant colour and one accent with a job, from the subject.
  ...
```

The clean example page passes:

```text
$ sansgloss fixtures/clean.html
sansgloss scan: 1 file(s), 0 finding(s)
A finding is a default nobody chose, not proof a model made the page.

No code-certain tells found. Judge the pixels too: palette weight, rhythm, structure.
```

### Keeping a deliberate choice

If a flagged pattern is a real decision — your brand color really is
indigo, your product really is a pricing page — say so in the code
and the scanner will respect it:

```html
<!-- sansgloss-ignore: SD1 -->
<!-- sansgloss-ignore-file: SD1, SD4 -->
```

`sansgloss-ignore:` applies to its own line and the line below it.
`sansgloss-ignore-file:` applies to the whole file; with no rule ids
after it, the whole file is skipped.

## The skill

[SKILL.md](SKILL.md) is a workflow for AI coding agents that read
`SKILL.md` files. In short: scope the real files, scan them, render
and look at the page, audit every tell with its severity, ground the
new direction in the product's own world (its materials, place, era,
signage, packaging), check the plan against the second-order
defaults, rewrite at the right depth, re-scan, and judge the result
by four tests — justified, coherent, not a second-order default, and
consistent across pages. Multi-page work locks one `DESIGN.md`
contract so pages cannot drift apart. Admin panels get their own
profile: density and tables first, status in words, and empty and
error states that give a next step.

## Limitations

The scanner reads code, not pixels. It cannot judge hierarchy,
spacing rhythm, or whether a layout is the same as every other page;
render the page and look at it for those tells (the catalogue marks
which ones need eyes or judgment).

Some rules are deliberately simple heuristics and can flag a
deliberate choice: any use of Inter (`T1`), a three-column grid
(`L2`), or an import from a popular icon set (`I3`) is reported even
when it was chosen on purpose. That is what the stack count and the
ignore comments are for. Absence checks (missing focus styles,
motion without `prefers-reduced-motion`) look at one file at a time,
so a page whose styles live in a separate stylesheet can be flagged
for something that stylesheet already handles.

A clean scan is necessary, not sufficient.

## Development

```bash
cargo test
./target/release/sansgloss fixtures/slop.html    # flagged, exit 2
./target/release/sansgloss fixtures/clean.html   # clean, exit 0
```

## License and credit

MIT. See [LICENSE](LICENSE).

sansgloss was written from scratch by ViBAAN. The idea and the tell
catalogue were inspired by the MIT-licensed
[avoid-ai-design](https://github.com/funboy322/avoid-ai-design) skill
by ungspirit; no code or text was copied from it.


## More open-source projects by ViBAAN

- [HostCode](https://github.com/xvibaan/hostcode) — native Rust code editor, no Electron, zero telemetry
- [HostNavik](https://github.com/xvibaan/hostnavik) — Rust headless AI browser without Chromium
- [apikhoj](https://github.com/xvibaan/apikhoj) — offline Rust CLI to search public APIs
- [kerfwell](https://github.com/xvibaan/kerfwell) — design-polish skill + Rust UI checker
- [RozgarAI](https://github.com/xvibaan/rozgarai) — self-earning agent experiment, paper mode only
- [HOST AI Hinglish Model](https://github.com/xvibaan/host-ai-hinglish-model) — small offline Hinglish LLM experiment

Built in the open as part of HOST AI. Honest status over hype: if a project is staging, paper-mode, or not production-ready, its README says so.
