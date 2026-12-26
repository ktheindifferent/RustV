# Verification recipes

[bootstrap.mk](bootstrap.mk) compares stages and translated modules.
[standard.mk](standard.mk) covers library behavior,
[contracts.mk](contracts.mk) builds Test Lab and runs measured contracts,
and [suites.mk](suites.mk) groups checks by area. Invoke targets with
`make` from the repository root. Start with [the verification guide](../../PROJECT-CONTEXT/verification.md).
