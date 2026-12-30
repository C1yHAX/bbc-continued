"""Makes the sounds of the chainsaw: python tools/make-chainsaw-sounds.py [folder]"""

import math
import pathlib
import random
import struct
import sys
import wave

RATE = 48_000
ASSETS = pathlib.Path(__file__).resolve().parent.parent / "mods" / "chainsaw" / "assets"
# Frequency, sharpness and strength of the tones in the muffler.
MUFFLER = [
    (92, 1.6, 0.9),
    (205, 2.0, 0.8),
    (430, 2.0, 0.7),
    (880, 1.8, 0.8),
    (1500, 1.5, 1.0),
    (2500, 1.4, 0.9),
    (5200, 1.2, 0.75),
    (7800, 1.3, 0.45),
]


def resonator(frequency, sharpness, signal, passes):
    turn = math.tau * frequency / RATE
    alpha = math.sin(turn) / (2 * sharpness)
    b, a1, a2 = alpha / (1 + alpha), -2 * math.cos(turn) / (1 + alpha), (1 - alpha) / (1 + alpha)
    x1 = x2 = y1 = y2 = 0.0
    out = []
    for _ in range(passes):
        out = []
        for x in signal:
            y = b * (x - x2) - a1 * y1 - a2 * y2
            x2, x1, y2, y1 = x1, x, y1, y
            out.append(y)
    return out


def exhaust(length, firings, chain, dice, loop):
    """`firings` lists time and force of every combustion, `chain` gives the noise of the chain at a time."""
    signal = [chain(at / RATE) * dice.uniform(-1, 1) for at in range(length)]
    for time, force in firings:
        start = int(time * RATE)
        for step in range(int(0.012 * RATE)):
            at = start + step
            if at >= length and not loop:
                break
            age = step / RATE
            push = math.exp(-age / 0.0007) - math.exp(-age / 0.00008)
            crackle = (math.exp(-age / 0.0009) + 0.12 * math.exp(-age / 0.004)) * dice.uniform(-1, 1)
            signal[at % length] += force * (3.0 * push + 2.4 * crackle)
    tones = [(resonator(frequency, sharpness, signal, 2 if loop else 1), gain) for frequency, sharpness, gain in MUFFLER]
    mixed = [sum(tone[at] * gain for tone, gain in tones) for at in range(length)]
    return damped(damped(mixed, loop), loop)


def damped(signal, loop):
    """Takes the highest tones away."""
    weight, level = 1 - math.exp(-math.tau * 7500 / RATE), signal[-1] if loop else 0.0
    out = []
    for sample in signal:
        level += weight * (sample - level)
        out.append(level)
    return out


def loudness(samples):
    return math.sqrt(sum(sample * sample for sample in samples) / len(samples))


def save(folder, name, samples, target, drive):
    level = drive / loudness(samples)
    samples = [math.tanh(sample * level) for sample in samples]
    level = target / loudness(samples)
    data = [max(-32000, min(32000, round(sample * level))) for sample in samples]
    with wave.open(str(folder / name), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes(struct.pack(f"<{len(data)}h", *data))


def turning(count, speed, force, dice, shake):
    """The combustions of a running engine that never turns quite evenly."""
    drift = lambda turn: math.sin(math.tau * 3 * turn / count) + 0.4 * math.sin(math.tau * 7 * turn / count + 1)
    return [((turn + 0.5 + dice.uniform(-shake, shake) + 0.0009 * count * drift(turn)) / speed, force(turn)) for turn in range(count)]


def idle(dice):
    speed, count = 45, 108
    force = lambda turn: (1.0 if turn % 2 == 0 else 0.42) * dice.uniform(0.7, 1.15) * (0.35 if dice.random() < 0.07 else 1)
    return exhaust(count * RATE // speed, turning(count, speed, force, dice, 0.05), lambda _: 0.035, dice, True)


def full_throttle(dice):
    speed, count = 180, 384
    force = lambda turn: (0.62 if turn % 5 == 0 else 1.0) * dice.uniform(0.82, 1.08)
    chain = lambda time: 0.30 + 0.16 * math.sin(math.tau * 7 * speed * time)
    return exhaust(count * RATE // speed, turning(count, speed, force, dice, 0.03), chain, dice, True)


def pull(dice):
    length, firings, time = int(1.38 * RATE), [(0.012, 0.30), (0.046, 0.42), (0.078, 0.6)], 0.105
    while time < length / RATE:
        speed = 45 + 118 * min(1, (time - 0.09) / 0.05) * math.exp(-max(0, time - 0.15) / 0.36)
        force = (0.75 + 0.45 * math.exp(-max(0, time - 0.13) / 0.30)) * dice.uniform(0.75, 1.1)
        firings.append((time, force))
        time += dice.uniform(0.95, 1.05) / speed
    cord = lambda time: 0.55 * math.exp(-((time - 0.06) / 0.045) ** 2) * (1 if (time * 190) % 1 < 0.35 else 0.3) + 0.04
    samples = exhaust(length, firings, cord, dice, False)
    fade = int(0.06 * RATE)
    return [sample * min(1, (length - at) / fade, at / 96) for at, sample in enumerate(samples)]


if __name__ == "__main__":
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ASSETS
    save(folder, "idle.wav", idle(random.Random(45)), 2400, 0.2)
    save(folder, "rev.wav", full_throttle(random.Random(180)), 4600, 0.3)
    save(folder, "start.wav", pull(random.Random(1)), 5100, 0.28)
