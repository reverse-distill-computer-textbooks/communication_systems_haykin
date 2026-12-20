"""Integer baseband PAM over a toy cable, with no timing error or intersymbol overlap."""
from itertools import product

PULSE = (1, 2, -1)
LEVELS = (-3, -1, 1, 3)


def detect(received):
    projection = sum(v * p for v, p in zip(received, PULSE))
    energy = sum(p * p for p in PULSE)
    return min(LEVELS, key=lambda a: (a * a * energy - 2 * a * projection, a))


def reference(received):
    return min(LEVELS, key=lambda a: (sum((v-a*p)**2 for v,p in zip(received, PULSE)), a))


def main():
    checks = 0
    for a in LEVELS:
        for noise in product(range(-4, 5), repeat=3):
            y = tuple(a*p+n for p,n in zip(PULSE, noise))
            assert detect(y) == reference(y)
            checks += 1
    assert detect((0,0,0)) == -1
    assert detect((3,5,-2)) == 3
    print(f"pam_fixtures={checks} tie={detect((0,0,0))} example={detect((3,5,-2))}")


if __name__ == "__main__":
    main()
