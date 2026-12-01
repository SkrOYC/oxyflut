//! Shape-pinning tests against the authoritative public contract artifact.

/// Authoritative public-contract artifact compiled into this test target.
///
/// The module is public because the workspace `unreachable_pub` lint applies
/// to integration-test targets; the artifact itself is never reexported by the
/// library under test.
#[allow(clippy::enum_variant_names)]
#[path = "../../../qualification/contracts/oxyflut-public.rs"]
pub mod contract;

use std::fmt::Debug;
use std::hash::Hash;
use std::num::NonZeroUsize;
use std::time::Duration;

use oxyflut_platform as platform;
use oxyflut_platform::{
    ImeAction, InputEvent, NormalizedEvent, OxyError, PointerPhase, PresentationFeedback,
    RawCallback, RawCallbackFamily, RawDisplayCallback, RawDisplayMetrics, RawFocusEvent,
    RawImeQuery, RawImeQueryResult, RawImeTransaction, RawInputCallback, RawKeyEvent,
    RawPointerEvent, RawPresentationFeedback, RawScrollEvent, RawWindowCallback, RawWindowMetrics,
    RuntimeId, ScrollSource, TextIndex, ViewId, WindowEvent,
};

fn assert_copy_eq_hash_debug<T: Copy + Eq + Hash + Debug>() {}
fn assert_copy_eq_debug<T: Copy + Eq + Debug>() {}
fn assert_copy_debug_partial_eq<T: Copy + Debug + PartialEq>() {}
fn assert_clone_debug_partial_eq<T: Clone + Debug + PartialEq>() {}
fn assert_clone_debug_eq<T: Clone + Debug + Eq>() {}
fn assert_std_error<T: std::error::Error>() {}

fn pin_point(value: platform::Point) -> contract::Point {
    contract::Point {
        x: value.x,
        y: value.y,
    }
}

fn pin_size(value: platform::Size) -> contract::Size {
    contract::Size {
        width: value.width,
        height: value.height,
    }
}

fn pin_rect(value: platform::Rect) -> contract::Rect {
    contract::Rect {
        origin: pin_point(value.origin),
        size: pin_size(value.size),
    }
}

fn pin_text_direction(value: platform::TextDirection) -> contract::TextDirection {
    match value {
        platform::TextDirection::LeftToRight => contract::TextDirection::LeftToRight,
        platform::TextDirection::RightToLeft => contract::TextDirection::RightToLeft,
    }
}

fn pin_text_index(value: platform::TextIndex) -> contract::TextIndex {
    match value {
        platform::TextIndex::Utf8Bytes(index) => contract::TextIndex::Utf8Bytes(index),
        platform::TextIndex::Utf16Units(index) => contract::TextIndex::Utf16Units(index),
        platform::TextIndex::Grapheme(index) => contract::TextIndex::Grapheme(index),
        platform::TextIndex::Logical(index) => contract::TextIndex::Logical(index),
    }
}

fn pin_text_index_unit(value: platform::TextIndexUnit) -> contract::TextIndexUnit {
    match value {
        platform::TextIndexUnit::Utf8Bytes => contract::TextIndexUnit::Utf8Bytes,
        platform::TextIndexUnit::Utf16Units => contract::TextIndexUnit::Utf16Units,
        platform::TextIndexUnit::Grapheme => contract::TextIndexUnit::Grapheme,
        platform::TextIndexUnit::Logical => contract::TextIndexUnit::Logical,
    }
}

fn pin_text_range(value: platform::TextRange) -> contract::TextRange {
    contract::TextRange {
        start: pin_text_index(value.start),
        end: pin_text_index(value.end),
    }
}

fn pin_selection(value: platform::Selection) -> contract::Selection {
    contract::Selection {
        range: pin_text_range(value.range),
        caret_at_start: value.caret_at_start,
    }
}

fn pin_ime_text_segment(value: platform::ImeTextSegment) -> contract::ImeTextSegment {
    contract::ImeTextSegment {
        range: pin_text_range(value.range),
        attributes: value.attributes,
    }
}

fn pin_text_affinity(value: platform::TextAffinity) -> contract::TextAffinity {
    match value {
        platform::TextAffinity::Upstream => contract::TextAffinity::Upstream,
        platform::TextAffinity::Downstream => contract::TextAffinity::Downstream,
    }
}

fn pin_view_metrics(value: platform::ViewMetrics) -> contract::ViewMetrics {
    contract::ViewMetrics {
        logical_size: pin_size(value.logical_size),
        device_pixel_ratio: value.device_pixel_ratio,
    }
}

fn pin_frame_instant(value: platform::FrameInstant) -> contract::FrameInstant {
    contract::FrameInstant {
        monotonic_ns: value.monotonic_ns,
        interval: value.interval,
    }
}

fn pin_pointer_phase(value: platform::PointerPhase) -> contract::PointerPhase {
    match value {
        platform::PointerPhase::Down => contract::PointerPhase::Down,
        platform::PointerPhase::Move => contract::PointerPhase::Move,
        platform::PointerPhase::Up => contract::PointerPhase::Up,
        platform::PointerPhase::Cancel => contract::PointerPhase::Cancel,
    }
}

fn pin_pointer_event(value: platform::PointerEvent) -> contract::PointerEvent {
    contract::PointerEvent {
        pointer: value.pointer,
        phase: pin_pointer_phase(value.phase),
        position: pin_point(value.position),
        monotonic_ns: value.monotonic_ns,
    }
}

fn pin_key_action(value: platform::KeyAction) -> contract::KeyAction {
    match value {
        platform::KeyAction::Down => contract::KeyAction::Down,
        platform::KeyAction::Up => contract::KeyAction::Up,
    }
}

fn pin_key_event(value: platform::KeyEvent) -> contract::KeyEvent {
    contract::KeyEvent {
        physical_key: value.physical_key,
        logical_key: value.logical_key,
        action: pin_key_action(value.action),
        modifiers: value.modifiers,
    }
}

fn pin_focus_direction(value: platform::FocusDirection) -> contract::FocusDirection {
    match value {
        platform::FocusDirection::Next => contract::FocusDirection::Next,
        platform::FocusDirection::Previous => contract::FocusDirection::Previous,
        platform::FocusDirection::Left => contract::FocusDirection::Left,
        platform::FocusDirection::Right => contract::FocusDirection::Right,
        platform::FocusDirection::Up => contract::FocusDirection::Up,
        platform::FocusDirection::Down => contract::FocusDirection::Down,
    }
}

fn pin_scroll_source(value: platform::ScrollSource) -> contract::ScrollSource {
    match value {
        platform::ScrollSource::Wheel => contract::ScrollSource::Wheel,
        platform::ScrollSource::Precision => contract::ScrollSource::Precision,
        platform::ScrollSource::Touch => contract::ScrollSource::Touch,
        platform::ScrollSource::Momentum => contract::ScrollSource::Momentum,
        platform::ScrollSource::Programmatic => contract::ScrollSource::Programmatic,
    }
}

fn pin_scroll_delta(value: platform::ScrollDelta) -> contract::ScrollDelta {
    contract::ScrollDelta {
        x: value.x,
        y: value.y,
        source: pin_scroll_source(value.source),
    }
}

fn pin_poll_state(value: platform::PollState) -> contract::PollState {
    match value {
        platform::PollState::Pending => contract::PollState::Pending,
        platform::PollState::Ready => contract::PollState::Ready,
    }
}

fn pin_ime_action(value: platform::ImeAction) -> contract::ImeAction {
    match value {
        platform::ImeAction::Insert => contract::ImeAction::Insert,
        platform::ImeAction::SetMarked => contract::ImeAction::SetMarked,
        platform::ImeAction::Unmark => contract::ImeAction::Unmark,
        platform::ImeAction::Commit => contract::ImeAction::Commit,
        platform::ImeAction::Cancel => contract::ImeAction::Cancel,
        platform::ImeAction::DeleteSurrounding => contract::ImeAction::DeleteSurrounding,
        platform::ImeAction::FocusTransfer => contract::ImeAction::FocusTransfer,
        platform::ImeAction::PlatformTransition => contract::ImeAction::PlatformTransition,
    }
}

fn pin_ime_query_kind(value: platform::ImeQueryKind) -> contract::ImeQueryKind {
    match value {
        platform::ImeQueryKind::SurroundingText => contract::ImeQueryKind::SurroundingText,
        platform::ImeQueryKind::AttributedText => contract::ImeQueryKind::AttributedText,
        platform::ImeQueryKind::CharacterIndexAtPoint => {
            contract::ImeQueryKind::CharacterIndexAtPoint
        }
        platform::ImeQueryKind::TextRect => contract::ImeQueryKind::TextRect,
        platform::ImeQueryKind::SelectionState => contract::ImeQueryKind::SelectionState,
        platform::ImeQueryKind::InputContext => contract::ImeQueryKind::InputContext,
    }
}

fn pin_ime_query(value: platform::ImeQuery) -> contract::ImeQuery {
    contract::ImeQuery {
        generation: value.generation,
        kind: pin_ime_query_kind(value.kind),
        range: value.range.map(pin_text_range),
        point: pin_point(value.point),
        maximum_units: value.maximum_units,
    }
}

fn pin_ime_query_result(value: platform::ImeQueryResult) -> contract::ImeQueryResult {
    contract::ImeQueryResult {
        text_range: value.text_range.map(pin_text_range),
        text: value.text,
        segments: value
            .segments
            .into_iter()
            .map(pin_ime_text_segment)
            .collect(),
        selection: pin_selection(value.selection),
        marked: value.marked.map(pin_text_range),
        text_rect: pin_rect(value.text_rect),
        character_index: value.character_index.map(pin_text_index),
        input_context: value.input_context,
        sensitive_field: value.sensitive_field,
    }
}

fn pin_ime_transaction(value: platform::ImeTransaction) -> contract::ImeTransaction {
    contract::ImeTransaction {
        generation: value.generation,
        replacement: value.replacement.map(pin_text_range),
        text: value.text,
        selection: pin_selection(value.selection),
        marked: value.marked.map(pin_text_range),
        action: pin_ime_action(value.action),
        input_context: value.input_context,
        sensitive_field: value.sensitive_field,
        segments: value
            .segments
            .into_iter()
            .map(pin_ime_text_segment)
            .collect(),
        candidate_rect: pin_rect(value.candidate_rect),
    }
}

fn pin_contract_error(error: contract::OxyError) -> platform::OxyError {
    match error {
        contract::OxyError::StaleOwner => platform::OxyError::StaleOwner,
        contract::OxyError::InvalidInput => platform::OxyError::InvalidInput,
        contract::OxyError::ResourceLimit => platform::OxyError::ResourceLimit,
        contract::OxyError::Unsupported => platform::OxyError::Unsupported,
        contract::OxyError::Cancelled => platform::OxyError::Cancelled,
        contract::OxyError::SubstrateFailure => platform::OxyError::SubstrateFailure,
        contract::OxyError::RecoveryExhausted => platform::OxyError::RecoveryExhausted,
    }
}

fn logical_range(start: u32, end: u32) -> platform::TextRange {
    platform::TextRange {
        start: platform::TextIndex::Logical(start),
        end: platform::TextIndex::Logical(end),
    }
}

fn selection() -> platform::Selection {
    platform::Selection {
        range: logical_range(1, 3),
        caret_at_start: false,
    }
}

fn rect() -> platform::Rect {
    platform::Rect {
        origin: platform::Point { x: 4.0, y: 5.0 },
        size: platform::Size {
            width: 20.0,
            height: 10.0,
        },
    }
}

fn raw(monotonic_ns: u64, family: RawCallbackFamily) -> RawCallback {
    RawCallback {
        monotonic_ns,
        family,
    }
}

fn raw_ime_transaction() -> RawImeTransaction {
    RawImeTransaction {
        generation: 1,
        replacement: Some(logical_range(0, 2)),
        text: "abc".to_owned(),
        selection: selection(),
        marked: Some(logical_range(0, 1)),
        action: ImeAction::Commit,
        input_context: 9,
        sensitive_field: false,
        segments: vec![platform::ImeTextSegment {
            range: logical_range(0, 2),
            attributes: 3,
        }],
        candidate_rect: rect(),
    }
}

fn raw_ime_query() -> RawImeQuery {
    RawImeQuery {
        generation: 1,
        kind: platform::ImeQueryKind::CharacterIndexAtPoint,
        range: Some(logical_range(0, 4)),
        point: platform::Point { x: 8.0, y: 9.0 },
        maximum_units: 32,
    }
}

fn raw_ime_query_result() -> RawImeQueryResult {
    RawImeQueryResult {
        query_generation: 1,
        text_range: Some(logical_range(0, 3)),
        text: "abc".to_owned(),
        segments: vec![platform::ImeTextSegment {
            range: logical_range(0, 3),
            attributes: 7,
        }],
        selection: selection(),
        marked: Some(logical_range(1, 2)),
        text_rect: rect(),
        character_index: Some(TextIndex::Logical(2)),
        input_context: 9,
        sensitive_field: true,
    }
}

#[test]
fn contract_ids_error_and_derivations_are_pinned() {
    assert_copy_eq_hash_debug::<platform::RuntimeId>();
    assert_copy_eq_hash_debug::<contract::RuntimeId>();
    assert_copy_eq_hash_debug::<platform::ViewId>();
    assert_copy_eq_hash_debug::<contract::ViewId>();
    assert_copy_eq_hash_debug::<platform::PlatformRequestId>();
    assert_copy_eq_hash_debug::<contract::PlatformRequestId>();

    assert_eq!(
        std::mem::size_of::<platform::RuntimeId>(),
        std::mem::size_of::<contract::RuntimeId>()
    );
    assert_eq!(
        std::mem::size_of::<contract::RuntimeId>(),
        std::mem::size_of::<u64>()
    );
    assert_eq!(
        std::mem::align_of::<platform::RuntimeId>(),
        std::mem::align_of::<contract::RuntimeId>()
    );
    assert_eq!(
        std::mem::size_of::<platform::ViewId>(),
        std::mem::size_of::<contract::ViewId>()
    );
    assert_eq!(
        std::mem::size_of::<contract::ViewId>(),
        std::mem::size_of::<u64>()
    );
    assert_eq!(
        std::mem::align_of::<platform::ViewId>(),
        std::mem::align_of::<contract::ViewId>()
    );
    assert_eq!(
        std::mem::size_of::<platform::PlatformRequestId>(),
        std::mem::size_of::<contract::PlatformRequestId>()
    );
    assert_eq!(
        std::mem::size_of::<contract::PlatformRequestId>(),
        std::mem::size_of::<u64>()
    );
    assert_eq!(
        std::mem::align_of::<platform::PlatformRequestId>(),
        std::mem::align_of::<contract::PlatformRequestId>()
    );

    assert_clone_debug_eq::<platform::OxyError>();
    assert_clone_debug_eq::<contract::OxyError>();
    assert_std_error::<platform::OxyError>();
    let contract_errors = [
        contract::OxyError::StaleOwner,
        contract::OxyError::InvalidInput,
        contract::OxyError::ResourceLimit,
        contract::OxyError::Unsupported,
        contract::OxyError::Cancelled,
        contract::OxyError::SubstrateFailure,
        contract::OxyError::RecoveryExhausted,
    ];
    for contract_error in contract_errors {
        let platform_error = pin_contract_error(contract_error.clone());
        assert_eq!(platform_error.to_string(), contract_error.to_string());
    }

    assert_copy_debug_partial_eq::<platform::Point>();
    assert_copy_debug_partial_eq::<contract::Point>();
    assert_copy_debug_partial_eq::<platform::Size>();
    assert_copy_debug_partial_eq::<contract::Size>();
    assert_copy_debug_partial_eq::<platform::Rect>();
    assert_copy_debug_partial_eq::<contract::Rect>();
    assert_copy_eq_debug::<platform::TextDirection>();
    assert_copy_eq_debug::<contract::TextDirection>();
    assert_copy_eq_debug::<platform::TextIndex>();
    assert_copy_eq_debug::<contract::TextIndex>();
    assert_copy_eq_debug::<platform::TextIndexUnit>();
    assert_copy_eq_debug::<contract::TextIndexUnit>();
    assert_copy_eq_debug::<platform::TextRange>();
    assert_copy_eq_debug::<contract::TextRange>();
    assert_copy_eq_debug::<platform::Selection>();
    assert_copy_eq_debug::<contract::Selection>();
    assert_copy_eq_debug::<platform::ImeTextSegment>();
    assert_copy_eq_debug::<contract::ImeTextSegment>();
    assert_copy_eq_debug::<platform::TextAffinity>();
    assert_copy_eq_debug::<contract::TextAffinity>();
    assert_copy_debug_partial_eq::<platform::ViewMetrics>();
    assert_copy_debug_partial_eq::<contract::ViewMetrics>();
    assert_copy_eq_debug::<platform::FrameInstant>();
    assert_copy_eq_debug::<contract::FrameInstant>();
    assert_copy_debug_partial_eq::<platform::ImeQuery>();
    assert_copy_debug_partial_eq::<contract::ImeQuery>();
    assert_clone_debug_partial_eq::<platform::ImeQueryResult>();
    assert_clone_debug_partial_eq::<contract::ImeQueryResult>();
    assert_clone_debug_partial_eq::<platform::ImeTransaction>();
    assert_clone_debug_partial_eq::<contract::ImeTransaction>();

    assert_eq!(
        pin_text_direction(platform::TextDirection::LeftToRight),
        contract::TextDirection::LeftToRight
    );
    assert_eq!(
        pin_text_direction(platform::TextDirection::RightToLeft),
        contract::TextDirection::RightToLeft
    );
    assert_eq!(
        pin_text_index_unit(platform::TextIndexUnit::Utf8Bytes),
        contract::TextIndexUnit::Utf8Bytes
    );
    assert_eq!(
        pin_text_index_unit(platform::TextIndexUnit::Utf16Units),
        contract::TextIndexUnit::Utf16Units
    );
    assert_eq!(
        pin_text_index_unit(platform::TextIndexUnit::Grapheme),
        contract::TextIndexUnit::Grapheme
    );
    assert_eq!(
        pin_text_index_unit(platform::TextIndexUnit::Logical),
        contract::TextIndexUnit::Logical
    );
    assert_eq!(
        pin_text_affinity(platform::TextAffinity::Upstream),
        contract::TextAffinity::Upstream
    );
    assert_eq!(
        pin_text_affinity(platform::TextAffinity::Downstream),
        contract::TextAffinity::Downstream
    );
}

#[test]
fn normalized_outputs_pin_contract_shapes_field_by_field() -> Result<(), OxyError> {
    let Some(capacity) = NonZeroUsize::new(32) else {
        return Err(OxyError::InvalidInput);
    };
    let mut drain = platform::CallbackDrain::new(capacity, || {});
    let intake = drain.register_owner(RuntimeId::new(3), ViewId::new(4))?;

    intake.submit(raw(
        1,
        RawCallbackFamily::Window(RawWindowCallback::MetricsChanged(RawWindowMetrics {
            width: 640.0,
            height: 480.0,
            device_pixel_ratio: 2.0,
        })),
    ))?;
    intake.submit(raw(
        2,
        RawCallbackFamily::Display(RawDisplayCallback::MetricsChanged(RawDisplayMetrics {
            display: 5,
            width: 100.0,
            height: 80.0,
            device_pixel_ratio: 1.0,
        })),
    ))?;
    intake.submit(raw(
        3,
        RawCallbackFamily::Input(RawInputCallback::Pointer(RawPointerEvent {
            pointer: 12,
            phase: PointerPhase::Down,
            x: 10.5,
            y: -20.25,
        })),
    ))?;
    intake.submit(raw(
        4,
        RawCallbackFamily::Input(RawInputCallback::Key(RawKeyEvent {
            physical_key: 30,
            logical_key: 31,
            action: platform::KeyAction::Up,
            modifiers: 6,
        })),
    ))?;
    intake.submit(raw(
        5,
        RawCallbackFamily::Input(RawInputCallback::Scroll(RawScrollEvent {
            x: -1.5,
            y: 4.25,
            source: ScrollSource::Precision,
        })),
    ))?;
    intake.submit(raw(
        6,
        RawCallbackFamily::Input(RawInputCallback::Focus(RawFocusEvent {
            direction: platform::FocusDirection::Previous,
        })),
    ))?;
    intake.submit(raw(
        7,
        RawCallbackFamily::Input(RawInputCallback::ImeTransaction(raw_ime_transaction())),
    ))?;
    intake.submit(raw(
        8,
        RawCallbackFamily::Input(RawInputCallback::ImeQuery(raw_ime_query())),
    ))?;
    intake.submit(raw(
        9,
        RawCallbackFamily::Input(RawInputCallback::ImeQueryResult(raw_ime_query_result())),
    ))?;
    intake.submit(raw(
        10,
        RawCallbackFamily::PresentationFeedback(RawPresentationFeedback::SubmissionState {
            request: 77,
            state: platform::PollState::Ready,
            interval: Duration::from_nanos(16_666_667),
        }),
    ))?;

    let mut callbacks = Vec::new();
    let report = drain.drain(|callback| callbacks.push(callback));
    assert_eq!(report.delivered, 10);
    assert_eq!(report.rejected, 0);

    let mut metrics = None;
    let mut pointer = None;
    let mut key = None;
    let mut scroll = None;
    let mut focus = None;
    let mut transaction = None;
    let mut query = None;
    let mut query_result = None;
    let mut presentation = None;

    for callback in callbacks {
        if let NormalizedEvent::Window(WindowEvent::MetricsChanged(value)) = &callback.event {
            metrics = Some(*value);
        }
        if let NormalizedEvent::Input(InputEvent::Pointer(value)) = &callback.event {
            pointer = Some(*value);
        }
        if let NormalizedEvent::Input(InputEvent::Key(value)) = &callback.event {
            key = Some(*value);
        }
        if let NormalizedEvent::Input(InputEvent::Scroll(value)) = &callback.event {
            scroll = Some(*value);
        }
        if let NormalizedEvent::Input(InputEvent::Focus(value)) = &callback.event {
            focus = Some(*value);
        }
        if let NormalizedEvent::Input(InputEvent::ImeTransaction(value)) = &callback.event {
            transaction = Some(value.clone());
        }
        if let NormalizedEvent::Input(InputEvent::ImeQuery(value)) = &callback.event {
            query = Some(*value);
        }
        if let NormalizedEvent::Input(InputEvent::ImeQueryResult { result, .. }) = &callback.event {
            query_result = Some(result.clone());
        }
        if let NormalizedEvent::PresentationFeedback(value) = &callback.event {
            presentation = Some(*value);
        }
    }

    let Some(metrics) = metrics else {
        return Err(OxyError::InvalidInput);
    };
    assert_eq!(
        pin_view_metrics(metrics),
        contract::ViewMetrics {
            logical_size: contract::Size {
                width: 640.0,
                height: 480.0,
            },
            device_pixel_ratio: 2.0,
        }
    );

    let Some(pointer) = pointer else {
        return Err(OxyError::InvalidInput);
    };
    assert_eq!(
        pin_pointer_event(pointer),
        contract::PointerEvent {
            pointer: 12,
            phase: contract::PointerPhase::Down,
            position: contract::Point { x: 10.5, y: -20.25 },
            monotonic_ns: 3,
        }
    );

    let Some(key) = key else {
        return Err(OxyError::InvalidInput);
    };
    assert_eq!(
        pin_key_event(key),
        contract::KeyEvent {
            physical_key: 30,
            logical_key: 31,
            action: contract::KeyAction::Up,
            modifiers: 6,
        }
    );

    let Some(scroll) = scroll else {
        return Err(OxyError::InvalidInput);
    };
    assert_eq!(
        pin_scroll_delta(scroll),
        contract::ScrollDelta {
            x: -1.5,
            y: 4.25,
            source: contract::ScrollSource::Precision,
        }
    );

    let Some(focus) = focus else {
        return Err(OxyError::InvalidInput);
    };
    assert_eq!(
        pin_focus_direction(focus),
        contract::FocusDirection::Previous
    );

    let Some(transaction) = transaction else {
        return Err(OxyError::InvalidInput);
    };
    let pinned_transaction = pin_ime_transaction(transaction);
    assert_eq!(pinned_transaction.generation, 1);
    assert_eq!(pinned_transaction.text, "abc");
    assert_eq!(pinned_transaction.action, contract::ImeAction::Commit);
    assert_eq!(pinned_transaction.segments.len(), 1);

    let Some(query) = query else {
        return Err(OxyError::InvalidInput);
    };
    let pinned_query = pin_ime_query(query);
    assert_eq!(pinned_query.generation, 1);
    assert_eq!(
        pinned_query.kind,
        contract::ImeQueryKind::CharacterIndexAtPoint
    );
    assert_eq!(pinned_query.maximum_units, 32);

    let Some(query_result) = query_result else {
        return Err(OxyError::InvalidInput);
    };
    let pinned_result = pin_ime_query_result(query_result);
    assert_eq!(pinned_result.text, "abc");
    assert_eq!(pinned_result.segments.len(), 1);
    assert_eq!(pinned_result.input_context, 9);
    assert!(pinned_result.sensitive_field);

    let Some(presentation) = presentation else {
        return Err(OxyError::InvalidInput);
    };
    match presentation {
        PresentationFeedback::SubmissionState {
            request,
            state,
            instant,
        } => {
            assert_eq!(request.into_raw(), 77);
            assert_eq!(pin_poll_state(state), contract::PollState::Ready);
            assert_eq!(
                pin_frame_instant(instant),
                contract::FrameInstant {
                    monotonic_ns: 10,
                    interval: Duration::from_nanos(16_666_667),
                }
            );
        }
        PresentationFeedback::Opportunity(_instant) => {
            return Err(OxyError::InvalidInput);
        }
        PresentationFeedback::Presented { .. } => {
            return Err(OxyError::InvalidInput);
        }
        PresentationFeedback::ResourcesInvalidated => {
            return Err(OxyError::InvalidInput);
        }
    }

    let pinned_range = pin_text_range(logical_range(2, 5));
    assert_eq!(
        pinned_range,
        contract::TextRange {
            start: contract::TextIndex::Logical(2),
            end: contract::TextIndex::Logical(5),
        }
    );
    let pinned_selection = pin_selection(selection());
    assert_eq!(
        pinned_selection,
        contract::Selection {
            range: contract::TextRange {
                start: contract::TextIndex::Logical(1),
                end: contract::TextIndex::Logical(3),
            },
            caret_at_start: false,
        }
    );
    let pinned_segment = pin_ime_text_segment(platform::ImeTextSegment {
        range: logical_range(0, 1),
        attributes: 8,
    });
    assert_eq!(
        pinned_segment,
        contract::ImeTextSegment {
            range: contract::TextRange {
                start: contract::TextIndex::Logical(0),
                end: contract::TextIndex::Logical(1),
            },
            attributes: 8,
        }
    );
    assert_eq!(
        pin_rect(rect()),
        contract::Rect {
            origin: contract::Point { x: 4.0, y: 5.0 },
            size: contract::Size {
                width: 20.0,
                height: 10.0,
            },
        }
    );
    assert_eq!(
        pin_text_index(platform::TextIndex::Utf16Units(6)),
        contract::TextIndex::Utf16Units(6)
    );
    Ok(())
}
