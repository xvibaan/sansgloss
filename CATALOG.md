# Tell catalogue (90)

How to confirm each tell: **scan** = the Rust scanner finds it in
source, **render** = judge from pixels, **judgment** = read intent
against the brief. Severity: P0 layperson sees it, P1 designer or
developer sees it, P2 craft gap. A tell is a default nobody chose,
not proof a model made the page. Judge combinations and the stack
(distinct tells per file; 6+ reads as a template), not single hits.
The brief always wins: a look the user asked for is a choice.

## Second-order defaults (the tasteful escape)
- SD1 P1 scan — cream ground + terracotta/clay accent
- SD2 P1 scan — near-black ground + one acid/neon signal
- SD3 P2 render — broadsheet cosplay: hairlines, zero radius, newspaper columns on a non-publication
- SD4 P1 scan — template chrome: tracked all-caps labels (SD4m mono labels/controls, SD4d middle-dot meta, SD4w WORD — fragment)
- SD5 P1 scan — one accented word in the headline
- SD6 P1 scan — decorative 01/02/03 on things that are not a sequence
- SD7 P2 scan — fake window chrome, traffic-light dots
- SD8 P2 scan — emerald as the purple-avoiding accent
- SD9 P1 scan — vendor-named palettes: slate navy, espresso + orange, beige/sand ground

## Typography
- T1 P0 scan — Inter (or system stack) for everything, no pairing
- T2 P1 scan — tasteful-free-font cluster as the only gesture
- T3 P1 scan — serif-italic accent word in a sans headline (reported with SD5)
- T4 P1 scan — Geist untouched on a Next.js site
- T5 P1 scan — all-caps eyebrow over every section (part of SD4)
- T6 P2 render — one family, one weight, flat scale, no hierarchy
- T7 P1 scan — typeface declared in CSS but never loaded

## Colour and gradients
- C1 P0 scan — purple/indigo-to-blue gradient
- C2 P1 scan — indigo/violet primary buttons
- C3 P1 render — dark theme with grey text and purple accent
- C4 P0/P1 render — timid palette, colours evenly spread, no dominant
- C5 P2 scan — coloured glow shadows
- C6 P0 scan — gradient-filled headline text
- C7 P1 judgment — dark mode nobody asked for
- C8 P2 scan — primary and accent within 20 degrees of hue
- C9 P1 scan/render — muted text below WCAG AA (4.5:1)
- C10 P1 scan — one-note palette, everything from one hue family
- C11 P1 scan — decorative orbs, bokeh, glow blobs

## Layout and composition
- L1 P0 scan — pill badge + centred hero + two centred buttons
- L2 P0 scan — three identical icon-topped feature cards
- L3 P1/P2 judgment — bento grid as reflex composition
- L4 P1 scan — round-number stat / social-proof strip
- L5 P2 judgment — numbered 1-2-3 "how it works" filler
- L6 P1 scan — one centred container width for every section
- L7 P1 scan — three pricing tiers with a Most Popular ring
- L8 P1 scan — four-column footer + newsletter + social row
- L9 P1 scan/render — cookie-cutter section order; confirm with the silhouette test
- L10 P2 scan — faint grid or dot pattern behind the hero
- L11 P1 scan — big number as the hero, small label under it
- L12 P2 scan — tilted 3D product mockup

## Components
- K1 P0 scan — untouched shadcn/ui base theme
- K2 P1 scan — same large radius + soft shadow on every surface
- K3 P1 scan — glassmorphism / backdrop-blur by reflex
- K4 P1 scan — coloured left/top border stripe on cards
- K5 P2 scan — sparkle pill badge above the title
- K6 P1 scan — icon in a tinted rounded-square chip
- K7 P1 scan — missing states: hover, focus-visible, disabled, error, loading
- K8 P1 scan — default --radius left untouched
- K9 P1 scan — default dark SaaS card (near-black + white/10 hairline)
- K10 P1 scan — stock effect-library components (spotlight, beams, shimmer, marquee...)
- K11 P2 render — cards inside cards
- K12 P2 render — status-chip soup, badges with no real state
- K13 P2 scan — pulsing status dot
- K14 P2 scan — check marks in tinted circles

## Spacing
- S1 P2 render — uniform padding, no rhythm, flat density (soft signal; never lead with it)

## Motion
- M1 P2 scan — same fade-up-on-scroll on every section
- M2 P2 render — scattered micro-interactions, no motion language
- M3 P2 render — copied dark-hero glow behind a product shot
- M4 P2 scan — bounce / elastic easing
- M5 P2 scan — count-up stat animation
- M6 P1 scan — motion that ignores prefers-reduced-motion
- M7 P2 scan — headline that types itself out
- M8 P2 scan — every card lifts on hover, clickable or not
- M9 P2 scan — auto-scrolling logo strip

## Icons
- I1 — default icon set untouched, one per feature card (see K6)
- I2 P1 scan — emoji as feature bullets or nav icons
- I3 P1 scan — worn glyph set; sparkle as the universal AI badge

## Copy and microcopy
- CP1 P1 scan — vague aspirational headline ("elevate your workflow")
- CP2 P2 scan — beige superlatives (seamless, cutting-edge, world-class)
- CP3 P1 scan — arrow glyphs welded to labels
- CP4 P2 scan — tricolon slogans ("faster, smarter, simpler")
- CP5 P2 judgment — Title Case Everything, uniformly
- CP6 P2 scan — generic button labels (Get started, Learn more, Submit)
- CP7 P2 scan — "Not X. Y." slogans
- CP8 P2 scan — unsourced social-proof claims
- CP9 P2 scan — testimonials signed first name + initial

## Imagery
- IM1 P1 render — stock "diverse team at a laptop"
- IM2 P1 render — glossy AI 3D blobs as hero art
- IM3 P2 render — corporate Memphis blob-people (pre-AI lineage, weak signal)
- IM4 P1 scan — placeholder avatar services and media stand-ins
- IM5 P1 scan — five-star row on every testimonial
- IM6 P1 scan — template placeholder content left in (Acme Inc, lorem ipsum)

## Product UI (admin and app screens)
- A1 P2 scan — templated three-slide onboarding with progress dots
- A2 P2 scan — stock empty state ("No projects yet, create your first")
- A3 P1 scan — vague error copy ("Something went wrong")
- A4 P1 scan — overstuffed dashboard: AI-insights banner, tip of the day, checklist, upgrade prompt
- A5 P1 scan — stock KPI card row with "+20.1% from last month"

## Fingerprints
- F1 P1 scan — generator signature left in the shipped page
- F2 P2 scan — section-label comments that repeat the markup
- F3 P1 scan — framework starter left in (title, favicon, demo code)

## Cross-page consistency
- X1 P0 render — design-system drift: pages of one product that do not
  share tokens, nav, footer or type scale. Fix: one DESIGN.md contract,
  reused verbatim; add a token to the contract before a page uses it;
  the user's own font/colour choices are part of the contract.

## What not to over-flag
- The brief wins, including when it asks for a default look.
- One gradient tied to the brand is not a tell; the unchosen indigo one is.
- Glass, bento and aurora backgrounds are legitimate when content calls
  for them; flag only the reflex.
- A big number is right when the number is the product (wallboard,
  status, price). Keep it with an ignore comment saying why.
- Confident minimal design is a decision, not timidity. Reward restraint.
- Spacing (S1) and corporate Memphis (IM3) are soft signals.

## DESIGN.md contract template (multi-page work)
One file every later page reads first. Tokens in YAML front matter,
reasons in prose. Fill every value from the brief; never copy example
values. Name the refused defaults so later passes cannot slide back.

```md
---
version: alpha
name: <product name>
description: <what it is, for whom, the feeling it should leave>
colors:
  ground: "<hex>"   # dominant surface
  ink: "<hex>"      # body text, AA or better on ground
  muted: "<hex>"    # secondary text, still 4.5:1 or better
  signal: "<hex>"   # one accent, one job
typography:
  display: { fontFamily: <face for this brief>, fontSize: <size>, fontWeight: <weight> }
  body: { fontFamily: <companion or same family>, fontSize: <size>, lineHeight: <leading> }
rounded: { sm: <radius>, md: <radius> }
spacing: { sm: <step>, md: <step>, lg: <step> }
components:
  button-primary: { backgroundColor: "{colors.signal}", textColor: "{colors.ground}", rounded: "{rounded.sm}", padding: <padding> }
---

## Overview
<Subject, audience, and where the look comes from in the product's world.>
## Colors
<Each colour, its job, and its contrast on ground.>
## Typography
<Faces, roles, scale, the one place display type may be loud.>
## Layout
<Grid, alignment, container width by section role, one structural idea.>
## Elevation and depth
<When a surface lifts and when it stays flat.>
## Shapes
<Radius by element role.>
## Components
<Shared nav, footer, buttons, cards, reused verbatim on every page.>
## Do's and don'ts
- Do reuse nav, footer and tokens unchanged.
- Do add a token here before a page uses it.
- Don't change: <the user's own choices>
- Don't use: <the refused defaults for this product>
```

## Credit
Catalogue structure and tell ids were inspired by the MIT-licensed
`avoid-ai-design` skill by ungspirit
(https://github.com/funboy322/avoid-ai-design). Wording here is our own.
