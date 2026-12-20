# Matched filter over a toy cable

Four amplitude levels scale one fixed pulse. The receiver scores each candidate using only the dot product with that pulse and the pulse energy. The oracle instead computes each candidate's squared residual for all samples. Expanding the residual shows that the part depending on the candidate is exactly the receiver's score. Ties choose the numerically smaller amplitude.

```sh
python3 examples/pam.py
rustc --edition=2021 -D warnings examples/pam.rs -o /tmp/haykin-pam
/tmp/haykin-pam
```

Each implementation checks all 2,916 level/noise tuples and a zero-projection tie, reporting `pam_fixtures=2916 tie=-1 example=3`. These bounded integers make exact checks possible; the lab is not a bit-error-rate measurement, channel model, or timing recovery implementation. No network or radio is used.
