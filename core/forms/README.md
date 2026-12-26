# forms

Validate and submit a form. Import with `use std forms;`.

[API guide](../../docs/api/forms.md) · [module index](../../docs/api/README.md)

| Task | Start with |
| --- | --- |
| Describe a booking | `forms.create`, `forms.input`, `forms.memo` |
| Guide the next edit | `forms.issues`, `forms.local_issue`, `forms.message`, `forms.touch` |
| Read a complete submission | `forms.enable`, `forms.enabled`, `forms.bind` |
| Save a new reset point | `forms.changes`, `forms.commit`, `forms.reset` |
| Validate related fields and ignore late replies | `forms.apply_rules`, `forms.review`, `forms.resolve` |

## Source files

[`forms.rv`](forms.rv) [`forms_review.rv`](forms_review.rv)

The [SDK adapter](../../stdlib/modules/forms.rs) links the implementation to the native runtime.

## Tests

[`stdlib.forms`](../../tests/contracts/stdlib/forms.rv) · [`stdlib.forms_review`](../../tests/contracts/stdlib/forms_review.rv)

Run from the repository root after building stage 2.

```sh
python3 tools/contracts.py stdlib.forms stdlib.forms_review --stage 2
```
