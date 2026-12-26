# SDK dependency patches

The [known-hosts patch](libgit2-known-hosts.patch) and
[worktree mode patch](libgit2-worktree-mode.patch) apply to the
pinned libgit2 sources used by the current SDK. [prepare_libgit2.py](../prepare_libgit2.py)
prepares the patched build inputs. Verify repository behavior with
[the Git library contracts](../../tests/contracts/stdlib/git.rv).
