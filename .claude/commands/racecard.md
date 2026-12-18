---
description: Muster, then roster Recipe Bottle and Job Jockey heats as two space-padded plain-text blocks
---

Muster the heats and roster the Recipe Bottle and Job Jockey heat families as two plain-text
blocks: the Recipe Bottle family is the heats whose silks begin with the letters r, b, k and a hyphen, and the Job Jockey family those whose silks begin with the letters j, j, k and a hyphen. Reproduces the standing lineup view.

## Step 1: Ensure officium
If no officium is open this session, call `jjx_open` **alone** (never co-batched)
and capture the ☉-id. Otherwise reuse the open one.

## Step 2: Muster
Call `jjx_list` (no status filter — all heats) with the officium and your
verbatim model id.

## Step 3: Partition + sort
- **Recipe Bottle heats**: rows whose silks begin with the letters r, b, k and a hyphen.
- **Job Jockey heats**: rows whose silks begin with the letters j, j, k and a hyphen.
- Drop every other heat (those beginning r, b, w, a hyphen; v, o, k, a hyphen; a, p, c, k, a hyphen; and so on). Do not coerce near-misses;
  if you drop something that looks like it should belong, flag it in one line.
- Sort each block alphabetically by silks (plain string order).

## Step 4: Render
Two fenced plain-text blocks, one headed `Recipe Bottle heats`, one headed `Job Jockey heats`.
Space-padded columns — **no markdown table pipes or border characters.**
Columns, in order: firemark, silks, status, done/total (e.g. `46/57`).

- Always print full firemarks with the ₣ glyph; never abbreviate (display discipline).
- Left-justify firemark and silks; status and progress follow.

Report nothing else beyond the two blocks (plus any one-line exclusion flag from Step 3).
