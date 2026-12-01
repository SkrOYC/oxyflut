//! Normalization and boundary-validation tests for every callback family.

use std::num::NonZeroUsize;
use std::time::Duration;

use oxyflut_platform::{
    CallbackDrain, CallbackIntake, DisplayEvent, DisplayId, FocusDirection, FrameInstant,
    ImeAction, ImeQuery, ImeQueryKind, ImeQueryResult, ImeTextSegment, ImeTransaction, InputEvent,
    KeyAction, KeyEvent, LifecycleEvent, MAX_IME_SEGMENTS, MAX_IME_TEXT_BYTES, NormalizedEvent,
    OxyError, PlatformRequestId, Point, PointerEvent, PointerPhase, PollState,
    PresentationFeedback, RawCallback, RawCallbackFamily, RawDisplayCallback, RawDisplayMetrics,
    RawFocusEvent, RawImeQuery, RawImeQueryResult, RawImeTransaction, RawInputCallback,
    RawKeyEvent, RawLifecycleCallback, RawPointerEvent, RawPresentationFeedback, RawScrollEvent,
    RawWindowCallback, RawWindowMetrics, Rect, RuntimeId, ScrollDelta, ScrollSource, Selection,
    Size, TextDirection, TextIndex, TextRange, ViewId, ViewMetrics, WindowEvent,
};

fn capacity(value: usize) -> Result<NonZeroUsize, OxyError> {
    NonZeroUsize::new(value).ok_or(OxyError::InvalidInput)
}

fn intake_for(
    capacity_value: usize,
    view: u64,
) -> Result<(CallbackDrain, CallbackIntake), OxyError> {
    let mut drain = CallbackDrain::new(capacity(capacity_value)?, || {});
    let intake = drain.register_owner(RuntimeId::new(11), ViewId::new(view))?;
    Ok((drain, intake))
}

fn raw(monotonic_ns: u64, family: RawCallbackFamily) -> RawCallback {
    RawCallback {
        monotonic_ns,
        family,
    }
}

fn key_callback(monotonic_ns: u64, physical_key: u32) -> RawCallback {
    raw(
        monotonic_ns,
        RawCallbackFamily::Input(RawInputCallback::Key(RawKeyEvent {
            physical_key,
            logical_key: physical_key + 1,
            action: KeyAction::Down,
            modifiers: 0,
        })),
    )
}

fn opportunity_callback(monotonic_ns: u64) -> RawCallback {
    raw(
        monotonic_ns,
        RawCallbackFamily::PresentationFeedback(RawPresentationFeedback::Opportunity {
            interval: Duration::from_nanos(8_333_333),
        }),
    )
}

fn presented_callback(monotonic_ns: u64, request: u64) -> RawCallback {
    raw(
        monotonic_ns,
        RawCallbackFamily::PresentationFeedback(RawPresentationFeedback::Presented {
            request,
            interval: Duration::from_nanos(8_333_333),
        }),
    )
}

fn logical_range(start: u32, end: u32) -> TextRange {
    TextRange {
        start: TextIndex::Logical(start),
        end: TextIndex::Logical(end),
    }
}

fn selection() -> Selection {
    Selection {
        range: logical_range(1, 3),
        caret_at_start: false,
    }
}

fn valid_rect() -> Rect {
    Rect {
        origin: Point { x: 4.0, y: 5.0 },
        size: Size {
            width: 20.0,
            height: 10.0,
        },
    }
}

fn raw_ime_transaction(generation: u64, text: String) -> RawImeTransaction {
    RawImeTransaction {
        generation,
        replacement: Some(logical_range(0, 2)),
        text,
        selection: selection(),
        marked: Some(logical_range(0, 1)),
        action: ImeAction::SetMarked,
        input_context: 9,
        sensitive_field: false,
        segments: vec![ImeTextSegment {
            range: logical_range(0, 2),
            attributes: 3,
        }],
        candidate_rect: valid_rect(),
    }
}

fn raw_ime_query(generation: u64) -> RawImeQuery {
    RawImeQuery {
        generation,
        kind: ImeQueryKind::AttributedText,
        range: Some(logical_range(0, 4)),
        point: Point { x: 8.0, y: 9.0 },
        maximum_units: 32,
    }
}

fn raw_ime_query_result(query_generation: u64) -> RawImeQueryResult {
    RawImeQueryResult {
        query_generation,
        text_range: Some(logical_range(0, 3)),
        text: "abc".to_owned(),
        segments: vec![ImeTextSegment {
            range: logical_range(0, 3),
            attributes: 7,
        }],
        selection: selection(),
        marked: Some(logical_range(1, 2)),
        text_rect: valid_rect(),
        character_index: Some(TextIndex::Logical(2)),
        input_context: 9,
        sensitive_field: true,
    }
}

#[test]
fn valid_callbacks_normalize_deterministically_to_contract_values() -> Result<(), OxyError> {
    let (mut drain, intake) = intake_for(32, 1)?;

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
        RawCallbackFamily::Display(RawDisplayCallback::Attached(RawDisplayMetrics {
            display: 44,
            width: 1920.0,
            height: 1080.0,
            device_pixel_ratio: 1.5,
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
            action: KeyAction::Up,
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
            direction: FocusDirection::Next,
        })),
    ))?;
    intake.submit(raw(
        7,
        RawCallbackFamily::Input(RawInputCallback::ImeTransaction(raw_ime_transaction(
            1,
            "abc".to_owned(),
        ))),
    ))?;
    intake.submit(raw(
        8,
        RawCallbackFamily::Input(RawInputCallback::ImeQuery(raw_ime_query(1))),
    ))?;
    intake.submit(raw(
        9,
        RawCallbackFamily::Input(RawInputCallback::ImeQueryResult(raw_ime_query_result(1))),
    ))?;
    intake.submit(raw(
        10,
        RawCallbackFamily::Lifecycle(RawLifecycleCallback::TextDirectionChanged {
            direction: TextDirection::RightToLeft,
        }),
    ))?;
    intake.submit(raw(
        11,
        RawCallbackFamily::Lifecycle(RawLifecycleCallback::Resumed),
    ))?;
    intake.submit(raw(
        12,
        RawCallbackFamily::PresentationFeedback(RawPresentationFeedback::SubmissionState {
            request: 77,
            state: PollState::Ready,
            interval: Duration::from_nanos(16_666_667),
        }),
    ))?;

    let mut callbacks = Vec::new();
    let report = drain.drain(|callback| callbacks.push(callback));
    assert_eq!(report.delivered, 12);
    assert_eq!(report.rejected, 0);
    assert!(
        callbacks
            .windows(2)
            .all(|pair| pair[0].sequence < pair[1].sequence)
    );
    assert!(
        callbacks
            .windows(2)
            .all(|pair| pair[0].monotonic_ns < pair[1].monotonic_ns)
    );

    let events = callbacks
        .into_iter()
        .map(|callback| callback.event)
        .collect::<Vec<_>>();
    assert_eq!(events.len(), 12);
    assert_eq!(
        events[0],
        NormalizedEvent::Window(WindowEvent::MetricsChanged(ViewMetrics {
            logical_size: Size {
                width: 640.0,
                height: 480.0,
            },
            device_pixel_ratio: 2.0,
        }))
    );
    assert_eq!(
        events[1],
        NormalizedEvent::Display(DisplayEvent::Attached {
            display: DisplayId::new(44),
            logical_size: Size {
                width: 1920.0,
                height: 1080.0,
            },
            device_pixel_ratio: 1.5,
        })
    );
    assert_eq!(
        events[2],
        NormalizedEvent::Input(InputEvent::Pointer(PointerEvent {
            pointer: 12,
            phase: PointerPhase::Down,
            position: Point { x: 10.5, y: -20.25 },
            monotonic_ns: 3,
        }))
    );
    assert_eq!(
        events[3],
        NormalizedEvent::Input(InputEvent::Key(KeyEvent {
            physical_key: 30,
            logical_key: 31,
            action: KeyAction::Up,
            modifiers: 6,
        }))
    );
    assert_eq!(
        events[4],
        NormalizedEvent::Input(InputEvent::Scroll(ScrollDelta {
            x: -1.5,
            y: 4.25,
            source: ScrollSource::Precision,
        }))
    );
    assert_eq!(
        events[5],
        NormalizedEvent::Input(InputEvent::Focus(FocusDirection::Next))
    );
    assert_eq!(
        events[6],
        NormalizedEvent::Input(InputEvent::ImeTransaction(ImeTransaction {
            generation: 1,
            replacement: Some(logical_range(0, 2)),
            text: "abc".to_owned(),
            selection: selection(),
            marked: Some(logical_range(0, 1)),
            action: ImeAction::SetMarked,
            input_context: 9,
            sensitive_field: false,
            segments: vec![ImeTextSegment {
                range: logical_range(0, 2),
                attributes: 3,
            }],
            candidate_rect: valid_rect(),
        }))
    );
    assert_eq!(
        events[7],
        NormalizedEvent::Input(InputEvent::ImeQuery(ImeQuery {
            generation: 1,
            kind: ImeQueryKind::AttributedText,
            range: Some(logical_range(0, 4)),
            point: Point { x: 8.0, y: 9.0 },
            maximum_units: 32,
        }))
    );
    assert_eq!(
        events[8],
        NormalizedEvent::Input(InputEvent::ImeQueryResult {
            query_generation: 1,
            result: ImeQueryResult {
                text_range: Some(logical_range(0, 3)),
                text: "abc".to_owned(),
                segments: vec![ImeTextSegment {
                    range: logical_range(0, 3),
                    attributes: 7,
                }],
                selection: selection(),
                marked: Some(logical_range(1, 2)),
                text_rect: valid_rect(),
                character_index: Some(TextIndex::Logical(2)),
                input_context: 9,
                sensitive_field: true,
            },
        })
    );
    assert_eq!(
        events[9],
        NormalizedEvent::Lifecycle(LifecycleEvent::TextDirectionChanged {
            direction: TextDirection::RightToLeft,
        })
    );
    assert_eq!(
        events[10],
        NormalizedEvent::Lifecycle(LifecycleEvent::Resumed)
    );
    assert_eq!(
        events[11],
        NormalizedEvent::PresentationFeedback(PresentationFeedback::SubmissionState {
            request: PlatformRequestId::new(77),
            state: PollState::Ready,
            instant: FrameInstant {
                monotonic_ns: 12,
                interval: Duration::from_nanos(16_666_667),
            },
        })
    );
    Ok(())
}

#[test]
fn remaining_variants_normalize_deterministically() -> Result<(), OxyError> {
    let (mut drain, intake) = intake_for(16, 5)?;

    intake.submit(raw(
        1,
        RawCallbackFamily::Window(RawWindowCallback::CloseRequested),
    ))?;
    intake.submit(raw(
        2,
        RawCallbackFamily::Display(RawDisplayCallback::Detached { display: 9 }),
    ))?;
    intake.submit(raw(
        3,
        RawCallbackFamily::Lifecycle(RawLifecycleCallback::Started),
    ))?;
    intake.submit(raw(
        4,
        RawCallbackFamily::Lifecycle(RawLifecycleCallback::Paused),
    ))?;
    intake.submit(raw(
        5,
        RawCallbackFamily::Lifecycle(RawLifecycleCallback::Terminating),
    ))?;
    intake.submit(raw(
        6,
        RawCallbackFamily::PresentationFeedback(RawPresentationFeedback::Opportunity {
            interval: Duration::from_nanos(8_333_333),
        }),
    ))?;
    intake.submit(raw(
        7,
        RawCallbackFamily::PresentationFeedback(RawPresentationFeedback::Presented {
            request: 18,
            interval: Duration::from_nanos(8_333_333),
        }),
    ))?;
    intake.submit(raw(
        8,
        RawCallbackFamily::PresentationFeedback(RawPresentationFeedback::ResourcesInvalidated),
    ))?;

    let mut events = Vec::new();
    let report = drain.drain(|callback| events.push(callback.event));
    assert_eq!(report.delivered, 8);
    assert_eq!(report.rejected, 0);
    assert_eq!(
        events,
        vec![
            NormalizedEvent::Window(WindowEvent::CloseRequested),
            NormalizedEvent::Display(DisplayEvent::Detached {
                display: DisplayId::new(9),
            }),
            NormalizedEvent::Lifecycle(LifecycleEvent::Started),
            NormalizedEvent::Lifecycle(LifecycleEvent::Paused),
            NormalizedEvent::Lifecycle(LifecycleEvent::Terminating),
            NormalizedEvent::PresentationFeedback(PresentationFeedback::Opportunity(
                FrameInstant {
                    monotonic_ns: 6,
                    interval: Duration::from_nanos(8_333_333),
                },
            )),
            NormalizedEvent::PresentationFeedback(PresentationFeedback::Presented {
                request: PlatformRequestId::new(18),
                instant: FrameInstant {
                    monotonic_ns: 7,
                    interval: Duration::from_nanos(8_333_333),
                },
            }),
            NormalizedEvent::PresentationFeedback(PresentationFeedback::ResourcesInvalidated),
        ]
    );
    Ok(())
}

#[test]
fn retrospective_presented_scanout_before_input_timestamp_is_accepted() -> Result<(), OxyError> {
    let (mut drain, intake) = intake_for(8, 6)?;

    intake.submit(key_callback(100, 1))?;
    intake.submit(presented_callback(95, 41))?;

    let mut callbacks = Vec::new();
    let report = drain.drain(|callback| callbacks.push(callback));
    assert_eq!(report.delivered, 2);
    assert_eq!(report.rejected, 0);
    assert_eq!(callbacks.len(), 2);
    assert_eq!(callbacks[0].monotonic_ns, 100);
    assert_eq!(callbacks[1].monotonic_ns, 95);
    assert_eq!(
        callbacks[0].event,
        NormalizedEvent::Input(InputEvent::Key(KeyEvent {
            physical_key: 1,
            logical_key: 2,
            action: KeyAction::Down,
            modifiers: 0,
        }))
    );
    assert_eq!(
        callbacks[1].event,
        NormalizedEvent::PresentationFeedback(PresentationFeedback::Presented {
            request: PlatformRequestId::new(41),
            instant: FrameInstant {
                monotonic_ns: 95,
                interval: Duration::from_nanos(8_333_333),
            },
        })
    );
    Ok(())
}

#[test]
fn pipelined_opportunity_before_earlier_presented_scanout_is_accepted() -> Result<(), OxyError> {
    let (mut drain, intake) = intake_for(8, 7)?;

    intake.submit(opportunity_callback(110))?;
    intake.submit(presented_callback(100, 42))?;

    let mut callbacks = Vec::new();
    let report = drain.drain(|callback| callbacks.push(callback));
    assert_eq!(report.delivered, 2);
    assert_eq!(report.rejected, 0);
    assert_eq!(callbacks.len(), 2);
    assert_eq!(
        callbacks[0].event,
        NormalizedEvent::PresentationFeedback(PresentationFeedback::Opportunity(FrameInstant {
            monotonic_ns: 110,
            interval: Duration::from_nanos(8_333_333),
        }))
    );
    assert_eq!(
        callbacks[1].event,
        NormalizedEvent::PresentationFeedback(PresentationFeedback::Presented {
            request: PlatformRequestId::new(42),
            instant: FrameInstant {
                monotonic_ns: 100,
                interval: Duration::from_nanos(8_333_333),
            },
        })
    );
    Ok(())
}

#[test]
fn backwards_presentation_state_timestamps_are_rejected_without_advancing_watermark()
-> Result<(), OxyError> {
    let (mut drain, intake) = intake_for(8, 8)?;

    intake.submit(presented_callback(100, 50))?;
    assert_eq!(
        intake.submit(presented_callback(90, 51)),
        Err(OxyError::InvalidInput)
    );
    assert_eq!(
        intake.submit(raw(
            95,
            RawCallbackFamily::PresentationFeedback(RawPresentationFeedback::SubmissionState {
                request: 52,
                state: PollState::Ready,
                interval: Duration::from_nanos(8_333_333),
            }),
        )),
        Err(OxyError::InvalidInput)
    );
    intake.submit(presented_callback(100, 53))?;

    assert_eq!(drain.queued_len(), 2);
    let report = drain.drain(|_callback| {});
    assert_eq!(report.delivered, 2);
    assert_eq!(report.rejected, 0);
    Ok(())
}

#[test]
fn invalid_numeric_input_is_rejected_before_entering_queue() -> Result<(), OxyError> {
    let (mut drain, intake) = intake_for(8, 2)?;

    let nan_pointer = raw(
        1,
        RawCallbackFamily::Input(RawInputCallback::Pointer(RawPointerEvent {
            pointer: 1,
            phase: PointerPhase::Move,
            x: f32::NAN,
            y: 2.0,
        })),
    );
    assert_eq!(intake.submit(nan_pointer), Err(OxyError::InvalidInput));

    let infinite_scroll = raw(
        1,
        RawCallbackFamily::Input(RawInputCallback::Scroll(RawScrollEvent {
            x: f32::INFINITY,
            y: 0.0,
            source: ScrollSource::Wheel,
        })),
    );
    assert_eq!(intake.submit(infinite_scroll), Err(OxyError::InvalidInput));

    let negative_window = raw(
        1,
        RawCallbackFamily::Window(RawWindowCallback::MetricsChanged(RawWindowMetrics {
            width: -1.0,
            height: 10.0,
            device_pixel_ratio: 1.0,
        })),
    );
    assert_eq!(intake.submit(negative_window), Err(OxyError::InvalidInput));

    let zero_ratio = raw(
        1,
        RawCallbackFamily::Display(RawDisplayCallback::MetricsChanged(RawDisplayMetrics {
            display: 1,
            width: 10.0,
            height: 10.0,
            device_pixel_ratio: 0.0,
        })),
    );
    assert_eq!(intake.submit(zero_ratio), Err(OxyError::InvalidInput));

    let mut invalid_rect_transaction = raw_ime_transaction(1, "abc".to_owned());
    invalid_rect_transaction.candidate_rect.size.height = f32::NEG_INFINITY;
    assert_eq!(
        intake.submit(raw(
            1,
            RawCallbackFamily::Input(RawInputCallback::ImeTransaction(invalid_rect_transaction,)),
        )),
        Err(OxyError::InvalidInput)
    );

    assert_eq!(drain.queued_len(), 0);
    let report = drain.drain(|_callback| {});
    assert_eq!(report.delivered, 0);
    assert_eq!(report.rejected, 0);
    Ok(())
}

#[test]
fn nonmonotonic_timestamps_and_ime_generations_are_rejected() -> Result<(), OxyError> {
    let (mut drain, intake) = intake_for(8, 3)?;

    intake.submit(raw(
        10,
        RawCallbackFamily::Input(RawInputCallback::Key(RawKeyEvent {
            physical_key: 1,
            logical_key: 2,
            action: KeyAction::Down,
            modifiers: 0,
        })),
    ))?;
    let regressed_key = raw(
        9,
        RawCallbackFamily::Input(RawInputCallback::Key(RawKeyEvent {
            physical_key: 3,
            logical_key: 4,
            action: KeyAction::Down,
            modifiers: 0,
        })),
    );
    assert_eq!(intake.submit(regressed_key), Err(OxyError::InvalidInput));
    assert_eq!(drain.queued_len(), 1);

    intake.submit(raw(
        10,
        RawCallbackFamily::Input(RawInputCallback::ImeTransaction(raw_ime_transaction(
            2,
            "abc".to_owned(),
        ))),
    ))?;
    let repeated_transaction = raw(
        10,
        RawCallbackFamily::Input(RawInputCallback::ImeTransaction(raw_ime_transaction(
            2,
            "def".to_owned(),
        ))),
    );
    assert_eq!(
        intake.submit(repeated_transaction),
        Err(OxyError::InvalidInput)
    );
    assert_eq!(drain.queued_len(), 2);

    intake.submit(raw(
        10,
        RawCallbackFamily::Input(RawInputCallback::ImeQuery(raw_ime_query(4))),
    ))?;
    let regressed_query = raw(
        10,
        RawCallbackFamily::Input(RawInputCallback::ImeQuery(raw_ime_query(3))),
    );
    assert_eq!(intake.submit(regressed_query), Err(OxyError::InvalidInput));
    assert_eq!(drain.queued_len(), 3);

    let report = drain.drain(|_callback| {});
    assert_eq!(report.delivered, 3);
    assert_eq!(report.rejected, 0);
    Ok(())
}

#[test]
fn invalid_text_ranges_and_payload_bounds_are_rejected() -> Result<(), OxyError> {
    let (drain, intake) = intake_for(8, 4)?;

    let mut reversed_range_transaction = raw_ime_transaction(1, "abc".to_owned());
    reversed_range_transaction.selection.range = logical_range(3, 1);
    assert_eq!(
        intake.submit(raw(
            1,
            RawCallbackFamily::Input(RawInputCallback::ImeTransaction(reversed_range_transaction,)),
        )),
        Err(OxyError::InvalidInput)
    );

    let mut mixed_unit_transaction = raw_ime_transaction(1, "abc".to_owned());
    mixed_unit_transaction.selection.range.end = TextIndex::Utf8Bytes(3);
    assert_eq!(
        intake.submit(raw(
            1,
            RawCallbackFamily::Input(RawInputCallback::ImeTransaction(mixed_unit_transaction,)),
        )),
        Err(OxyError::InvalidInput)
    );

    let oversized_text_transaction = raw_ime_transaction(1, "a".repeat(MAX_IME_TEXT_BYTES + 1));
    assert_eq!(
        intake.submit(raw(
            1,
            RawCallbackFamily::Input(RawInputCallback::ImeTransaction(oversized_text_transaction,)),
        )),
        Err(OxyError::InvalidInput)
    );

    let mut oversized_segments_result = raw_ime_query_result(1);
    oversized_segments_result.segments = vec![
        ImeTextSegment {
            range: logical_range(0, 1),
            attributes: 0,
        };
        MAX_IME_SEGMENTS + 1
    ];
    assert_eq!(
        intake.submit(raw(
            1,
            RawCallbackFamily::Input(RawInputCallback::ImeQueryResult(oversized_segments_result,)),
        )),
        Err(OxyError::InvalidInput)
    );

    assert_eq!(drain.queued_len(), 0);
    Ok(())
}
