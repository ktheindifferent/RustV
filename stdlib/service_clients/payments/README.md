# Hosted payments

Import `use sdk payments;` in an application built with the [optional host SDK](../README.md#build-the-host-sdk). The package uses RustV's HTTP, HTTPS, JSON and signature libraries. All calls are blocking. Keep the secrets and calls in a server process. A visitor pays on the provider's site or in their wallet.

Pick a provider for each flow. A Stripe Session, an approved PayPal order and a Strike quote all require separate checks before fulfillment. Ko-fi supplies a profile and notifications.

| Task | Calls |
| --- | --- |
| Start or review a [Stripe Checkout](https://docs.stripe.com/api/checkout/sessions/create) payment | `stripe_checkout`, `stripe_status` |
| Authenticate a [Stripe webhook](https://docs.stripe.com/webhooks/signature) | `verify_stripe` |
| Take or review a [PayPal Orders v2](https://developer.paypal.com/docs/api/orders/v2/) payment | `paypal_token`, `paypal_order`, `paypal_capture`, `paypal_status` |
| Receive a [Strike Lightning payment](https://docs.strike.me/walkthrough/receiving-payments/) | `strike_invoice`, `strike_quote`, `strike_status`, `verify_strike` |
| Link a [Ko-fi profile and handle a donation](https://help.ko-fi.com/hc/en-us/articles/360004162298-Does-Ko-fi-have-an-API-or-webhook) | `kofi_link`, `kofi_donation` |

## Shared rules

- Pass integers for cents. The supported currency codes are `USD`, `EUR`, `GBP`, `CAD` and `AUD`. Strike invoices use USD. Values from 1 to 99,999,999 fit this client. Enforce provider, account and product limits in your application. Verify the amount and currency against the saved order.
- Assign a unique server-generated reference with ASCII letters, digits, hyphens and underscores. Use a new reference for each operation. Persist it before calling the provider. Keep it and the parameters unchanged when retrying an idempotent request within the provider's retention window.
- Use trusted, absolute HTTPS return URLs. The application must own the allowed destinations. Resolve prices, descriptions and credentials on the server. Bound the rate of checkout creation. The description takes at most 127 UTF-8 bytes.
- Network operations use fixed provider hosts, a 10-second client deadline, one attempt and a 256 KiB response limit. They reject redirects, non-2xx status codes and responses that are not JSON objects. Error messages omit credentials and response bodies. A lost response leaves the outcome unknown. Reconcile it before starting another payment.
- The result of a payment operation is `result<text>` containing the provider's JSON. Decode the fields your application uses. Check the account, mode, identifiers and payment state. Treat all responses, URLs, tokens and webhook bodies as private. Do not log them.

## Stripe

`stripe_checkout(api_key, reference, cents, currency, description, success_url, cancel_url)` creates a one-time hosted Checkout Session for one item. The reference is both `client_reference_id` and the [idempotency key](https://docs.stripe.com/api/idempotent_requests), up to 128 characters. The API key selects test or live mode. Use test credentials during development.

```rustv
use sdk payments;
use std json;

json struct Session(text id, text url, text client_reference_id, bool livemode);

fn test_checkout(text test_key, text reference) -> result<Session> {
    let body = payments.stripe_checkout(test_key, reference, 1250, "USD", "Field guide",
        "https://shop.example.com/return", "https://shop.example.com/cancel")?;
    let session = json.decode::<Session>(body)?;
    if session.livemode || session.client_reference_id != reference {
        return err("Unexpected checkout");
    }
    ok(session)
}
```

Record the Session ID before directing the visitor to the validated Checkout URL. The browser can visit either return page independently. Use `stripe_status(api_key, session_id)` with that saved ID to [retrieve the Session](https://docs.stripe.com/api/checkout/sessions/retrieve) if a confirmation is delayed.

`verify_stripe(payload, signature, secret)` returns `result<bool>`. Supply the exact UTF-8 request body, `Stripe-Signature` header and endpoint signing secret. The client checks one timestamp within five minutes of the system clock in either direction, and accepts a matching `v1` value among rotation signatures. Require `ok(true)` before reading the event. Preserve whitespace and the original encoding. Deliveries over 1 MiB and headers over 4 KiB fail verification.

For [fulfillment](https://docs.stripe.com/checkout/fulfillment), check both completed sessions and successful delayed payments. Require the expected live flag, mode, Session ID, payment status, amount and currency. Atomically record the payment once per Session. Handle refunds, disputes and any later state changes separately.

## PayPal

1. Call `paypal_token(live, client_id, secret)` with `false` for the sandbox. It returns just the [OAuth access token](https://developer.paypal.com/api/rest/authentication/). Use that token as the second argument below. Keep the same environment for all three steps.
2. Call `paypal_order(live, token, reference, cents, currency, description, return_url, cancel_url)`. Each reference can be up to 38 characters. Persist the order ID, then direct the buyer to the provider's validated `payer-action` or `approve` link.
3. After approval call `paypal_capture(live, token, order_id, request_id)` using the saved ID. Assign a new [PayPal-Request-Id](https://developer.paypal.com/api/rest/idempotency/) of up to 38 characters for capture. Verify the completed capture, payee, currency and amount. Keep its capture ID for reconciliation. Each order has one purchase unit.

Call `paypal_status(live, token, order_id)` to review the saved order after an interrupted capture. The order response includes the purchase units. Inspect the capture status and details before fulfilling an order. Approval on its own leaves the capture outstanding.

## Strike

`strike_invoice(api_key, reference, cents, description)` issues a USD invoice with a correlation ID of up to 40 characters. This client targets the production API. Save the invoice ID. Use `strike_quote(api_key, invoice_id)` to request its Lightning quote. Present `lnInvoice` while the quote is valid. Expiration may require a new quote.

`verify_strike(payload, signature, secret)` checks [Strike's hexadecimal X-Webhook-Signature](https://docs.strike.me/webhooks/signature-verification/) on the unmodified UTF-8 body up to 1 MiB. Use the webhook subscription secret and require `ok(true)`. Deduplicate event IDs. Compare the event's entity to the stored invoice and call `strike_status(api_key, invoice_id)` to verify its final state and amount. The signature alone conveys no freshness guarantee.

## Ko-fi

`kofi_link(profile)` returns a link for a simple profile name up to 32 ASCII letters, digits or underscores. Accept a single form field named `data` from Ko-fi, decode the form once, then pass the resulting JSON text and the configured verification token to `kofi_donation(data, token)`. It accepts a `Donation` and returns the message ID. Deduplicate that ID before notifying anyone. This helper authenticates a shared token and checks the event type. It is unsuitable as proof of an order, amount or recipient.

Both webhook signature helpers and the Ko-fi decoder require a secret of at least 16 bytes. A configuration error returns `err`. Reject failed checks without exposing details. Only the Stripe helper enforces timestamp freshness.

## Test without a provider account

Run `make check-service-clients`. The [independent peer](../../../tests/sdk/service_payments.py) signs synthetic notices and checks the request paths, headers and bodies. It compiles a private copy with loopback hosts to avoid issuing payments. Applications cannot override the installed provider URLs.
