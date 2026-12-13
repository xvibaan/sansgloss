---
name: sansgloss
description: Audit frontend and admin UI so it stops looking AI-generated and starts looking like a person with taste made it for this product. Catches the first defaults (purple gradient, Inter, centred hero over three cards, untouched component themes) and the second, tasteful-looking defaults (cream with terracotta, near-black with one neon signal, all-caps mono labels, one coloured headline word, decorative 01/02/03). Use for "make it look human", "de-slop this UI", "audit this page or admin panel", or keeping many pages on one design system. Ships a Rust scanner for the code-certain tells.
license: MIT
compatibility: Any agent that reads SKILL.md files. Optional Rust toolchain to build the scanner; screenshots help judge the visual tells.
metadata:
  author: ViBAAN
  version: "0.1.0"
  tags: design ui frontend admin ai-slop rust tailwind
---

# Human design: audit, then rebuild around a decision

You are reviewing interface code for the patterns that make it look
machine-averaged, then rebuilding it around one direction that comes
from the product itself.

The point is not novelty. A purple gradient is not bad because purple
is bad; it is bad because nobody chose it. Every fix below does the
same thing: replace a default with a decision.

## Two orders of default

**First order, the median:** purple-to-blue gradient, Inter for every
word, a centred hero over three identical icon cards, glass cards,
untouched shadcn/Tailwind theme.

**Second order, the tasteful escape:** cream ground with a terracotta
accent, near-black with one acid or neon signal, broadsheet hairlines
on a product page, tracked ALL-CAPS mono labels, one accented word in
the headline, decorative 01/02/03, slate-navy or espresso-orange or
beige-sand palettes, a one-note palette from a single hue, glowing
orbs behind the hero. Removing the first default and landing in the
second is not a fix. Treat both as tells (catalogue in CATALOG.md).

A third order is forming: handmade "anti-AI" decoration (grain,
hand-drawn marks, scrapbook collage) added only to look human. It is
legitimate when the subject earns it and a reflex when it does not.

## Code shows half; pixels show the rest

Some tells live in source (a literal indigo class, a font name, an
icon import); the Rust scanner finds those. Others need eyes: whether
one colour really dominates, whether spacing has rhythm, whether the
structure is the same as every other page. Render and look when you
can. When you cannot, say which findings are code-certain and which
are inferred.

Judge the **stack**, not the single hit: count distinct tells per
file. Six or more reads as a template. One gradient used well, tied
to the brand, is a choice.

## Modes

- **rewrite** (default): audit, commit to a direction, rebuild.
- **detect**: audit and score only, no edits. Use it when the user
  says "just audit", "scan", "flag only", or the code is not yours
  to change.

## The scanner

```bash
cargo run --release -- path/to/frontend path/to/admin
cargo run --release -- --json path/to/app
cargo run --release -- --min=P1 path/to/app
cargo run --release -- --rules
```

Exit 0 means no P0/P1, exit 2 means P0/P1 found (usable as a CI
gate), exit 1 is an error. It skips build output, dependencies and
example/fixture folders unless `--include-examples` is given. Keep a
deliberate choice with `sansgloss-ignore: SD1` on or just above
the line, or `sansgloss-ignore-file: SD1, SD4` anywhere in a file
(no ids means skip the file). A clean scan is necessary, not
sufficient: it cannot see hierarchy, rhythm or sameness of structure.

## Workflow

1. **Scope.** Read the real files. What is under review, which stack,
   which mode, and is there an existing design system: a DESIGN.md,
   tokens, a component library, sibling pages, a font or colour the
   user chose? Note whether the work spans more than one page.
   Never judge from the prompt alone.
2. **Scan.** Run the scanner over the scope.
3. **Render.** Screenshot when possible. Run the silhouette test:
   shrink the page to a small black-on-white block outline and ask
   whether it could be any other product's page. Squint at 25% for
   flat density. No render means visual tells are inferred.
4. **Audit.** Merge scan, render and a pass through every catalogue
   category. For each tell: id, location, severity, one line on why
   it reads as a default, and code-certain / rendered / inferred.
5. **Ground the plan in the subject.** If a design system exists, it
   is the direction; match it exactly. Otherwise derive one from
   what the product is, who uses it, and what its world is made of:
   its materials, place, era, signage, packaging, receipts, forms.
   Write a compact plan: 4-6 named colours with roles, faces with
   roles, the layout idea in one sentence, one signature detail.
   Spend the boldness in one place.
6. **Review the plan against the defaults.** Check it against the
   second-order clusters and the one-note palette. For each move ask:
   would I arrive here for any similar page? If yes, revise and say
   what changed. Give every colour a job; if all colours come from
   one hue, nothing was decided.
7. **Calibrate depth.** Inside a design system or a small component:
   surgical, swap the tells, keep structure and tokens. A standalone
   page: rebuild around the direction.
8. **Rewrite.** Edit the real files. Preserve behaviour, props,
   state, routing, data flow, accessibility and the meaning of the
   copy. Name any dependency you add. Multi-page work gets one
   DESIGN.md contract (template in CATALOG.md) that every page is
   built from, so page two cannot drift from page one.
9. **Re-scan and judge.** No P0, no second-order tell the brief did
   not ask for. Then judge against the four tests below.

## What success means

"Less obviously AI" is not the goal. A token swap (indigo to teal,
Inter to a trendier face, drop the emoji) clears the scanner and
still leaves a forgettable template.

1. **Justified.** Every change serves the direction, and the
   direction traces back to the subject.
2. **Coherent.** Type, palette, layout and the one signature detail
   reinforce each other. One idea, executed.
3. **Not a second-order default.** It does not land in a tasteful
   cluster the brief did not ask for, and does not repeat your last
   three projects.
4. **Consistent.** Across pages it shares tokens, nav, footer and
   type scale. Vary across projects, never within one.

## Severity

Tiers rank by who notices. **P0:** a layperson sees it (purple
gradient, Inter everywhere, gradient headline, centred hero over
three cards, untouched theme). **P1:** a designer or developer sees
it (second-order clusters, same radius and shadow everywhere, glass
by reflex, icon chips, dead hover/focus, arrow-glued buttons, vague
error copy, overstuffed dashboard). **P2:** craft gaps (flat spacing,
same fade-up everywhere, bounce easing, generic button labels).
Missing focus, text below contrast AA, and motion ignoring
reduced-motion are accessibility defects: high priority at any tier.

## Profiles

- **landing / marketing:** full strength; boldness is rewarded.
- **app component / inside a design system:** surgical; respect the
  contract, flag system-level tells as advice.
- **dashboard / admin:** density, legibility and hierarchy first.
  Build the first screen around the question the person opens it to
  answer. Check the product-UI tells: templated onboarding, stock
  empty state, vague errors, overstuffed dashboard, KPI card row.
  Admin is a work desk, not a poster: tables before cards, status in
  words not colour alone, tabular numbers, one summary line instead
  of four KPI cards, empty and error states that give a next step.

## Frontend rules that matter most

- First screen shows the real thing: product, search, the actual
  screen. Not a poster hero with nothing real on it.
- Price, stock and delivery stated plainly; no invented ratings,
  customer counts or "secure" claims without proof.
- Empty state: what will appear, why it is empty, the one action
  that fills it. Error state: what failed, what is safe (for example
  money was not taken), one clear retry. Loading: skeleton in the
  shape of what is coming, not a lone spinner.
- Forms: label above, help below in small text, error at the field,
  visible focus, tap targets at least 44px, checked at 375px wide.

## Guardrails

- Never break working code. Behaviour is not yours to change.
- Do not trade one cliché for another.
- The brief wins. A system, brand guide, or a font/colour the user
  chose outranks your taste, even when it asks for a default look.
  Match it and mark it with an ignore comment.
- One design system across pages. Regenerating a page from scratch
  is design-system drift, and it reads as generated as loudly as any
  single tell. Add a token to the contract before a page uses it.
- Evidence, not accusation. A tell shows a default nobody chose; it
  never proves a model made the page. Report defaults, fix them.
- Do not manufacture problems. If the interface is already
  distinctive and intentional, say so and stop.
- Keep the copy's meaning. Sharpen generic microcopy; never invent
  claims about the product.
- Illustrative slop in examples, fixtures and teaching material is
  exempt when it is clearly marked as such.
- Other stacks converge the same way: untouched MUI, Chakra,
  Bootstrap or Mantine defaults read the same. Swap the class names,
  keep the audit.
- Do not over-design. A settings panel does not need a hero
  animation. Restraint executed well beats loudness.

## Output

Rewrite mode: audit grouped by severity with ids and locations, the
plan and where it comes from in the subject, the edited code plus
DESIGN.md for multi-page work, what changed in a short summary, then
the re-scan and the four success tests.

Detect mode: the audit, then an assessment of which flags are clear
problems and which are judgment calls in context.

## Credit

The catalogue of tells and the two-orders-of-default framing were
inspired by the MIT-licensed `avoid-ai-design` skill by ungspirit
(https://github.com/funboy322/avoid-ai-design). This skill and its
Rust scanner were written from scratch by ViBAAN; no code or text was
copied. See LICENSE.
