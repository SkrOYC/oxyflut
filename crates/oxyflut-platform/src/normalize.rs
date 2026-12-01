use crate::raw::{
    RawDisplayCallback, RawDisplayMetrics, RawImeQuery, RawImeQueryResult, RawImeTransaction,
    RawInputCallback, RawLifecycleCallback, RawPresentationFeedback, RawWindowCallback,
    RawWindowMetrics,
};
use crate::{
    DisplayEvent, DisplayId, FrameInstant, ImeQuery, ImeQueryResult, ImeTextSegment,
    ImeTransaction, InputEvent, KeyEvent, LifecycleEvent, MAX_IME_SEGMENTS, MAX_IME_TEXT_BYTES,
    NormalizedEvent, OxyError, PlatformRequestId, Point, PointerEvent, PresentationFeedback, Rect,
    ScrollDelta, Selection, Size, TextIndex, TextIndexUnit, TextRange, ViewMetrics, WindowEvent,
};

use crate::raw::RawCallbackFamily;

/// Translates one owned raw payload into its normalized family payload.
///
/// This stateless translator enforces finite coordinates and deltas,
/// nonnegative sizes, positive finite device-pixel ratios, valid rectangle
/// geometry, ordered same-unit text ranges, and the input-method text and
/// segment count bounds. Owner identity, owner-generation state, monotonic
/// event order, input-method generation order, capacity, and wakeup policy are
/// enforced by the queue because they require shared intake state.
pub(crate) fn normalize_family(
    family: RawCallbackFamily,
    monotonic_ns: u64,
) -> Result<NormalizedEvent, OxyError> {
    match family {
        RawCallbackFamily::Window(callback) => {
            normalize_window(callback).map(NormalizedEvent::Window)
        }
        RawCallbackFamily::Display(callback) => {
            normalize_display(callback).map(NormalizedEvent::Display)
        }
        RawCallbackFamily::Input(callback) => {
            normalize_input(callback, monotonic_ns).map(NormalizedEvent::Input)
        }
        RawCallbackFamily::Lifecycle(callback) => {
            Ok(NormalizedEvent::Lifecycle(normalize_lifecycle(callback)))
        }
        RawCallbackFamily::PresentationFeedback(callback) => Ok(
            NormalizedEvent::PresentationFeedback(normalize_presentation(callback, monotonic_ns)),
        ),
    }
}

fn normalize_window(callback: RawWindowCallback) -> Result<WindowEvent, OxyError> {
    match callback {
        RawWindowCallback::MetricsChanged(metrics) => {
            normalize_window_metrics(metrics).map(WindowEvent::MetricsChanged)
        }
        RawWindowCallback::CloseRequested => Ok(WindowEvent::CloseRequested),
    }
}

fn normalize_window_metrics(metrics: RawWindowMetrics) -> Result<ViewMetrics, OxyError> {
    validate_extent(metrics.width)?;
    validate_extent(metrics.height)?;
    validate_positive_ratio(metrics.device_pixel_ratio)?;
    Ok(ViewMetrics {
        logical_size: Size {
            width: metrics.width,
            height: metrics.height,
        },
        device_pixel_ratio: metrics.device_pixel_ratio,
    })
}

fn normalize_display(callback: RawDisplayCallback) -> Result<DisplayEvent, OxyError> {
    match callback {
        RawDisplayCallback::Attached(metrics) => {
            let (display, logical_size, device_pixel_ratio) = normalize_display_metrics(metrics)?;
            Ok(DisplayEvent::Attached {
                display,
                logical_size,
                device_pixel_ratio,
            })
        }
        RawDisplayCallback::MetricsChanged(metrics) => {
            let (display, logical_size, device_pixel_ratio) = normalize_display_metrics(metrics)?;
            Ok(DisplayEvent::MetricsChanged {
                display,
                logical_size,
                device_pixel_ratio,
            })
        }
        RawDisplayCallback::Detached { display } => Ok(DisplayEvent::Detached {
            display: DisplayId::new(display),
        }),
    }
}

fn normalize_display_metrics(
    metrics: RawDisplayMetrics,
) -> Result<(DisplayId, Size, f32), OxyError> {
    validate_extent(metrics.width)?;
    validate_extent(metrics.height)?;
    validate_positive_ratio(metrics.device_pixel_ratio)?;
    Ok((
        DisplayId::new(metrics.display),
        Size {
            width: metrics.width,
            height: metrics.height,
        },
        metrics.device_pixel_ratio,
    ))
}

fn normalize_input(callback: RawInputCallback, monotonic_ns: u64) -> Result<InputEvent, OxyError> {
    match callback {
        RawInputCallback::Pointer(event) => {
            validate_coordinate(event.x)?;
            validate_coordinate(event.y)?;
            Ok(InputEvent::Pointer(PointerEvent {
                pointer: event.pointer,
                phase: event.phase,
                position: Point {
                    x: event.x,
                    y: event.y,
                },
                monotonic_ns,
            }))
        }
        RawInputCallback::Key(event) => Ok(InputEvent::Key(KeyEvent {
            physical_key: event.physical_key,
            logical_key: event.logical_key,
            action: event.action,
            modifiers: event.modifiers,
        })),
        RawInputCallback::Scroll(event) => {
            validate_delta(event.x)?;
            validate_delta(event.y)?;
            Ok(InputEvent::Scroll(ScrollDelta {
                x: event.x,
                y: event.y,
                source: event.source,
            }))
        }
        RawInputCallback::Focus(event) => Ok(InputEvent::Focus(event.direction)),
        RawInputCallback::ImeTransaction(transaction) => {
            normalize_ime_transaction(transaction).map(InputEvent::ImeTransaction)
        }
        RawInputCallback::ImeQuery(query) => normalize_ime_query(query).map(InputEvent::ImeQuery),
        RawInputCallback::ImeQueryResult(result) => {
            normalize_ime_query_result(result).map(|(query_generation, result)| {
                InputEvent::ImeQueryResult {
                    query_generation,
                    result,
                }
            })
        }
    }
}

fn normalize_ime_transaction(transaction: RawImeTransaction) -> Result<ImeTransaction, OxyError> {
    validate_optional_text_range(transaction.replacement)?;
    validate_ime_text(&transaction.text)?;
    validate_selection(transaction.selection)?;
    validate_optional_text_range(transaction.marked)?;
    validate_segments(&transaction.segments)?;
    validate_rect(transaction.candidate_rect)?;
    Ok(ImeTransaction {
        generation: transaction.generation,
        replacement: transaction.replacement,
        text: transaction.text,
        selection: transaction.selection,
        marked: transaction.marked,
        action: transaction.action,
        input_context: transaction.input_context,
        sensitive_field: transaction.sensitive_field,
        segments: transaction.segments,
        candidate_rect: transaction.candidate_rect,
    })
}

fn normalize_ime_query(query: RawImeQuery) -> Result<ImeQuery, OxyError> {
    validate_optional_text_range(query.range)?;
    validate_point(query.point)?;
    Ok(ImeQuery {
        generation: query.generation,
        kind: query.kind,
        range: query.range,
        point: query.point,
        maximum_units: query.maximum_units,
    })
}

fn normalize_ime_query_result(
    result: RawImeQueryResult,
) -> Result<(u64, ImeQueryResult), OxyError> {
    validate_optional_text_range(result.text_range)?;
    validate_ime_text(&result.text)?;
    validate_segments(&result.segments)?;
    validate_selection(result.selection)?;
    validate_optional_text_range(result.marked)?;
    validate_rect(result.text_rect)?;
    Ok((
        result.query_generation,
        ImeQueryResult {
            text_range: result.text_range,
            text: result.text,
            segments: result.segments,
            selection: result.selection,
            marked: result.marked,
            text_rect: result.text_rect,
            character_index: result.character_index,
            input_context: result.input_context,
            sensitive_field: result.sensitive_field,
        },
    ))
}

fn normalize_lifecycle(callback: RawLifecycleCallback) -> LifecycleEvent {
    match callback {
        RawLifecycleCallback::Started => LifecycleEvent::Started,
        RawLifecycleCallback::Resumed => LifecycleEvent::Resumed,
        RawLifecycleCallback::Paused => LifecycleEvent::Paused,
        RawLifecycleCallback::TextDirectionChanged { direction } => {
            LifecycleEvent::TextDirectionChanged { direction }
        }
        RawLifecycleCallback::Terminating => LifecycleEvent::Terminating,
    }
}

fn normalize_presentation(
    callback: RawPresentationFeedback,
    monotonic_ns: u64,
) -> PresentationFeedback {
    match callback {
        RawPresentationFeedback::Opportunity { interval } => {
            PresentationFeedback::Opportunity(frame_instant(monotonic_ns, interval))
        }
        RawPresentationFeedback::SubmissionState {
            request,
            state,
            interval,
        } => PresentationFeedback::SubmissionState {
            request: PlatformRequestId::new(request),
            state,
            instant: frame_instant(monotonic_ns, interval),
        },
        RawPresentationFeedback::Presented { request, interval } => {
            PresentationFeedback::Presented {
                request: PlatformRequestId::new(request),
                instant: frame_instant(monotonic_ns, interval),
            }
        }
        RawPresentationFeedback::ResourcesInvalidated => PresentationFeedback::ResourcesInvalidated,
    }
}

fn frame_instant(monotonic_ns: u64, interval: std::time::Duration) -> FrameInstant {
    FrameInstant {
        monotonic_ns,
        interval,
    }
}

fn validate_coordinate(value: f32) -> Result<(), OxyError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(OxyError::InvalidInput)
    }
}

fn validate_delta(value: f32) -> Result<(), OxyError> {
    validate_coordinate(value)
}

fn validate_extent(value: f32) -> Result<(), OxyError> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(OxyError::InvalidInput)
    }
}

fn validate_positive_ratio(value: f32) -> Result<(), OxyError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(OxyError::InvalidInput)
    }
}

fn validate_point(point: Point) -> Result<(), OxyError> {
    validate_coordinate(point.x)?;
    validate_coordinate(point.y)
}

fn validate_size(size: Size) -> Result<(), OxyError> {
    validate_extent(size.width)?;
    validate_extent(size.height)
}

fn validate_rect(rect: Rect) -> Result<(), OxyError> {
    validate_point(rect.origin)?;
    validate_size(rect.size)
}

fn validate_selection(selection: Selection) -> Result<(), OxyError> {
    validate_text_range(selection.range)
}

fn validate_optional_text_range(range: Option<TextRange>) -> Result<(), OxyError> {
    match range {
        Some(range) => validate_text_range(range),
        None => Ok(()),
    }
}

fn validate_text_range(range: TextRange) -> Result<(), OxyError> {
    let (start_unit, start_value) = text_index_parts(range.start);
    let (end_unit, end_value) = text_index_parts(range.end);
    if start_unit == end_unit && start_value <= end_value {
        Ok(())
    } else {
        Err(OxyError::InvalidInput)
    }
}

fn text_index_parts(index: TextIndex) -> (TextIndexUnit, u32) {
    match index {
        TextIndex::Utf8Bytes(value) => (TextIndexUnit::Utf8Bytes, value),
        TextIndex::Utf16Units(value) => (TextIndexUnit::Utf16Units, value),
        TextIndex::Grapheme(value) => (TextIndexUnit::Grapheme, value),
        TextIndex::Logical(value) => (TextIndexUnit::Logical, value),
    }
}

fn validate_ime_text(text: &str) -> Result<(), OxyError> {
    if text.len() <= MAX_IME_TEXT_BYTES {
        Ok(())
    } else {
        Err(OxyError::InvalidInput)
    }
}

fn validate_segments(segments: &[ImeTextSegment]) -> Result<(), OxyError> {
    if segments.len() > MAX_IME_SEGMENTS {
        return Err(OxyError::InvalidInput);
    }
    for segment in segments {
        validate_text_range(segment.range)?;
    }
    Ok(())
}
