# Hardware: printed parts & assembly

This page covers the printed mechanical parts that turn the servo's motion into flapping wings: what each part is, how to print it and how it fits together. The STL files are in [`/models`](../models).

| File | Qty in file | Size (X × Y × Z) | Volume | Approx. weight (PLA, solid) |
|---|---|---|---|---|
| [`rods.stl`](../models/rods.stl) | 2 | 27 × 12 × 18 mm | 1.36 cm³ | ~1.7 g |
| [`gear_11mm_11mm.stl`](../models/gear_11mm_11mm.stl) | 1 | 12 × 12 × 11 mm | ~0.6 cm³ | ~0.8 g |

All dimensions in this document were measured directly from the STL files. Units are millimetres.

<!-- > **Not included yet:** the wings, the base or housing that sits in the pot, and the servo mount. *(TODO: add these STL or SVG files, or link to where they come from.)* -->

---

## `rods.stl`: wing hinge posts

![Render of rods.stl](models/rods.png)

The file contains two identical posts placed 15 mm apart, one for each wing. Each post has three sections:

```
         ┌─┐  ← slotted post: 10 mm tall, D-shaped, ~9.5 mm wide
         │ │     0.25 mm slot that grips the wing edge
   ┌─────┴─┴─┐  ← flange: Ø12 mm, 3 mm thick (bearing shoulder)
   └──┬───┬──┘
      │   │     ← peg: Ø6 mm, 5 mm long (pivot / fits into the gear bore)
      └───┘
```

| Feature | Dimension | Height (Z) |
|---|---|---|
| Peg | Ø 6.0 mm | 0 – 5 mm |
| Flange | Ø 12.0 mm | 5 – 8 mm |
| Post | ~3 × 9.5 mm D-profile, set at the flange edge | 8 – 18 mm |
| Wing slot | **~0.25 mm wide**, ~6 mm deep, open on one side, full post height | 8 – 18 mm |

The two posts are mirror images of each other: the posts sit on opposite edges of their flanges, so the wings face each other when installed.

## `gear_11mm_11mm.stl`: drive gear

![Render of gear_11mm_11mm.stl](images/gear.png)

| Feature | Dimension |
|---|---|
| Teeth | 10 |
| Outside (tip) diameter | 12.0 mm |
| Root diameter | ~7.7 mm |
| Height | 11.0 mm |
| Module (implied) | ~1 (pitch diameter ≈ 10 mm) |
| Upper bore | Ø 6.0 mm, ~6 mm deep, from the top face |
| Lower hub | Stepped socket of ~Ø 4.75–5 mm with a Ø 2 mm center hole, in the bottom ~5 mm |

Despite the file name, the outside diameter measures **12 mm**; the height is 11 mm.
<!-- 
The lower hub is about the size of a micro servo's output spline, and the Ø 2 mm hole fits the servo's horn screw. The Ø 6 mm upper bore matches the Ø 6 mm peg on the rods. *(TODO: confirm how the gear, servo and rods connect in your build. See [Assembly](#assembly).)* -->

---

## Print settings

These are starting points for PLA on a 0.4 mm nozzle FDM printer.

| Setting | Rods | Gear |
|---|---|---|
| Layer height | 0.12 mm | 0.12–0.16 mm |
| Walls / perimeters | 3+ | 3+ |
| Infill | 100% (the parts are tiny) | 100% |
| Supports | Under the flange (see below) | None |
| Orientation | As modeled: peg down | As modeled: flat on its end |
| Brim | Recommended | Optional |

### Things to watch

**1. The 0.25 mm wing slot is narrower than a 0.4 mm nozzle.** On a standard FDM printer the slot is likely to fuse shut or be skipped by the slicer. Options:
- Print the rods on a **resin (SLA/MSLA) printer**, which handles this easily
- Use a **0.2 mm nozzle**
- Widen the slot in CAD to match your wing material, plus ~0.1 mm
- Cut the slot afterwards with a fine saw or blade

**2. The flange overhangs the peg.** Printed peg-down, the 12 mm flange sits 3 mm out from the 6 mm peg over empty air. Either:
- Enable supports (touching the build plate only), or
- Print upside down, with the post on the bed and the flange above it. This has no overhang, but the thin post has a small contact area, so use a brim.

**3. Peg-to-bore fit is zero-clearance.** The Ø 6.0 mm peg and the Ø 6.0 mm gear bore are modeled at exactly the same size. FDM holes usually print undersized, so they won't fit straight off the printer. Options:
- Ream the bore with a 6 mm drill bit, or sand the peg
- Use your slicer's hole/XY compensation
- Change the bore to 6.2–6.3 mm in CAD (best for a clean press fit)

**4. The gear mesh needs repair.** The gear STL is not watertight. It has overlapping internal shells around the hub, while the rods file is clean. Most slicers repair this automatically: PrusaSlicer, Bambu Studio and Orca Studio will show a "repaired errors" notice. Check the sliced preview of the bottom 5 mm to make sure the hub and Ø 2 mm hole came out as intended. If not, repair the file in **Windows 3D Builder** or **Meshmixer**, or re-export it from CAD.

**5. Gear teeth at this size.** A 10-tooth, module-1 gear is near the limit of what FDM prints well. Slow down the outer walls, use a fine layer height and clean any stringing off the teeth so the gear meshes smoothly.

---

## Assembly

<!-- *(TODO: confirm and fill in with photos. The steps below follow how the parts appear to fit together.)* -->

1. **Clean up the parts.** Remove supports, clear the wing slots and test-fit each rod peg in the gear bore.
2. **Mount the gear on the servo.** Press the gear's lower hub onto the servo output spline and secure it with the servo horn screw through the Ø 2 mm hole.
3. **Center the servo before fixing the wings.** Flash the firmware and let it run `hold(.., 0, ..)`, or power on and wait for the first "settle" second. This puts the servo at 0° so the wings start closed.
4. **Fit the rods.** Insert the rod pegs into their pivots or the gear bore. The flange acts as a bearing shoulder.
5. **Attach the wings.** Slide the inner edge of each wing into its post slot. A drop of CA glue holds it permanently.
6. **Check the motion range.** Run the full firmware loop (0° ↔ 45°). The wings should open and close without hitting each other or the pot. If they do, change the angles in `main()` rather than forcing the parts.

## Customizing

- **Different wing material:** change the slot width to the wing thickness plus 0.1 mm.
- **Larger or heavier wings:** thicken the post and consider an MG90S (metal-gear) servo.
- **Mirrored or independent wings:** the rods are already separate parts, so each can be driven by its own servo (see the README roadmap).