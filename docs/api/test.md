# Check a RustV program

Import `std test` in the file that checks your code. Put a function such as `test_score` in `score_test.rv` and [run the suite](../toolchain.md#run-tests-and-benchmarks) with `rustv test`. The full and standalone SDKs can run a project or individual source files without Python. In the playground, choose [**Run tests**](../playground.md#run-project-tests) to run each `test_` function separately, or **Run** to start at `main`.

Assertions stop the current case. Helpers that return `result` need `?` or an explicit check. A passing test only covers the inputs and behavior you actually checked. Include rejected inputs, limits, failures and intermediate states.

For a complete project, run `rustv test examples/testing` with the [score route](../../examples/testing/lib.rv) and its [five tests](../../examples/testing/score_test.rv). The [walkthrough](../../examples/testing/README.md) shows how to reproduce a mistake with a single input and interpret the coverage report.

## Check a score and a timer

Change the expected score from 15 to 20 and run again. The first failing assertion stops this example. Both `rustv test` and **Run tests** show the file, line and column of the failed assertion. Other test functions still run.

```rustv playground
use std test;

fn test_score() {
    let scores = [5, 10];
    test.equal(scores[0] + scores[1], 15);
    test.not_equal(scores[0], scores[1]);
    test.expect(list_len(scores) == 2, "two deliveries");
    test.between(scores[1], 0, 10);
    test.close(0.1 + 0.2, 0.3, 0.0001);
    test.close64(1.0f64 / 3.0f64, 0.333333f64, 0.000001f64);
    test.near(99.5, 100.0, 0.001, 0.01);
    test.near64(0.0001f64, 0.0f64, 0.001f64, 0.01f64);
}

fn main() {
    test_score();
    print("Score and timer passed");
}
```

```text
Score and timer passed
```

### `test.equal`

Require two values of the same type to be equal. Works with equality-comparable values, including lists.

### `test.not_equal`

Require two comparable values of the same type to differ.

### `test.expect`

Require a true condition. If the condition is false, stop the case with the supplied message.

### `test.between`

Check that an ordered value lies between two inclusive endpoints. A reversed interval fails the test.

### `test.close`

Check two `f32` values using an inclusive absolute tolerance. Use a finite, nonnegative tolerance.

### `test.close64`

Check two `f64` values using the same absolute tolerance rule.

### `test.near`

Compare finite `f32` values with an absolute tolerance and a relative tolerance. Pass when the absolute difference is within the first tolerance or the difference divided by the larger magnitude is within the second. For example, `0.01` allows a one percent relative difference. Both tolerances must be finite and nonnegative.

### `test.near64`

Apply the same rule at `f64` precision. An absolute tolerance is useful near zero. Equal finite values always pass with valid tolerances.

## Check a web route

Pass a small fake delivery function to the handler. Test the decoded name and recorded requests without opening a socket. A separate check covers an absent parameter.

```rustv playground
use std test;
use std webapp;

fn deliver(text path, mut fn(text) -> result<int> send) -> result<int> {
    let routes = webapp.router([webapp.Route("send", "POST", "/mail/:name")])?;
    let hit = webapp.dispatch(routes, "POST", path)?;
    test.succeeds(webapp.parameter(hit, "name"));
    test.fails(webapp.parameter(hit, "token"), "missing route parameter token");
    send(webapp.parameter(hit, "name")?)
}

fn test_mail() -> result<unit> {
    let mut sent = list<text>();
    let status = deliver("/mail/Sam%20Lee", |recipient| {
        push(sent, recipient);
        ok(202)
    })?;
    test.equal(status, 202);
    test.present(list_get(sent, 0));
    test.absent(list_get(sent, 1));
    test.contains(sent[0], "Sam Lee");
    test.excludes(sent[0], "%20");
    test.calls(sent, ["Sam Lee"])
}

fn main() -> result<unit> {
    test_mail()?;
    print("mail passed");
    ok(())
}
```

```text
mail passed
```

### `test.contains`

Require a nonempty, case-sensitive text fragment in the actual value.

### `test.excludes`

Reject a forbidden text fragment. An empty fragment is a test error.

### `test.present`

Require `some` without comparing the contained value.

### `test.absent`

Require `none` for an option of any type.

### `test.succeeds`

Require an `ok` result. On failure the assertion includes the returned reason. Use `?` when you also need the successful value.

### `test.fails`

Require an error containing a nonempty, case-sensitive fragment. A successful operation or an unrelated error fails the assertion. Use `test.equal` on the result to check an exact error. A panic still stops the case.

### `test.calls`

Compare recorded calls with an expected list, including arguments, order and count. Return the first mismatch using a zero-based call index. An empty expected list checks that no calls occurred.

## Check every move in a game

A player can spend or regain energy. Returning to a valid score at the end of a turn could hide a move that exceeded the maximum. Check the starting state and each move without rendering a frame.

```rustv playground
use std test;

fn move(int energy, text action) -> result<int> {
    if action == "rest" { return ok(energy + 1); }
    if action == "jump" && energy > 0 { return ok(energy - 1); }
    err("illegal move")
}

fn valid(int energy) -> result<unit> {
    if energy > 3 { return err("too much energy"); }
    ok(())
}

fn test_moves() -> result<unit> {
    let final = test.steps(2, ["rest", "jump", "jump"], move, valid)?;
    test.equal(final, 1);
    test.fails(test.steps(3, ["rest", "jump"], move, valid), "after step 0: too much energy");
    test.fails(test.steps(0, ["jump"], move, valid), "step 0: illegal move");
    ok(())
}

fn main() -> result<unit> {
    test_moves()?;
    print("moves passed");
    ok(())
}
```

```text
moves passed
```

### `test.steps`

Apply a nonempty list of actions in order and return the final state. The transition callback takes the state and action. The invariant callback checks the initial state and every new state. An error names the initial state or the zero-based step and distinguishes a rejected move from an invalid result.

## Read a fixture

The example includes the five bytes `hello` without a newline in
`tests/fixtures/greeting.txt`. The native runner looks in the project
directory. The playground reads attached files under the same name.

```rustv playground assets=test-a-sign
use std bytes;
use std test;

fn test_greeting() -> result<unit> {
    let greeting = test.fixture("greeting.txt")?;
    test.equal(greeting, "hello");
    let raw = test.fixture_bytes("greeting.txt")?;
    test.equal(bytes.len(raw), 5);
    test.snapshot("greeting.txt", "hello")?;
    test.snapshot_bytes("greeting.txt", b"hello")?;
    test.fails(test.snapshot("greeting.txt", "hello\n"), "mismatch at byte 5");
    return ok(());
}

fn main() -> result<unit> {
    return test_greeting();
}
```

### `test.fixture`

Read a UTF-8 text file under `tests/fixtures/`. Missing files and invalid
text return errors. In the playground, use **Files** to attach a fixture
under that directory. The browser has no access to your local filesystem.

### `test.fixture_bytes`

Read a file under `tests/fixtures/` as bytes. Both fixture functions take a relative path and reject parent components and paths resolving outside the fixture directory.

### `test.snapshot`

Compare text to a reviewed UTF-8 fixture byte for byte, including line endings and the final newline. A missing or changed snapshot returns an error. Review and edit the reference file yourself when the expected output changes.

### `test.snapshot_bytes`

Compare arbitrary bytes to a binary fixture. Both snapshot helpers leave the file untouched. A mismatch reports the first differing byte offset and both lengths without printing the file contents.

## Clean up a temporary resource

Return errors from a fixture body when cleanup needs to run. Here a game reserves a player slot and fails to load the level. Check that the game releases the same slot exactly once and preserves the error.

```rustv playground
use std test;

fn main() -> result<unit> {
    let mut released = list<int>();
    let outcome = test.with_fixture(|| ok(7), |slot| {
        if slot != 7 { return err("wrong slot"); }
        err("missing level")
    }, |slot| {
        push(released, slot);
        ok(())
    });
    test.equal(outcome, err("missing level"));
    test.calls(released, [7])?;
    print("cleanup passed");
    ok(())
}
```

```text
cleanup passed
```

### `test.with_fixture`

Run setup once. On success, pass the resource to the body, then to cleanup, even if the body returns an error. If both fail, the body error appears first. Failed setup skips both callbacks. A panic, failed assertion or killed process can interrupt cleanup. Use disposable resources and return errors for recoverable failures.

## Check rows of data

Use a callback that returns a result. A returned error identifies the row. A failed assertion or panic stops the entire test function. Both helpers reject an empty input so a missing dataset cannot pass silently.

```rustv playground
use std test;

fn main() -> result<unit> {
    test.each([2, 4, 8], |x| {
        if x % 2 == 0 { return ok(()); }
        err(f"expected an even number, got {x}")
    })?;
    let rows = [("zero", (0, 0)), ("positive", (3, 6))];
    test.table(rows, |row| {
        let (input, expected) = row;
        if input * 2 == expected { return ok(()); }
        err(f"unexpected result for {input}")
    })?;
    print("rows passed");
    ok(())
}
```

```text
rows passed
```

### `test.each`

Check each value in order. The first returned error includes the zero-based case index.

### `test.table`

Check named rows and report all returned errors with their indices and names. Each row is a pair of a label and one input value. Use tuples or records for several parameters.

## Generate repeatable inputs

Return the result or propagate it with `?` so the runner sees a failed property. Keep generation and verification deterministic. Use the reported trial as the callback input to rerun a single failure.

```rustv playground
use std test;
use std random;

fn main() -> result<unit> {
    test.property(42, 128, |trial| {
        let a = random.int_at(trial, 0);
        let b = random.int_at(trial, 1);
        if ((a ^ b) ^ b) != a { return err("xor did not round trip"); }
        ok(())
    })?;
    test.integers(42, 128, 1000, |n| (n * 2) / 2 == n)?;
    print("draws passed");
    ok(())
}
```

```text
draws passed
```

### `test.property`

Run a positive number of trials. Trial `i` receives `random.int_at(seed, i)`. The first returned error includes the seed, zero-based index, trial and callback message.

### `test.integers`

Test values from zero up to a positive exclusive limit. Each value comes from `random.below_at(trial, 0, limit)`. On failure, try smaller inputs and report the original and reduced values. The callback should return false for a failing input.

## Reduce a counterexample

Use `test.check` for custom generators or to inspect a failure as data. This example deliberately rejects values at or above 37 and checks that reduction reaches the boundary.

```rustv playground
use std test;

fn main() -> result<unit> {
    let failure = test.check(42, 10, |trial| trial, test.shrink_int,
        |n| if n < 37 { ok(()) } else { err("out of bounds") })?;
    let some(found) = failure else { return err("expected a counterexample"); };
    let replay = test.Counterexample(found.seed, found.index, found.trial,
        found.original, found.value, found.reason, found.attempts);
    test.equal(replay.value, 37);
    print(f"first rejected value {replay.value}");
    ok(())
}
```

```text
first rejected value 37
```

### `test.check`

Generate inputs from trial seeds and return `ok(none())` when all pass. On the first failure, keep the first failing candidate from each reduction, in list order. Stop when no candidate fails or after 4,096 candidate checks. A failing property returns `ok(some(counterexample))`. Handle it explicitly to fail the test. A zero trial count is an error.

### `test.shrink_int`

Suggest nonnegative values smaller than the input. Try zero first, then remove successively smaller amounts down to one. Zero has no candidates. The result of reduction depends on the order and the property. A reduced value need not be the smallest possible failure.

### `test.Counterexample`

Build a [failure record](../api-types.md) from a seed, index, trial, original input, reduced input, final reason and number of candidate checks. To replay the initial failure, pass the trial to the same generator or check the original input directly.

## Try every index and its neighbors

An array of four items accepts indices zero through three. Check each small index, then probe the length and extreme integers without allocating enormous arrays.

```rustv playground
use std test;

fn check_index(int i) -> result<unit> {
    let values = ["red", "blue", "green", "gold"];
    if is_some(list_get(values, i)) != (i < 4) { return err("wrong availability"); }
    ok(())
}

fn main() -> result<unit> {
    test.exhaustive(0, 7, check_index)?;
    test.fuzz_limit(4, check_index)?;
    test.each(test.boundaries(), check_index)?;
    print("index checks passed");
    ok(())
}
```

```text
index checks passed
```

### `test.exhaustive`

Visit every integer from the first through the last, inclusive. Stop on the first error and name the input. Reversed ranges fail. Choose a small domain since the callback runs once per value.

### `test.fuzz_limit`

Visit the predecessor, the limit and the successor in order. Skip any neighbor beyond the range of `int`. A callback error identifies both the limit and the failing input.

### `test.boundaries`

Return RustV’s 22 fixed integer probes, including zero, values around common bit and byte limits, and the largest `int`. Combine these with application-specific limits and generated inputs.

## Exercise a parser with changed inputs

Generate repeatable data and make small, labelled edits to a valid input. A JSON parser can legitimately reject an edited document. When it accepts one, check that its serialized form can be parsed again.

```rustv playground
use std test;
use std encoding;
use std json;
use std bytes;

fn round_trip(bytes input) -> result<unit> {
    let ok(value) = json.parse_bytes(input) else { return ok(()); };
    let wire = json.encode(value);
    if json.encode(json.parse(wire)?) != wire { return err("unstable output"); }
    ok(())
}

fn main() -> result<unit> {
    let seed = 42;
    let original = b"[1,2]";
    let edits = test.byte_mutations(original, seed)?;
    test.equal(edits, test.byte_mutations(original, seed)?);
    let comma = test.ByteMutation("trailing comma", 4, b"[1,2,]");
    test.expect(is_err(json.parse_bytes(comma.data)), comma.kind);
    test.fuzz_bytes(original, seed, round_trip)?;
    test.property(seed, 8, |trial| {
        let value = test.sample_text(trial);
        if encoding.text(encoding.bytes(value))? != value { return err("text changed"); }
        let data = test.sample_bytes(trial, 16);
        if bytes.len(data) != 16 { return err("wrong size"); }
        round_trip(data)
    })?;
    print("parser checks passed");
    ok(())
}
```

```text
parser checks passed
```

### `test.sample_text`

Generate up to 23 pieces of text from one integer. The selection includes the empty input, controls, combining marks, non-ASCII characters and punctuation.

### `test.sample_bytes`

Generate a byte string of the requested size. Byte `i` is the low byte of `random.int_at(seed, i)`. Choose a bounded size separately from the seed.

### `test.byte_mutations`

Return deterministic edits of a seed up to 4,096 bytes. Insert punctuation or malformed UTF-8 and append generated bytes. For nonempty seeds also truncate, delete, duplicate, flip a bit and invert bytes. The original stays unchanged.

### `test.ByteMutation`

Describe an edit by its name, byte offset into the original and full replacement data. The offset can be the end of the input.

### `test.fuzz_bytes`

Send each edited byte string to a callback. The first error names the edit and its offset. Keep the original input and seed to reproduce it. Include known accepted and rejected examples too.

## Replay a failing input

Save as `roundtrip_test.rv`. Run `rustv test roundtrip_test.rv --cases 256 --seed 7`. The test checks that printing and parsing a number recovers the original value. If the callback returns an error, use the reported value with [`--replay`](../toolchain.md#replay-a-generated-input).

```rustv
use std test;

fn test_round_trip() -> result<unit> {
    let inputs = test.trial_inputs()?;
    test.expect(list_len(inputs) > 0, "expected inputs");
    test.trials(|n| {
        let recovered = parse_int(int_text(n))?;
        if recovered != n { return err("changed number"); }
        ok(())
    })
}

fn main() -> result<unit> {
    test_round_trip()?;
    print("round trip passed");
    ok(())
}
```

```text
round trip passed
```

### `test.trial_inputs`

Return the native runner's selected integers. The default list starts with `test.boundaries()`, followed by 64 draws from seed 42. Use this list to batch inputs for an expensive operation. A single replay returns exactly one value.

### `test.trials`

Run the callback once per selected input. A returned error stops iteration and reports the input with a replay argument. An assertion failure inside the callback still stops the case. The native runner prints the same replay argument when the callback unwinds. An abort, a timeout or a failure in a separately spawned task can skip that diagnostic.

## Script a dependency

Replace a price service with a native mock that expects two requests. The same product has different prices on successive calls. Verification detects missing calls even if the final total happens to be correct.

```rustv
use std test;

fn total(fn(text) -> result<int> lookup) -> result<int> {
    let first = lookup("pen")?;
    let second = lookup("pen")?;
    ok(first + second)
}

fn main() -> result<unit> {
    let prices = test.mock([("pen", 5), ("pen", 4)]);
    test.equal(total(|name| test.reply(prices, name))?, 9);
    test.verify_mock(prices)?;
    print("mock passed");
    ok(())
}
```

```text
mock passed
```

### `test.mock`

Create an ordered list of expected inputs and replies. Copies of the returned [mock](../api-types.md) share the same position. An empty script expects no requests.

### `test.reply`

Compare a request to the next expected input and consume its reply once. An unexpected or extra request returns an error and makes later calls fail with the same reason. Use tuples for requests with several fields.

### `test.verify_mock`

Check that every scripted reply was consumed and no call failed to match. Call this after all producers have finished. Concurrent callers share a cursor, so script only an order the application guarantees.

## Run an application

This native example starts a second copy of itself as a child. The child echoes its standard input. Use an absolute path to your own program in an integration test. Check status, output and errors separately. To compare a compiled Rust program with a RustV function, follow [Test a Rust command](../../examples/testing/README.md#test-a-rust-command).

```rustv
use std test;
use std process;
use std io;

fn main() -> result<unit> {
    if list_len(args()) > 0 {
        return io.write_bytes(io.read_stdin(256)?);
    }
    let child = process.executable()?;
    let mut echo = test.command(child, ["echo"]);
    echo.stdin = "two words\n";
    echo.timeout_ms = 10000;
    test.equal(test.run(echo)?, test.Output(0, "two words\n", ""));
    let small = test.Command(child, ["echo"], none(), map<text, text>(), "hello", 10000, 4);
    test.fails(test.run(small), "stdout exceeds 4 bytes");
    print("application passed");
    ok(())
}
```

```text
application passed
```

### `test.command`

Prepare a native command with separate text arguments, inherited working directory and environment, empty input, a 30-second timeout and a 1 MiB limit on each output stream. Change fields before launching it.

### `test.Command`

Specify the program, arguments, optional working directory, environment overrides, standard input, wall-clock timeout in milliseconds and maximum bytes per stream. Overrides apply only to the child. The timeout must be 1 through 86,400,000 ms and each stream can hold at most 16 MiB. A zero-byte output limit requires silence.

### `test.run`

Start the program directly, close stdin after writing and read both output streams concurrently. A nonzero exit code is a normal result. Launch failures, signal termination, invalid UTF-8, excess output and timeouts return errors. On a timeout the runner stops and waits for the direct child. It does not manage descendants. Run trusted programs only. A command can access the caller’s files and inherited environment.

### `test.Output`

Build an expected result from the numeric exit code and exact UTF-8 stdout and stderr. Line endings and trailing whitespace are significant.

## Control a scheduler clock

Save as `clock.rv` and run `rustv test --virtual-time clock.rv`. The test advances thirty seconds in one step. Use [record and replay](../toolchain.md#control-time-in-tests) to run the same sequence again. Ordinary programs and tests use real time.

```rustv
use std task;
use std test;

fn test_budget() -> result<unit> {
    let stop = task.deadline(task.cancellation(), 30000);
    test.event("started")?;
    test.advance(30000)?;
    test.expect(task.is_cancelled(stop), "deadline expired");
    test.event("expired")
}

fn main() {
    print("Run test_budget with rustv test --virtual-time");
}
```

### `test.advance`

Advance the paused scheduler by a number of milliseconds and yield to other tasks. Use a channel or a group to wait for a specific task to finish. During replay the recorded advance controls time. Outside a virtual test this call returns an error.

### `test.event`

Mark a checkpoint in a virtual test. Use 1 to 80 ASCII letters, digits, dashes, underscores or dots. The trace records the label and elapsed virtual milliseconds. A different label, time or order fails replay. Keep confidential information out of labels.
