# Build and upgrade a station report

Start with [counting valid reports](collections.md#count-valid-reports).
The extended example reads CSV files, accepts humidity from 0 through
100 percent, and ignores disabled sensors and missing readings. Station
names are case insensitive. The report lists counts in name order, then
the expected stations with no usable observations.

Use a 0.1.0 development SDK and a matching source checkout. The commands
below use a POSIX shell with `rustv` on the path. Start in the checkout
and use a fresh working directory for each run.

```sh
demo="$PWD/examples/stations"
work=$(mktemp -d)
cd "$work"
rustv run "$demo/report" < "$demo/data/current.csv"
```

```text
lake,1
pine,2
hill,missing
```

## Catch the writer waiting

The [native publisher](../examples/stations/publish/main.rv) reads one
batch of two rows at a time. The workers share a pool. The writer reads
the first name and then waits for a file. One more name fits in the
queue. The next send has to wait.

```sh
printf 'previous\n' > report.csv
rustv run --tasks live.json "$demo/publish" -- "$demo/data/current.csv" report.csv resume &
publisher=$!
```

Allow the build to finish. Within one minute of the writer pausing, run
the following commands in the same shell.

```sh
rustv tasks live.json
cat report.csv
touch resume
wait "$publisher"
cat report.csv
```

Look for `task.send`, `queue 1/1` and the call site in `feed`. The old file
still contains `previous` until the writer publishes. Omitting the last
argument runs without a pause. A CSV error or expired deadline leaves
the old file intact.

The [test](../examples/stations/publish/main_test.rv) advances a test clock
by 30 seconds, checks the original file and retries with the writer
running. It uses a fresh temporary directory every time.

```sh
rustv test --record-time schedule.txt "$demo/publish"
rustv test --replay-time schedule.txt --repeat 10 "$demo/publish"
```

## Upgrade a library offline

The example has two packages that both export a module named `station`.
The [old client](../examples/stations/client/main.rv) chooses an alias for
one of the modules. Install both packages in a local copy of that client.

```sh
cp -R "$demo/client" client
rustv library export "$demo/legacy" -o readings-1.zip
rustv library export "$demo/network" -o network.zip
rustv library import readings-1.zip --as sensors client
rustv library import network.zip --as network client
cp "$demo/data/old.csv" client/readings.csv
(cd client && rustv test --locked)
rustv api diff "$demo/legacy" "$demo/readings"
```

The comparison exits with status 1. Callers of `station.valid` using the
named argument `humidity` must switch to `percent`. Code that reads the old
record field must use `humidity_pct`. Review changes marked unknown too.
The [new record](../examples/stations/readings/lib.rv) accepts the old CSV
heading as an alias and defaults the new `enabled` field to true. An input
alias applies only when decoding data.

```sh
rustv library export "$demo/readings" -o readings-2.zip
rustv library import readings-2.zip --as sensors --replace client
(cd client && rustv test --locked)
```

The old test now fails to compile. In `client/main_test.rv`, change
`sensor.valid(humidity: 100)` to `sensor.valid(percent: 100)`. Run the same
test against both generations of input.

```sh
(cd client && rustv test --locked)
cp "$demo/data/current.csv" client/readings.csv
(cd client && rustv test --locked)
```

## Hand over the report

The [report program](../examples/stations/report/main.rv) reads standard
input. It uses the same validation and formatting functions as the
publisher. Install the [console component](cli.md#export-a-console-program)
for the web command.

```sh
rustv bundle "$demo/report" -o report.zip
rustv web --console "$demo/report" -o report.html
unzip report.zip -d delivered
delivered/report < "$demo/data/current.csv"
```

Send the whole [native bundle](application-bundles.md) for the recipient's
platform or the single HTML file. Open the HTML file offline, paste the
CSV into standard input and run it. Try these cases in both versions.

| Input | Result |
| --- | --- |
| `old.csv` or `current.csv` | The three rows shown above |
| `malformed.csv` | Exit 1, no output rows and an integer error for `humidity_pct` on record 3 |
| Empty input | All three stations marked missing |

The console accepts up to 32 KiB of standard input. Use the streaming
publisher for longer files.
