# Communication Systems

Independent study notes for Simon Haykin and Michael Moher, *Communication Systems*, fifth edition, International Student Version (Wiley, ISBN 9780470169964, 2009). Follow ten chapters from time and frequency representations through modulation, noise, information and channel coding, plus the mathematical appendix. Explanations, examples, SVG and review questions are original.

- [Chapter index](CHAPTERS.md)
- [Python and Rust example](examples.md)
- [Edition and sources](REFERENCES.md)

Start `python3 -m http.server 8000` in the checkout and open `http://localhost:8000/` for the searchable reader. It loads public rendering libraries. GitHub Pages is not enabled; the Markdown files also work on their own.

## Edition scope

This clearly labeled later edition stands in for the 1978 first edition, whose full section sequence could not be verified. It follows this International Student Version, not an Indian adaptation or a different binding.

## Matched-filter lab

The receiver compares samples from a synthetic cable pulse with one known shape. It can rank four candidate amplitudes from a single projection plus the shape's energy, rather than comparing every sample to every candidate. The lab checks the two decision rules against each other. Neither implementation drives a real channel.

![Received pulse samples and fixed pulse template](diagrams/filter.svg)
