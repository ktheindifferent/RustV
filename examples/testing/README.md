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

## Test a Rust command

Use the same score rule to check a command written in Rust. In a new
directory, copy [`lib.rv`](lib.rv) and save this as `bonus.rs`. The
command starts at 98 points and reads one unsigned bonus.

```rust
use std::process::ExitCode;

fn main() -> ExitCode {
    let bonus = std::env::args().nth(1).and_then(|s| s.parse::<u64>().ok());
    let Some(bonus) = bonus else {
        eprintln!("invalid bonus");
        return ExitCode::from(2);
    };
    println!("{}", 98_u64.saturating_add(bonus).min(100));
    ExitCode::SUCCESS
}
```

Save the following as `bonus_test.rv`. Each generated input runs the
executable once. The second test checks the error channel and status
separately from a failure to start the program.

```rustv
module round;
use std fs;
use std test;

fn test_rust_bonus() -> result<unit> {
    let program = fs.canonical(path("bonus.exe"))?;
    test.trials(|bonus| {
        let expected = award(98, bonus)?;
        let output = test.run(test.command(program, [int_text(bonus)]))?;
        test.equal(output.code, 0);
        test.equal(output.stdout, f"{expected}\n");
        test.equal(output.stderr, "");
        ok(())
    })
}

fn test_invalid_bonus() -> result<unit> {
    let program = fs.canonical(path("bonus.exe"))?;
    let output = test.run(test.command(program, ["not a number"]))?;
    test.equal(output, test.Output(2, "", "invalid bonus\n"));
    ok(())
}
```

Build the Rust command once, then run the tests from the same directory.
The explicit filename works on Windows, macOS and Linux.

```sh
rustc --edition=2021 bonus.rs -o bonus.exe
rustv test lib.rv bonus_test.rv --seed 7 --cases 8
rustv test lib.rv bonus_test.rv --filter rust_bonus --replay 2
```

Change `min(100)` to `min(99)` and rebuild to see the failure on bonus
2. For an existing Cargo project, build with `cargo build` and point
`fs.canonical` at the executable under `target/debug`. Adapt the input,
expected output and status to its interface.
