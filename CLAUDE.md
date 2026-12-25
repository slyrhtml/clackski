# Notes for anyone (human or AI) working on Clackski

## Commits

**Never push a commit with a co-author or any other trailer.** No
`Co-Authored-By:`, no `Signed-off-by:`, no "Generated with" lines. The commit
message is the subject and, if needed, a plain body. This also applies to pull
request descriptions.

## Branches

- `main` is production. Don't commit features to it directly.
- Each feature gets its own branch off `main`, is tested there, and is then
  merged into `main`. UI work goes on `ui`.
