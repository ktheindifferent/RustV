// SPDX-License-Identifier: GPL-3.0-only
// The error's RustV detail and native failure have the same lifetime.
// Only the outer layer changes when a caller attaches a code or site.
use std::fmt;
use std::sync::Arc;

#[derive(Clone)]
pub struct Error(Arc<Layer>);

struct Layer {
    detail: rv__Detail,
    system: NativeCause,
}

impl Drop for Layer {
    // Unlink unique causes iteratively. A shared tail still belongs to
    // its other owners and will be visited when the last owner exits.
    fn drop(&mut self) {
        let mut next = self.detail.p_cause.take();
        while let Some(Error(shared)) = next {
            let Some(mut layer) = Arc::into_inner(shared) else {
                break;
            };
            next = layer.detail.p_cause.take();
        }
    }
}

pub(super) fn rv_detail(error: Error) -> rv__Detail {
    error.0.detail.clone()
}

pub(super) fn rv_store(detail: rv__Detail, original: Option<Error>) -> Error {
    let system = original
        .map(|error| error.0.system.clone())
        .unwrap_or_default();
    Error(Arc::new(Layer { detail, system }))
}

impl From<String> for Error {
    fn from(message: String) -> Self {
        rv_new(message)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(&rv_report(self.clone()))
    }
}

impl Eq for rv_Location {}

// The compiler supplies a constant site. Only materialize the location
// when the result contains an error.
fn owned_site(site: (&str, u64, u64)) -> (String, u64, u64) {
    (site.0.to_owned(), site.1, site.2)
}

pub fn here(site: (&str, u64, u64)) -> rv_Location {
    rv_here(owned_site(site))
}

pub fn trace<T>(
    outcome: Result<T, Error>,
    message: String,
    site: (&str, u64, u64),
) -> Result<T, Error> {
    outcome.map_err(|cause| rv_trace(cause, message, owned_site(site)))
}
