//! The `inertia` configuration section.

use super::Section;

/// Inertia server-side rendering and DevTools.
///
/// [`Inertia::from_env`] reads the section from the environment. Needs the `inertia` feature.
#[derive(Debug, Clone, PartialEq, Eq, Section)]
pub struct Inertia {
    /// Whether pages are rendered on the server. While the Vite dev server runs, Vite renders
    /// them. Otherwise, `bootstrap/ssr/app.js` renders them.
    #[env("INERTIA_SSR", default = false)]
    pub ssr: bool,
    /// The production SSR server's base URL.
    #[env("INERTIA_SSR_URL", default = "http://127.0.0.1:13714")]
    pub ssr_url: String,
    /// Whether to record Inertia requests for DevTools in the local environment on loopback.
    #[env("INERTIA_DEVTOOLS_ENABLED", default = false)]
    pub devtools: bool,
}
