# Test a game's score route

Run these commands from a RustV checkout or an SDK directory containing
`examples/testing`. Put the matching `rustv` on your path first.

```sh
rustv test examples/testing
rustv test examples/testing --filter every_score --seed 7 --cases 256
rustv test examples/testing --filter every_score --replay 18446744073709551615
rustv test examples/testing --coverage-by-test --min-coverage 100 --min-branch-coverage 85
```

The [library](lib.rv) awards a bonus without letting the score exceed
100. The [tests](score_test.rv) call the scoring rule and a POST route
directly. No server, database or Python is needed.

| Test | What would break it |
| --- | --- |
| `test_limits` | Accepting an invalid score, overflowing or getting a named example wrong |
| `test_every_score` | Disagreeing with a separate calculation at any starting score from 0 through 100 for a selected bonus |
| `test_round` | Crossing the cap during a turn or finishing with the wrong score |
| `test_submit` | Loading the wrong player, decoding the name incorrectly or missing a write |
| `test_rejected_requests` | Touching storage on an invalid route, saving after a failed read or ignoring a write error |

## Reproduce a mistake

In a copy, change `return ok(100);` in `award` to `return ok(99);`.
Run the second command above. The first failing bonus is 0, at a
starting score of 100. Run `rustv test examples/testing --filter every_score --replay 0`
to inspect that bonus alone. Restore `return ok(100);` and repeat.

## Read the coverage

The last command requires all measured lines and at least 85 percent
of branch outcomes. The example exercises 16 of 18 outcomes.
The two unreached paths would require an invalid hard-coded route or a
successful match missing its declared `name` parameter. Review those
assumptions when changing the route. A passing threshold alone cannot
tell you whether the test checked the right score.

Use `--report scores.json` to save case results in a new file. To get
a searchable page and JUnit XML as well, run this from the checkout or
SDK root with `rustv` on your path.

```sh
rustv run tools/test_lab -- --project scores --driver rustv examples/testing
```

Open `scores/index.html`. Choose a fresh directory for each run.
