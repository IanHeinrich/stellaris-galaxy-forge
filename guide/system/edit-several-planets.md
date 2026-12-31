---
title: Edit several planets at once
description: Select several planets in the system view and change their size, class, ring, deposits, modifiers and flags together.
aliases: [bulk edit, multiple planets, multi select, shift click, ctrl click, many planets]
---
# Edit several planets at once <Badge type="tip" text="Save" />

In a Stellaris 4.x save, select planets in the
[system view](system-view.md) with <kbd>Ctrl</kbd>- or
<kbd>Shift</kbd>-click. The Inspector lists them. Below the list, the
[planet page's](planet-pages.md) fields change all of them at once.

<Annotated :marks="[
  { n: 1, box: [8, 82, 322, 88], label: 'The selected planets' },
  { n: 2, box: [8, 180, 322, 96], label: 'Cut or copy them all' },
  { n: 3, box: [8, 286, 322, 170], label: 'Fields that change every selected planet' },
  { n: 4, box: [8, 465, 322, 398], label: 'Deposits, with Add to the other and Remove from' }
]">

![The Inspector with 3 planets selected, showing their shared Size, Class and Ring fields and the deposits they have](../images/system/edit-several-planets.png)

</Annotated>

## Change their size, class or ring

- Size shows the size they share, or their range in grey. Type a size
  and press <kbd>Enter</kbd> to give it to every selected body. The star
  takes it too.
- Class lists only the classes every selected planet can take. Colonies
  and moons have fewer classes to pick from. A warning under the field
  names the planets that make the list shorter.
- Ring is ticked when every planet has a ring and partly ticked when some
  do. Click it to give a ring to the rest, and again to take every ring
  away. Stars, asteroids, ring world sections and moons without a ring
  are left out.

## Change their deposits and modifiers

The Deposits and blockers section and the Modifiers section list one row
for each type any selected planet has, and say which planets have it. Add
to the other N gives it to the planets without it. Remove from N removes
one from each planet that has it. Add deposit or blocker and Add modifier
work as on a planet's page, for every selected planet. A star takes
deposits but not modifiers.

## Change their flags

Flags lists one row for each flag any selected planet has, and says how
many have it. "Add to the other N", "Remove from N" and "Add flag…" work
as for deposits. See
[Several systems or planets](../edit/flags.md#several-systems-or-planets).

## Skipped bodies and undo

A line under each field names the bodies it leaves out. Hover over it
to see why.

Each change is one edit, so one undo puts every planet back. A line
under the section says what the last change did and which planets it
skipped.
