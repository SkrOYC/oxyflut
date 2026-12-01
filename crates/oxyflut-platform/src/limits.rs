/// Maximum byte length retained for one input-method text payload.
///
/// The limit applies independently to transaction text and query-result text.
/// Oversize payloads are rejected with [`crate::OxyError::InvalidInput`]
/// before they enter the bounded callback queue.
pub const MAX_IME_TEXT_BYTES: usize = 16 * 1024;

/// Maximum number of attributed input-method segments retained in one payload.
///
/// The limit applies independently to transaction and query-result segment
/// lists. Oversize payloads are rejected with [`crate::OxyError::InvalidInput`]
/// before they enter the bounded callback queue.
pub const MAX_IME_SEGMENTS: usize = 256;
