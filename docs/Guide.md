# How it works

This document explains the firmware in `src/bin/main.rs`, covering how a servo is driven and why the wing motion looks natural. It is written for readers who are comfortable with Rust and new to embedded work.

- [0. Choosing a servo: 180° vs 360°](#0-choosing-a-servo-180-vs-360)
- [1. The servo protocol](#1-the-servo-protocol)
- [2. Angle → pulse width](#2-angle--pulse-width)
- [3. Generating one frame](#3-generating-one-frame)
- [4. Easing with fixed-point smoothstep](#4-easing-with-fixed-point-smoothstep)
- [5. Holding position](#5-holding-position)
- [6. The main loop](#6-the-main-loop)
- [7. Crate attributes and setup](#7-crate-attributes-and-setup)
- [Calibrating your servo](#calibrating-your-servo)
- [Design trade-offs and next steps](#design-trade-offs-and-next-steps)
- [Troubleshooting](#troubleshooting)

---

## 0. Choosing a servo: 180° vs 360°

Hobby servos come in two types that look identical from the outside and use the same wires and signal, but behave very differently. **This project needs a 180° (positional) servo.**

### 180° servo (positional)

- **Movement:** rotates to a specific angle between 0° and 180° and holds it. It can't spin all the way around.
- **Control:** you command an exact angle. For example, a ~1.5 ms pulse moves it to 90°, the center.
- **How it knows where it is:** a **potentiometer** inside is attached to the output shaft. The servo's control board reads it constantly, compares the measured angle to the angle the pulse asks for, and drives the motor until they match. This is **closed-loop** control, so the servo always knows its exact angle and pushes back if something moves it.
- **Best for:** robotic arms, camera pan/tilt mounts, RC car steering, and flappers or triggers, **like these wings**.

### 360° servo (continuous rotation)

- **Movement:** spins continuously in either direction, like a geared motor, instead of holding an angle.
- **Control:** the same signal now sets **speed and direction**. A neutral pulse (~1.5 ms, or "90" in many libraries) stops it. Shorter or longer pulses spin it one way or the other, faster the further they are from neutral.
- **How it knows where it is:** it doesn't. The potentiometer is removed, bypassed or fixed at its neutral point, so the servo has no position feedback. You can't command an angle, and without an external sensor you can't tell how far it has turned.
- **Best for:** wheels on mobile robots, conveyor belts, winches.

### Side by side

| Feature | 180° servo | 360° (continuous) servo |
|---|---|---|
| Position control | Moves to and holds a specific angle (0°–180°) | Can't hold an angle; spins continuously |
| Meaning of the PWM signal | Target **angle** (e.g. 1.5 ms = 90°) | **Speed and direction** (e.g. 1.5 ms = stop) |
| Internal potentiometer | Active; provides closed-loop angle feedback | Removed, bypassed or fixed at a neutral calibration point |
| Physical stops | Yes; travel limited to ~180° | No; can rotate 360° and beyond |

### Why it matters here

All of this firmware assumes the pulse width means *angle*. `angle_to_us`, the smoothstep easing and `hold` only make sense if the servo moves to the position it's told and stays there. On a 360° servo, the same code would set **speeds** instead: the wings would turn in one direction, speed up and slow down, and never come back to a known position. If your wings spin off instead of flapping, check which type of servo you have. The two types are often sold in identical packaging, and the "SG90 360°" variant is common.

---

## 1. The servo protocol

A hobby servo has three wires: power, ground and signal. The signal is a pulse repeated every **20 ms (50 Hz)**. The servo ignores the frequency and reads the **width of the high pulse**:

```
        ┌──┐                  ┌────┐                ┌──────┐
 0°     │  │__________________│    │  90°  _________│      │  180° ____
        ←─→                   ←───→                 ←─────→
       ~0.5 ms               ~1.45 ms               ~2.45 ms
        ←──────── 20 ms ────────→
```

If the pulses stop, most analog servos go limp and stop holding position. That is why the code keeps sending frames even while the wings are still.

## 2. Angle → pulse width

```rust
fn angle_to_us(angle: u32) -> u32 {
    450 + angle.min(180) * 2000 / 180
}
```

- `450` µs is the pulse for 0°, and `450 + 2000 = 2450` µs is the pulse for 180°.
- `.min(180)` clamps out-of-range input so the servo is never driven past its end stops.
- The multiplication comes before the division to keep integer precision: `45 * 2000 / 180 = 500` exactly, so 45° → **950 µs**.

## 3. Generating one frame

```rust
fn pulse(pin: &mut Output, delay: &Delay, us: u32) {
    pin.set_high();
    delay.delay_micros(us);
    pin.set_low();
    delay.delay_micros(20_000 - us);
}
```

This is **bit-banging**: the CPU toggles the pin and busy-waits for the right amount of time. Each call produces exactly one 20 ms servo frame. Because every frame takes 20 ms, the number of frames doubles as a clock. Calling `pulse` 50 times takes about one second.

## 4. Easing with fixed-point smoothstep

A linear move (equal steps every frame) starts and stops abruptly and looks mechanical. The firmware uses **smoothstep** instead:

$$ e(t) = t^2 (3 - 2t), \quad t \in [0, 1] $$

The curve has zero slope at both ends, so the wing accelerates gently, moves fastest at the midpoint and settles without overshooting.

### Without floats

Many microcontrollers have no FPU, and even on those that do, integer math is smaller and deterministic. The code therefore scales everything by 1000 (**fixed-point**, where `1000` means `1.0`):

```rust
let t = i * 1000 / frames;                      // 0..=1000
let e = t * t / 1000 * (3000 - 2 * t) / 1000;   // smoothstep, 0..=1000
let us = a + (b - a) * e / 1000;                // interpolate pulse width
```

Reading the `e` line piece by piece:

| Expression | Meaning |
|---|---|
| `t * t / 1000` | t², rescaled back to ×1000 |
| `3000 - 2 * t` | (3 − 2t) at ×1000 scale |
| `… / 1000` | rescale the product |

Overflow check: the largest intermediate is `t * t = 1,000,000`, and `(b - a) * e` is at most `2000 * 1000`, both well within `i32`. Signed `i32` is used because `b - a` is negative when the wings close.

### What it produces (0° → 45°, 2000 ms, 100 frames)

| Frame | `t` | `e` | Pulse (µs) |
|---:|---:|---:|---:|
| 0 | 0 | 0 | 450 |
| 10 | 100 | 28 | 464 |
| 25 | 250 | 155 | 527 |
| 50 | 500 | 500 | 700 |
| 75 | 750 | 843 | 871 |
| 90 | 900 | 972 | 936 |
| 100 | 1000 | 1000 | 950 |

The pulse barely changes in the first and last 10% of frames and moves fastest in the middle (up to 8 µs per frame). That shape is the ease-in, ease-out motion.

`frames = (ms / 20).max(1)` guards against division by zero when `ms < 20`. The loop runs `0..=frames`, so it sends `frames + 1` pulses and always ends exactly on the target.

## 5. Holding position

```rust
fn hold(pin: &mut Output, delay: &Delay, angle: u32, ms: u32) {
    let us = angle_to_us(angle);
    for _ in 0..(ms / 20) { pulse(pin, delay, us); }
}
```

This function is a pause that keeps sending pulses, so the servo stays locked at the angle instead of going limp.

## 6. The main loop

```rust
hold(&mut servo, &delay, 0, 1000);   // settle at 0° on boot

loop {
    smooth_move(.., 0, 45, 2000);   hold(.., 45, 1000);
    smooth_move(.., 45, 0, 2000);   hold(.., 0, 1000);
}
```

One full cycle takes about 6 s: open, pause, close, pause. The initial `hold` drives the servo to a known position before the first move, because a servo's position is unknown at power-on.

## 7. Crate attributes and setup

| Item | Why |
|---|---|
| `#![no_std]` | There is no OS or heap, only `core`. |
| `#![no_main]` + `#[main]` | esp-hal provides the entry point. |
| `#![deny(clippy::mem_forget)]` | Prevents leaking esp-hal types that own DMA buffers. |
| `#![deny(clippy::large_stack_frames)]` | Catches stack blowups early; `main` explicitly opts out. |
| `esp_app_desc!()` | Embeds the app descriptor that the ESP-IDF bootloader requires. |
| `#[panic_handler]` | On panic, spin forever. This is minimal and silent (see below). |
| `Output::new(GPIO6, Level::Low, …)` | The signal pin starts low so the servo receives no stray pulse. |

## Calibrating your servo

The 450–2450 µs range suits many SG90-class servos, but individual units vary. If the servo **buzzes or strains** at an end, it is being pushed past its mechanical stop.

1. Replace the loop with `hold(&mut servo, &delay, 0, 3000)` and listen.
2. If it buzzes, raise `450` in steps of 25 until it stops.
3. Repeat at 180° and lower the upper bound (`450 + 2000`).
4. Update `angle_to_us` with the values you found.

## Design trade-offs and next steps

**Why bit-bang?** It is the most transparent way to learn the protocol, with every microsecond visible in the code.

**Costs:**

- **The CPU is 100% busy.** Wi-Fi, sensors or a second servo can't run alongside it in this design.
- **Timing drift.** Each frame is 20 ms plus loop overhead, so moves run slightly long. The effect is invisible here but adds up over time.
- **Jitter.** An interrupt during the high pulse would stretch it and cause a twitch.

**Upgrade path:** the ESP32 **LEDC** peripheral produces PWM in hardware. The `ledc` and `esp_hal_servo` imports at the top of `main.rs` are the starting point. With LEDC, the easing loop only updates the duty cycle every 20 ms, and the pulses stay accurate even while the CPU handles other work. After that, `esp-hal-embassy` would allow async motion running alongside networking.

**Cleanup:** `info`, `warn`, the `ledc` items and `esp_hal_servo` are currently unused. Either wire them up as part of the LEDC migration or remove them to silence warnings. Consider a panic handler that prints the `PanicInfo` via `esp_println` (or use `esp-backtrace`) so failures are visible.

## Troubleshooting

| Symptom | Likely cause / fix |
|---|---|
| Wings spin around instead of flapping | You have a 360° continuous servo; swap it for a 180° one (see [section 0](#0-choosing-a-servo-180-vs-360)) |
| Servo doesn't move | Check the signal wire is on GPIO6 and that the servo and board share a ground |
| Board resets when servo moves | The servo is drawing too much current; use a separate 5 V supply with a common ground |
| Jerky or twitchy motion | Supply noise or an interrupt during a pulse; add a 100–470 µF capacitor across the servo power, or move to LEDC |
| Buzzing at rest | The pulse is outside the servo's range; see [Calibrating your servo](#calibrating-your-servo) |
| No serial output | Wrong port or baud rate; run `espflash monitor` |