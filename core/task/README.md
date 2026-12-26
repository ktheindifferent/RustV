# task

Coordinate concurrent work. Import with `use std task;`.

[API guide](../../docs/api/task.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Exchange a bounded message | `task.channel`, `task.send`, `task.receive` |
| Listen to several queues | `task.channel_of`, `task.try_send`, `task.try_receive` |
| Stop waiting together | `task.cancellation`, `task.cancel`, `task.is_cancelled` |
| Choose input order or completion order | `task.cpu_count`, `task.parallel_map`, `task.group` |
| Remember and consume a signal | `task.signals`, `task.mark`, `task.marked` |
| Cache recent results | `task.cache`, `task.cache_put`, `task.cache_get` |
| Publish a value only if it is still current | `task.slot`, `task.slot_read`, `task.slot_publish` |
| Limit a wait | `task.send_timeout`, `task.wait_cancelled_timeout` |
| Stop a branch of work | `task.child`, `task.run_until`, `task.timeout` |
| Bound parallel work | `task.map_limit`, `task.try_map` |
| Reuse a worker pool | `task.pool`, `task.pool_size`, `task.scope` |
| Finish or cancel a group | `task.pending`, `task.cancel_group`, `task.gather` |
| Retry temporary failures | `task.retry`, `task.retry_until` |
| Wait for readings or configuration | `task.deadline`, `task.select_pair`, `task.next_until` |

## Source files

[`task.rv`](task.rv)

## Tests

[`stdlib.task`](../../tests/contracts/stdlib/task.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.task --stage 2
```
