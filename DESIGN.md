---
name: oldowan
description: A cave wall by firelight where knapped stones never swap an edge in secret
colors:
  ground: "#140706"
  deep: "#0b0304"
  ember: "#63200f"
  fire: "#f2b552"
  ink: "#f1e2d0"
  soft: "#c9a68a"
  print: "#8a3a20"
  slab: "#220c08"
  slab-ink: "#fbeee0"
  slab-fire: "#ffd27a"
  slab-ground: "#2a0f08"
  ground-light: "#efc79c"
  deep-light: "#e6b483"
  ember-light: "#ffdfae"
  fire-light: "#7a2208"
  ink-light: "#2a0f08"
  soft-light: "#552113"
  print-light: "#6b2a12"
typography:
  display:
    fontFamily: "Grenze Gotisch, Georgia, serif"
    fontSize: "clamp(3rem, 7vw, 6rem)"
    fontWeight: 700
    lineHeight: 1.05
  headline:
    fontFamily: "Grenze Gotisch, Georgia, serif"
    fontSize: "clamp(2.2rem, 4.5vw, 3.6rem)"
    fontWeight: 700
    lineHeight: 1.05
  title:
    fontFamily: "Grenze Gotisch, Georgia, serif"
    fontSize: "1.8rem"
    fontWeight: 700
    lineHeight: 1.05
  body:
    fontFamily: "Alegreya Sans, system-ui, sans-serif"
    fontSize: "1.2rem"
    fontWeight: 400
    lineHeight: 1.55
  body-lead:
    fontFamily: "Alegreya Sans, system-ui, sans-serif"
    fontSize: "1.4rem"
    fontWeight: 400
    lineHeight: 1.55
  label:
    fontFamily: "Alegreya Sans, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.55
  code:
    fontFamily: "Fira Code, ui-monospace, monospace"
    fontSize: "0.85em"
    fontWeight: 400
    fontFeature: "\"liga\" 0"
rounded:
  slab: "28px 20px 32px 18px"
  button: "22px 18px 24px 16px"
  strap: "14px 9px 16px 8px"
spacing:
  xs: "0.75rem"
  sm: "1rem"
  md: "1.5rem"
  lg: "2.5rem"
  xl: "3rem"
  section: "6rem"
  gutter: "clamp(1.25rem, 4vw, 3.75rem)"
components:
  button:
    textColor: "{colors.ink}"
    rounded: "{rounded.button}"
    padding: "0.35rem 1rem"
  button-hover:
    backgroundColor: "{colors.fire}"
    textColor: "{colors.ground}"
  button-ask:
    textColor: "{colors.fire}"
    rounded: "{rounded.button}"
    padding: "0.55rem 1.4rem"
  slab:
    backgroundColor: "{colors.slab}"
    textColor: "{colors.slab-ink}"
    rounded: "{rounded.slab}"
    padding: "1.1rem 1.4rem"
  highlight:
    backgroundColor: "{colors.slab-fire}"
    textColor: "{colors.slab}"
---

# Design System: oldowan

## Overview

**Creative North Star: "The Satchel of Knapped Stones"**

oldowan lives on the cave wall of La Cueva del NeanderTech, a sibling of the neomen site: dark rock, ember glow, fire accent, sparks rising. Its own signature is stone. Tools are faceted, knapped stones tucked under a stitched hide strap, and a changed version is the same stone with a second notch cut into it.

The system refuses the generic tool landing page. Surfaces are irregular, as if broken by hand. Commands and real CLI output sit on dark slabs that stay dark in both themes. Copy is in the cave's voice and states limits as plainly as guarantees; examples are labelled as examples.

**Key Characteristics:**
- Cave ground, ember light, one fire accent
- Blackletter display over a humanist sans, mono for anything typed
- Uneven corner radii on slabs, buttons and strap
- Knapped stone as the one illustration motif
- Dark and light themes over the same names

## Colors

A warm, single-accent palette of rock and fire. The default theme is dark; `-light` tokens replace their base names under `prefers-color-scheme: light` or `data-theme="light"`.

### Primary
- **Fire** (`fire`): accent for focus ring, link and button hover, sparks, the main action, the verdict line, and the strap stitching. Turns to a burnt red in light.

### Secondary
- **Ember** (`ember`): the radial glow behind the first viewport, the hide strap, the scrollbar thumb.
- **Print** (`print`): the stone body, like a hand print in ochre.

### Neutral
- **Cave Ground** (`ground`): page background.
- **Deep Rock** (`deep`): alternating section bands and the headline's soft text shadow.
- **Ink** (`ink`) and **Soft Ink** (`soft`): text; soft is for ledes, captions, definitions and footer.
- **Slab**, **Slab Ink**, **Slab Fire**, **Slab Ground**: the constant palette of code slabs, unchanged by theme. Inside a slab, fire and ground are remapped to the slab pair so hover and focus keep working.

### Named Rules
**The Slab Stays Dark Rule.** Commands and terminal output sit on the slab in both themes.

**The One Fire Rule.** Fire is the only accent; it marks what to act on or what changed.

## Typography

**Display Font:** Grenze Gotisch (Georgia, serif)
**Body Font:** Alegreya Sans (system-ui, sans-serif)
**Mono Font:** Fira Code (ui-monospace, monospace), ligatures off

A carved blackletter voice for names and headings, a plain readable sans for everything explained, mono for what is typed or printed by the tool.

### Hierarchy
- **Display** (`display`): the one h1, about 9ch wide (12ch and 2.7rem below 560px), balanced, with a soft deep shadow.
- **Headline** (`headline`): section h2.
- **Title** (`title`): h3 and definition terms; the brand wordmark is the same face at 2.2rem, lowercase.
- **Body** (`body`): 1.08rem below 560px. Measure is held between 30rem and 48rem.
- **Body lead** (`body-lead`): hero pitch and lore paragraphs.
- **Label** (`label`): notes, pins and captions under the satchel.
- **Code** (`code`): inline and block commands, hashes and output.

### Named Rules
**The Typed Means Mono Rule.** Commands, tool names, SHAs and output are Fira Code, without ligatures.

## Layout

A centered column of at most 1320px with a fluid gutter. The first viewport is two equal columns: headline and install command left, one large stone and its action right, the satchel row beneath. Sections take 6rem of vertical padding and alternate ground with deep rock. Variations within sections: a two-column split (1 : 1.15), a three-step list whose middle step is indented, a two-column definition grid, and a centered 48rem lore column.

Below 860px all grids become one column and the step indent is removed. Below 560px the brand takes its own line, stones shrink, choice buttons share the width, and the terminal video is replaced by a static text transcript.

## Elevation & Depth

Flat. Depth comes from tonal bands (ground, deep, slab), the ember radial glow, stone facets drawn as translucent white and black planes, and layering the stones over the strap.

### Shadow Vocabulary
- **Stone cast** (`filter: drop-shadow(0 18px 24px rgba(0,0,0,.45))`): the large pinned stone only.
- **Headline glow** (`text-shadow: 0 4px 28px var(--deep)`): h1 only.

### Named Rules
**The Only The Stone Casts Rule.** Slabs, buttons and sections carry no box shadow.

## Shapes

Nothing is machined. Slabs and the video take four unequal corners (`slab`), buttons their own set (`button`), the strap another (`strap`). Sparks are the only circles. Stones are one 100 by 140 faceted polygon reused at several sizes and rotations. Dashed lines are the strap stitching and the outline of an unaccepted revision.

### Named Rules
**The Hand-Broken Edge Rule.** Rounded surfaces use unequal corners, never one radius and never a full pill.

## Components

### Buttons
Quiet until touched: transparent, 1px border in the current color, `button` radius.
- **Hover:** fills with fire, text turns ground. **Active:** drops 1px.
- **Focus:** 3px fire outline, 3px offset (all focusable elements).
- **Ask variant:** bold, 2px border, fire text; the one action on the stone.
- Script-only buttons are hidden without JavaScript.

### Slabs
The container for commands and output. A command slab is inline: mono command plus a Copy button, which reads "Copied" or "Select and copy" for 1.6s. Output blocks wrap or scroll; secondary shell lines dim to 65% opacity, and the line that matters is marked with `highlight`.

### Navigation
Wordmark pushed left, text links with underline on hover, one theme button. It wraps; it does not collapse into a menu.

### Stones and Satchel (signature)
The satchel is a row of small stones at staggered heights over an ember strap with fire stitching, each with a mono tool name and its pin in soft ink. In the exhibit, the pinned stone tilts 8 degrees; the candidate appears beside it with a dashed, breathing outline and the second notch traced in `slab-fire`, while the source preview unrolls top to bottom and waits for keep or accept.

### Motion
Sparks rise and fade on linear loops (6s to 12s). The candidate outline breathes (2.4s). The preview unrolls (0.7s, `cubic-bezier(.16,1,.3,1)`). Reduced motion stops all animation, smooth scrolling and video autoplay.

## Do's and Don'ts

### Do:
- **Do** define any new color for both themes, or keep it constant inside a slab.
- **Do** put commands on a slab with a Copy button.
- **Do** label example tools, hashes and output as examples or keep them in a clearly illustrative block.
- **Do** keep the content readable without JavaScript and without motion.

### Don't:
- **Don't** add a second accent beside fire.
- **Don't** use uniform radii or box shadows on surfaces.
- **Don't** enable code ligatures; hashes and flags must read as typed.
- **Don't** let a candidate revision look accepted: it stays dashed until the user answers.
