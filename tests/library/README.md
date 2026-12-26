# Library integration fixtures

These drivers exercise library behavior requiring an external fixture
or a specialized host. Examples include [file streams](file_streams.py),
[Git updates](git_updates.py), [an HTTP server](http_server.py) and
[the audio backend](audio_device.py). Use
[the standard contracts](../contracts/stdlib/README.md) for smaller
function-level checks that run inside Test Lab.
