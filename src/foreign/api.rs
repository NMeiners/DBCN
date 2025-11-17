/// Placeholder for higher-level networking APIs (bulk result submission, etc.).
///
/// The current daemon only requires the RPC helpers implemented in `transport.rs`,
/// but this module exists so future extensions can live outside of the session layer
/// without violating the architectural layering defined in the specification.
pub struct ApiExtensions;

impl ApiExtensions {}
