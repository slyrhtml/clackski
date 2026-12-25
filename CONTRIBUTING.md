# Contributing to Clackski

## Reporting a problem

Open an issue with your macOS version, your Mac's chip, the Clackski version and
what you did. Never paste anything you typed that you would not want public.

## Making a change

1. Branch off `main`, one branch per feature.
2. Keep it passing:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

3. Try it: `./scripts/bundle.sh --install`.
4. Open a pull request. Commit messages carry no co-author or other trailers.

## Adding sounds

Only submit recordings you made yourself or whose license clearly allows
redistribution, and say which. Add the credit to `assets/sounds/CREDITS.txt`.

## Ground rule

Clackski never stores or sends what people type. Changes that would are not
accepted.
