# Lantern contracts

These tests cover deterministic parts of [the shared game library](../../../core/lantern/README.md)
including [movement](movement.rv), [collision](collision.rv),
[projection](projection.rv) and [routing](routes.rv).
Run `build/contracts/test-lab --contracts lantern build/game-tests`
for a [report without Python](../../../docs/contract-tests.md#run-rustv-contracts-without-python)
or `python3 tools/contracts.py lantern --stage 2` for the catalog report. For host behavior,
see [the game fixtures](../../programs/lantern/README.md) and
[SDK checks](../../sdk/README.md).
