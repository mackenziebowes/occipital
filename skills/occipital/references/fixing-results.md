# Reading results and fixing a page

A violation is a prompt to look, not proof the page is bad. The limits are choices nobody has tested on users. Open a screenshot before editing:

```sh
occipital check <target> --widths 390 -o shot.png --overlay
```

Red boxes are violations that have a position. Cyan crosses are the predicted first three looks. Only the first screen is in the picture.

Fix the thing a person would struggle with. If a rule is flagging something that is fine for this page, say so and leave the page alone.

## How text is grouped

The text rules work on **clusters**, not elements. Rendered lines join one cluster when they sit on the same surface (the nearest ancestor with a background, border or shadow, or one that is interactive), overlap horizontally, and are within 1.85 line heights of each other. So a list of ten short rows can be one 54-word cluster, which is what `examples/job-lists/plain` is. Splitting a paragraph into more elements changes nothing.

## Rules

### `cwv-prose-cluster-budget` - a block of over 35 words

Usual cause: a paragraph, or many short rows stacked closely.

Fixes: cut words. Show what needs action and summarise the rest (`examples/job-lists/short` shows the two jobs that need approval and "8 others are fine"). Put detail behind a disclosure when most readers don't need it. Where it really is separate material, give each group a heading and real space.

### `cwv-centered-prose` - a centred block of over 8 words

Fix: left-align it (or align to the start edge), or shorten it to a headline.

### `cwv-control-word-budget` - over 12 words in a button, link or field

Usual cause: a whole card wrapped in a link, or an explanation used as a label. Name the action in a few words and put the explanation beside it. Only text directly inside the control is counted.

### `cwv-viewport-word-budget` - over 250 words on the whole page

Despite the name, this counts everything, including below the fold. It suits app screens and dashboards. Most articles will fail it: don't gut an article to pass. On a screen, remove repetition, move reference material to another view, or show less until asked.

### `cwv-prose-buried-number` - a measurement inside a block of over 6 words

A measurement is a number with one of `mmHg units mmol mEq mcg USD min sec bpm mg kg mL hr px ms g L % $`, a dollar amount, or a ratio such as `3/4` or `3 of 4`. Other units (`GB`, `days`, `minutes`) aren't recognised.

Fix: if the number matters, give it its own place with a short label: a table column, a stat beside its name, a label and value pair. If it doesn't matter, drop it.

### `cwv-missing-tabular-nums` - comparable numbers in proportional digits

Flags text with 2 or more digits that sits beside similar numbers or includes a measurement.

Fix: `font-variant-numeric: tabular-nums` on the numbers or their container. A `font-family` containing "mono" also counts; `font-feature-settings: "tnum"` is not detected yet. It can flag dates or ids in running prose; tabular digits there are harmless, or move the figures out of the sentence.

### `cwv-saccadic-misalignment` - rows that don't line up

Siblings with the same tag, role and child count (two or more children), stacked vertically, must have each child at the same left edge, within 1 px of standard deviation.

Fix: give the rows shared columns (a table, grid or subgrid, or fixed column widths). For right-aligned numbers, make the cells the same width and align the text inside, because the left edge of the element is what's compared.

### `cwv-enclosure-depth` - boxes nested more than 2 deep

`TED=3(3/1)` is 3 overall, 3 from styles, 1 from pixels. From styles, a level is any box smaller than 92% of its parent with a different background, a border (a single divider line counts) or a shadow. From pixels, it is rectangles drawn inside rectangles, including ones inside images.

Fix: group with spacing, alignment and headings. Keep a box where it shows something a reader acts on as a unit. The reported `node_ids` and box come from the style count, so when the pixel number is the high one, look at the screenshot.

### `cwv-saliency-entropy` - attention spread over 0.86

Usual cause: many things with similar contrast across the screen, so nothing leads. It can fail at 390 px and pass at 1440 px.

Fixes: let fewer things be bright, bold or coloured; quiet the rest; show fewer items. Highlighting alone may not be enough: `marked` highlights the two important jobs and still fails at 390.

### `cwv-first-fixation-miss` - predicted first looks miss the target

Fails when none of the top 3 spots is within 16 px of a target, or the very first is on the border of a non-interactive box. Targets are elements marked `data-occipital-target="primary"` or `"cue"`. With nothing marked `primary`, the largest `button` or `role="button"` is added. No target at all means this passes.

Usual causes: the target is below the first screen (it can then never pass), it is pale or small, or a decorative image, bright block or heavy border outshines it. Or the automatic choice picked the wrong button.

Fixes: move the action onto the first screen, give it the strongest contrast, and calm whatever competes. Mark the element that really is the main action, or something that really needs attention.

### `cwv-greeked-collapse` - survival under 0.75

The check greys out text in blocks of over 3 words, blurs the screen and predicts again. A fail means the predicted spots move once words can't be read, so the hierarchy rests on the text itself.

Fix: carry the hierarchy with size, space, position, colour and shape.

## Don't game the checks

These turn a check green without helping anyone. Don't do them, and if a page passes because of one, report it:

- Breaking a paragraph into columns, separate tinted boxes or wide gaps only so it counts as several clusters.
- Adding `data-occipital-target` to whatever already stands out, or to many elements.
- Putting `aria-hidden="true"` on visible text. It isn't counted, and screen readers lose it.
- Moving text into images, canvas, iframes, shadow DOM, or zero-height or `display: contents` wrappers, none of which are read. See [capture-troubleshooting.md](capture-troubleshooting.md).

Bold words and links can split a line into separate clusters today and hide a long block. That is a known gap, so judge the block by eye.

If the limit itself looks wrong for your users, change it openly with evidence: [calibrating.md](calibrating.md).
