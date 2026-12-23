# Build a local CSV dashboard

Fieldbook turns one or more CSV files into charts and a table of summary statistics per file. The app serves HTML, CSS and inline SVG from a RustV program. It runs on the full SDK and needs no external services or browser scripts.

![Fieldbook with temperature, humidity and soil moisture plots above a file picker](assets/fieldbook.png)

## Try a file

Run the example from a source checkout and open the printed loopback URL. In an extracted SDK use `./rustv` in place of `build/rustv1`.

```sh
build/rustv1 run examples/web/fieldbook.rv
```

Choose **Sample CSV** or save these lines as `probe.csv` in UTF-8.

```text
label,value
06:00,13.5
09:00,18.0
12:00,22.5
15:00,21
18:00,17.5
```

Name the collection, select the file and choose **Plot readings**. The large number is the last reading, 17.50. The graph spaces the readings in file order. For this sample the mean is 18.50 and the median is 18.00. Labels identify samples and do not affect spacing. Each chart scales independently.

Select up to four files at a time. Give each a header with `label` and `value` columns, 2 to 4,096 rows and a total file size up to 128 KiB. Files are read into memory for one request. Resetting the workspace fetches the original day of sample readings. Stop the server with Ctrl+C.

## Follow one request

Open `examples/web/fieldbook.rv` and follow these functions in order.

1. `page` creates a [multipart form](api/html.md#upload-files-and-plot-readings) with a required collection name and a file picker. The accept list helps the user choose files. A client can still send any bytes.
2. `service` [matches](api/webapp.md#match-a-path-and-build-a-link) POST `/view`, then checks the [upload](api/http.md#submit-a-file) against the per-part and count limits. The listener separately caps the entire request body, leaving room for headers and boundaries.
3. `read_files` uses [multipart.bind](api/multipart.md#bind-text-controls) to validate the title. It checks every file's contents by decoding UTF-8 and then [CSV records](api/csv.md#decode-named-columns). A filename becomes a display label and is never opened as a local path.
4. `card` checks row counts, labels and finite numbers before computing [quantiles](api/stats.md) and the mean. It renders a [sparkline](api/html.md#upload-files-and-plot-readings) and textual measurements. Change a value to `NaN` to see the validation response.
5. `page` escapes the title, filenames and labels. The reply includes `Cache-Control: no-store`. Malformed forms return 400. A readable form with unusable data returns 422.

## Resume the sample feed

The same process exposes the 24 sample temperature readings at `/events`. This is independent of the upload route. No uploaded readings appear in the feed. Copy the printed URL into `base`, including its trailing slash, and request the last two records.

```sh
curl -i -H 'Last-Event-ID: 22' "${base}events"
```

Expect IDs 23 and 24. Repeat with ID 24 for a 204 response. The server sends a complete [event batch](api/http.md#read-an-event-stream) with each request. A RustV client can also process ongoing streams with [sse.feed](api/sse.md#send-a-sequence), saving the decoder between chunks and carrying the last committed ID across reconnects.

## Try a different output

Run `build/rustv1 run examples/web/horizon_press.rv` for a print designer. Its form reuses the same [validation model](api/forms.md) with URL-encoded data. The result is available as an HTML page or as JSON according to the Accept header. Its PNG route supports conditional and byte range requests.
