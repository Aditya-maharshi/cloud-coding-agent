# buggy-calc

Minimal Python standard-library-only fixture repository for testing the cloud coding agent.

## Running tests

```sh
python -m unittest discover -v
```

One test (`TestCalc.test_average`) intentionally fails due to a bug in `calc.average`.
