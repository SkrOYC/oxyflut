//! Behavioral conformance tests for the deterministic null substrate.

use std::sync::{Arc, Mutex, MutexGuard};

use oxyflut_substrate::{
    AlphaType, Color, ColorSpace, DisplayEpoch, FrameGeneration, FrameOpportunity, GenerationKind,
    HeadlessMetrics, ImeRequest, ImeRequestKind, ImeResponse, ImeResponseStatus, ImeTextSegment,
    MAX_CALLBACK_PAYLOAD_BYTES, MAX_CALLBACK_SEGMENTS, NativeTextIndexUnit, NativeTextRange,
    NullError, NullPlatformServiceState, NullSubstrate, NullView, Paint, PaintSource, Path,
    PixelFormat, PixelSize, PlatformEvent, PlatformService, Point, PresentationStatus,
    RecoveryFault, RecoveryRequest, Rect, ResourceGeneration, SceneBuilder, SemanticsActionResult,
    SemanticsNode, SemanticsTextSegment, Size, Submission, SubstrateAdapter, SubstrateEvents,
    SubstrateText, TextAffinity, TextIndex, TextIndexUnit, TextLayoutGeneration, TextRange,
    TextStyleRun, Transform, ViewGeneration, ViewMetrics,
};

#[derive(Clone, Debug, PartialEq)]
enum ObservedPlatformEvent {
    Pointer,
    Key,
    Ime {
        transaction: u64,
        text: String,
        segments: usize,
    },
    ImeRequest(ImeRequest),
    Lifecycle,
}

#[derive(Clone, Debug, Default)]
struct EventRecord {
    frame_opportunities: Vec<FrameOpportunity>,
    presentations: Vec<(
        ViewGeneration,
        FrameGeneration,
        Option<u64>,
        PresentationStatus,
    )>,
    platform_events: Vec<ObservedPlatformEvent>,
    platform_responses: Vec<(u64, u32, Vec<u8>)>,
    semantics_actions: Vec<(u64, ViewGeneration, u64, u32, Vec<u8>)>,
    wake_count: usize,
}

#[derive(Clone, Default)]
struct TestEvents {
    inner: Arc<Mutex<EventRecord>>,
}

impl TestEvents {
    fn locked(&self) -> MutexGuard<'_, EventRecord> {
        match self.inner.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn snapshot(&self) -> EventRecord {
        self.locked().clone()
    }
}

impl SubstrateEvents<NullError> for TestEvents {
    fn frame_opportunity(&mut self, opportunity: FrameOpportunity) -> Result<(), NullError> {
        self.locked().frame_opportunities.push(opportunity);
        Ok(())
    }

    fn presented(
        &mut self,
        view: ViewGeneration,
        frame: FrameGeneration,
        presentation_ns: Option<u64>,
        status: PresentationStatus,
    ) -> Result<(), NullError> {
        self.locked()
            .presentations
            .push((view, frame, presentation_ns, status));
        Ok(())
    }

    fn platform_event(
        &mut self,
        _view: ViewGeneration,
        event: PlatformEvent<'_>,
    ) -> Result<(), NullError> {
        let observed = match event {
            PlatformEvent::Pointer { .. } => ObservedPlatformEvent::Pointer,
            PlatformEvent::Key { .. } => ObservedPlatformEvent::Key,
            PlatformEvent::Ime {
                transaction,
                segments,
                text,
                ..
            } => ObservedPlatformEvent::Ime {
                transaction,
                text: text.to_owned(),
                segments: segments.len(),
            },
            PlatformEvent::ImeRequest(request) => ObservedPlatformEvent::ImeRequest(request),
            PlatformEvent::Lifecycle { .. } => ObservedPlatformEvent::Lifecycle,
        };
        self.locked().platform_events.push(observed);
        Ok(())
    }

    fn platform_response(
        &mut self,
        request_generation: u64,
        status: u32,
        callback_scoped_payload: &[u8],
    ) -> Result<(), NullError> {
        self.locked().platform_responses.push((
            request_generation,
            status,
            callback_scoped_payload.to_vec(),
        ));
        Ok(())
    }

    fn semantics_action(
        &mut self,
        request_generation: u64,
        view: ViewGeneration,
        node_generation: u64,
        action: u32,
        callback_scoped_payload: &[u8],
    ) -> Result<(), NullError> {
        self.locked().semantics_actions.push((
            request_generation,
            view,
            node_generation,
            action,
            callback_scoped_payload.to_vec(),
        ));
        Ok(())
    }

    fn wake_host(&self) -> Result<(), NullError> {
        self.locked().wake_count += 1;
        Ok(())
    }
}

fn view_metrics() -> ViewMetrics {
    ViewMetrics {
        logical_size: Size {
            width: 640.0,
            height: 480.0,
        },
        device_pixel_ratio: 1.0,
        display_id: 7,
    }
}

fn setup() -> Result<(NullSubstrate, TestEvents, NullView), NullError> {
    let mut substrate = NullSubstrate::new();
    let events = TestEvents::default();
    substrate.install_events(Box::new(events.clone()))?;
    let view = substrate.create_view(ViewGeneration(1), view_metrics())?;
    Ok((substrate, events, view))
}

fn setup_with_capacity(
    capacity: usize,
) -> Result<(NullSubstrate, TestEvents, NullView), NullError> {
    let mut substrate = NullSubstrate::with_queue_capacity(capacity)?;
    let events = TestEvents::default();
    substrate.install_events(Box::new(events.clone()))?;
    let view = substrate.create_view(ViewGeneration(1), view_metrics())?;
    Ok((substrate, events, view))
}

fn identity_transform() -> Transform {
    Transform([
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ])
}

fn translation_transform(x: f32, y: f32) -> Transform {
    Transform([
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, 0.0, 1.0,
    ])
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect {
        origin: Point { x, y },
        size: Size { width, height },
    }
}

fn solid_paint(red: f32, green: f32, blue: f32, alpha: f32) -> Paint {
    Paint {
        source: PaintSource::Solid(Color {
            red,
            green,
            blue,
            alpha,
        }),
        effect: None,
        blend_mode: 0,
    }
}

fn empty_scene(substrate: &mut NullSubstrate) -> Result<oxyflut_substrate::NullScene, NullError> {
    substrate.create_scene_builder()?.build()
}

fn frame_opportunity(sequence: u64) -> FrameOpportunity {
    FrameOpportunity {
        view: ViewGeneration(1),
        display_epoch: DisplayEpoch(1),
        monotonic_ns: sequence,
        target_ns: sequence + 8,
        interval_ns: 8,
    }
}

#[test]
fn view_frame_texture_and_owner_guards_are_structured() -> Result<(), NullError> {
    let mut uninstalled = NullSubstrate::new();
    assert!(matches!(
        uninstalled.create_view(ViewGeneration(1), view_metrics()),
        Err(NullError::EventsNotInstalled)
    ));

    let (mut substrate, events, mut view) = setup()?;
    assert!(matches!(
        substrate.install_events(Box::new(events)),
        Err(NullError::EventsAlreadyInstalled)
    ));
    assert!(matches!(
        substrate.create_view(ViewGeneration(0), view_metrics()),
        Err(NullError::InvalidGeneration {
            kind: GenerationKind::View,
            generation: 0,
        })
    ));
    assert!(matches!(
        substrate.create_view(ViewGeneration(1), view_metrics()),
        Err(NullError::DuplicateGeneration {
            kind: GenerationKind::View,
            generation: 1,
        })
    ));
    assert!(matches!(
        substrate.update_semantics(ViewGeneration(99), &[], &[]),
        Err(NullError::UnknownGeneration {
            kind: GenerationKind::View,
            generation: 99,
        })
    ));
    let mut invalid_metrics = view_metrics();
    invalid_metrics.device_pixel_ratio = f32::NAN;
    assert!(matches!(
        substrate.create_view(ViewGeneration(3), invalid_metrics),
        Err(NullError::InvalidMetrics)
    ));
    let mut updated_metrics = view_metrics();
    updated_metrics.device_pixel_ratio = 2.0;
    substrate.update_view_metrics(&mut view, updated_metrics)?;
    assert_eq!(view.metrics(), updated_metrics);

    let mut second_view = substrate.create_view(ViewGeneration(2), view_metrics())?;
    let scene = empty_scene(&mut substrate)?;
    let mismatched = substrate.submit(
        &mut second_view,
        &scene,
        Submission {
            view: ViewGeneration(1),
            frame: FrameGeneration(1),
            target_ns: 10,
        },
    );
    assert!(matches!(
        mismatched,
        Err(NullError::GenerationMismatch {
            kind: GenerationKind::View,
            expected: 1,
            actual: 2,
        })
    ));

    let (foreign_substrate, _foreign_events, mut foreign_view) = setup()?;
    let foreign = substrate.submit(
        &mut foreign_view,
        &scene,
        Submission {
            view: ViewGeneration(1),
            frame: FrameGeneration(1),
            target_ns: 10,
        },
    );
    assert!(matches!(foreign, Err(NullError::ForeignView)));
    foreign_substrate.check_compatibility()?;

    assert!(matches!(
        substrate.submit(
            &mut view,
            &scene,
            Submission {
                view: ViewGeneration(1),
                frame: FrameGeneration(0),
                target_ns: 10,
            },
        ),
        Err(NullError::InvalidGeneration {
            kind: GenerationKind::Frame,
            generation: 0,
        })
    ));
    substrate.submit(
        &mut view,
        &scene,
        Submission {
            view: ViewGeneration(1),
            frame: FrameGeneration(10),
            target_ns: 10,
        },
    )?;
    assert!(matches!(
        substrate.submit(
            &mut view,
            &scene,
            Submission {
                view: ViewGeneration(1),
                frame: FrameGeneration(10),
                target_ns: 10,
            },
        ),
        Err(NullError::DuplicateGeneration {
            kind: GenerationKind::Frame,
            generation: 10,
        })
    ));
    assert!(matches!(
        substrate.submit(
            &mut view,
            &scene,
            Submission {
                view: ViewGeneration(1),
                frame: FrameGeneration(5),
                target_ns: 10,
            },
        ),
        Err(NullError::StaleGeneration {
            kind: GenerationKind::Frame,
            generation: 5,
        })
    ));

    let size = PixelSize {
        width: 2,
        height: 2,
    };
    assert!(matches!(
        substrate.realize_texture(ResourceGeneration(0), size, PixelFormat::Rgba8888, &[0; 16]),
        Err(NullError::InvalidGeneration {
            kind: GenerationKind::Resource,
            generation: 0,
        })
    ));
    assert!(matches!(
        substrate.realize_texture(
            ResourceGeneration(8),
            PixelSize {
                width: 0,
                height: 2,
            },
            PixelFormat::Rgba8888,
            &[],
        ),
        Err(NullError::InvalidTextureDimensions {
            width: 0,
            height: 2
        })
    ));
    assert!(matches!(
        substrate.realize_texture(ResourceGeneration(8), size, PixelFormat::Rgba8888, &[0; 15]),
        Err(NullError::InvalidTextureLength {
            expected: 16,
            actual: 15,
        })
    ));
    assert!(matches!(
        substrate.realize_texture(
            ResourceGeneration(9),
            PixelSize {
                width: u32::MAX,
                height: u32::MAX,
            },
            PixelFormat::Rgba8888,
            &[],
        ),
        Err(NullError::InvalidTextureDimensions {
            width: u32::MAX,
            height: u32::MAX,
        })
    ));
    let texture =
        substrate.realize_texture(ResourceGeneration(8), size, PixelFormat::Rgba8888, &[7; 16])?;
    assert_eq!(texture.size(), size);
    assert!(matches!(
        substrate.realize_texture(ResourceGeneration(8), size, PixelFormat::Rgba8888, &[0; 16]),
        Err(NullError::DuplicateGeneration {
            kind: GenerationKind::Resource,
            generation: 8,
        })
    ));
    Ok(())
}

#[test]
fn callback_intake_is_bounded_queued_and_coalesces_wakeups() -> Result<(), NullError> {
    assert!(matches!(
        NullSubstrate::with_queue_capacity(0),
        Err(NullError::QueueCapacityInvalid)
    ));
    let (mut substrate, events, _view) = setup_with_capacity(2)?;
    substrate.inject_frame_opportunity(frame_opportunity(1))?;
    substrate.inject_frame_opportunity(frame_opportunity(2))?;
    assert!(matches!(
        substrate.inject_frame_opportunity(frame_opportunity(3)),
        Err(NullError::QueueSaturated { capacity: 2 })
    ));
    assert_eq!(substrate.host_queue_len(), 2);
    assert_eq!(events.snapshot().wake_count, 1);
    assert!(events.snapshot().frame_opportunities.is_empty());

    substrate.pump_host_tasks(10)?;
    let snapshot = events.snapshot();
    assert_eq!(snapshot.wake_count, 1);
    assert_eq!(snapshot.frame_opportunities.len(), 2);
    assert_eq!(snapshot.frame_opportunities[0], frame_opportunity(1));
    assert_eq!(snapshot.frame_opportunities[1], frame_opportunity(2));
    assert_eq!(substrate.host_queue_len(), 0);
    Ok(())
}

#[test]
fn scene_records_operations_and_headless_rendering_is_deterministic() -> Result<(), NullError> {
    let (mut substrate, _events, _view) = setup()?;
    let empty = empty_scene(&mut substrate)?;
    let texture = substrate.realize_texture(
        ResourceGeneration(3),
        PixelSize {
            width: 1,
            height: 1,
        },
        PixelFormat::Rgba8888,
        &[255, 255, 255, 255],
    )?;
    let text = "hi";
    let text_len = u32::try_from(text.len()).map_err(|_| NullError::TextTooLarge)?;
    let run = TextStyleRun {
        start_utf8: 0,
        end_utf8: text_len,
        font_family: "test".to_owned(),
        locale: "en".to_owned(),
        font_size: 10.0,
        color: Color {
            red: 0.0,
            green: 0.0,
            blue: 0.0,
            alpha: 1.0,
        },
    };
    let paragraph = substrate.text().layout_paragraph(&[run], text, 100.0)?;

    let mut builder = substrate.create_scene_builder()?;
    assert!(matches!(
        builder.restore(),
        Err(NullError::RestoreWithoutSave)
    ));
    assert!(matches!(
        builder.end_layer(),
        Err(NullError::EndLayerWithoutLayer)
    ));
    builder.save()?;
    builder.transform(translation_transform(1.0, 1.0))?;
    builder.clip_rect(rect(-1.0, -1.0, 5.0, 5.0))?;
    let path = Path {
        verbs: vec![0, 1, 2],
        points: vec![
            Point { x: -1.0, y: -1.0 },
            Point { x: 4.0, y: -1.0 },
            Point { x: 4.0, y: 4.0 },
        ],
        fill_rule: 0,
    };
    builder.clip_path(&path)?;
    let red = solid_paint(1.0, 0.0, 0.0, 1.0);
    builder.draw_rect(rect(0.0, 0.0, 2.0, 2.0), &red)?;
    builder.draw_path(&path, &red)?;
    builder.draw_texture(&texture, rect(0.0, 0.0, 1.0, 1.0), &red)?;
    builder.draw_picture(&empty, identity_transform())?;
    builder.draw_paragraph(&paragraph, Point { x: 0.0, y: 0.0 })?;
    builder.begin_layer(rect(0.0, 0.0, 4.0, 4.0), &red)?;
    builder.end_layer()?;
    builder.restore()?;
    let scene = builder.build()?;
    assert_eq!(scene.operation_count(), 7);

    let metrics = HeadlessMetrics {
        logical_size: Size {
            width: 4.0,
            height: 4.0,
        },
        physical_size: PixelSize {
            width: 4,
            height: 4,
        },
        device_pixel_ratio: 1.0,
    };
    let mut output = vec![0_u8; 64];
    let descriptor = substrate.render_headless(&scene, metrics, &mut output)?;
    assert_eq!(descriptor.width, 4);
    assert_eq!(descriptor.height, 4);
    assert_eq!(descriptor.row_bytes, 16);
    assert_eq!(descriptor.pixel_format, PixelFormat::Rgba8888);
    assert_eq!(descriptor.alpha_type, AlphaType::Premultiplied);
    assert_eq!(descriptor.color_space, ColorSpace::Srgb);
    let raster_len = usize::try_from(descriptor.row_bytes * descriptor.height)
        .map_err(|_| NullError::InternalInconsistency)?;
    assert_eq!(raster_len, output.len());

    let pixel_at = |x: usize, y: usize| {
        let offset = (y * 4 + x) * 4;
        [
            output[offset],
            output[offset + 1],
            output[offset + 2],
            output[offset + 3],
        ]
    };
    assert_eq!(pixel_at(0, 0), [0, 0, 0, 0]);
    assert_eq!(pixel_at(1, 1), [255, 0, 0, 255]);
    assert_eq!(pixel_at(2, 2), [255, 0, 0, 255]);
    assert_eq!(pixel_at(3, 3), [0, 0, 0, 0]);
    Ok(())
}

#[test]
fn headless_metrics_and_output_space_are_validated() -> Result<(), NullError> {
    let mut substrate = NullSubstrate::new();
    let scene = substrate.create_scene_builder()?.build()?;
    let metrics = HeadlessMetrics {
        logical_size: Size {
            width: 2.5,
            height: 1.5,
        },
        physical_size: PixelSize {
            width: 3,
            height: 2,
        },
        device_pixel_ratio: 1.0,
    };
    let mut output = vec![0_u8; 24];
    let descriptor = substrate.render_headless(&scene, metrics, &mut output)?;
    assert_eq!(descriptor.row_bytes, 12);

    let mut inconsistent = metrics;
    inconsistent.physical_size.width = 2;
    assert!(matches!(
        substrate.render_headless(&scene, inconsistent, &mut output),
        Err(NullError::InvalidHeadlessMetrics)
    ));
    let mut nan_ratio = metrics;
    nan_ratio.device_pixel_ratio = f32::NAN;
    assert!(matches!(
        substrate.render_headless(&scene, nan_ratio, &mut output),
        Err(NullError::InvalidHeadlessMetrics)
    ));
    let mut negative = metrics;
    negative.logical_size.width = -2.5;
    assert!(matches!(
        substrate.render_headless(&scene, negative, &mut output),
        Err(NullError::InvalidHeadlessMetrics)
    ));
    let mut short_output = vec![0_u8; 23];
    assert!(matches!(
        substrate.render_headless(&scene, metrics, &mut short_output),
        Err(NullError::OutputTooSmall {
            required: 24,
            actual: 23,
        })
    ));
    Ok(())
}

#[test]
fn scene_validation_rejects_invalid_state_paint_geometry_and_open_layers() -> Result<(), NullError>
{
    let mut substrate = NullSubstrate::new();
    let mut builder = substrate.create_scene_builder()?;
    let mut invalid_transform = identity_transform();
    invalid_transform.0[0] = f32::NAN;
    assert!(matches!(
        builder.transform(invalid_transform),
        Err(NullError::InvalidTransform)
    ));
    assert!(matches!(
        builder.clip_rect(rect(0.0, 0.0, -1.0, 1.0)),
        Err(NullError::InvalidRect)
    ));
    let invalid_paint = solid_paint(1.0, 0.0, 0.0, 1.5);
    assert!(matches!(
        builder.draw_rect(rect(0.0, 0.0, 1.0, 1.0), &invalid_paint),
        Err(NullError::InvalidPaint)
    ));
    let valid_paint = solid_paint(1.0, 0.0, 0.0, 1.0);
    builder.begin_layer(rect(0.0, 0.0, 1.0, 1.0), &valid_paint)?;
    assert!(matches!(
        builder.build(),
        Err(NullError::UnfinishedLayers { depth: 1 })
    ));
    Ok(())
}

#[test]
fn clipping_alpha_and_nested_pictures_have_deterministic_test_pixels() -> Result<(), NullError> {
    let mut substrate = NullSubstrate::new();
    let metrics = |extent: u32| HeadlessMetrics {
        logical_size: Size {
            width: extent as f32,
            height: extent as f32,
        },
        physical_size: PixelSize {
            width: extent,
            height: extent,
        },
        device_pixel_ratio: 1.0,
    };

    let mut clipped_builder = substrate.create_scene_builder()?;
    clipped_builder.clip_rect(rect(1.0, 1.0, 2.0, 2.0))?;
    clipped_builder.draw_rect(rect(0.0, 0.0, 4.0, 4.0), &solid_paint(1.0, 0.0, 0.0, 1.0))?;
    let clipped_scene = clipped_builder.build()?;
    let mut clipped_output = vec![0_u8; 64];
    substrate.render_headless(&clipped_scene, metrics(4), &mut clipped_output)?;
    let clipped_pixel = |x: usize, y: usize| {
        let offset = (y * 4 + x) * 4;
        [
            clipped_output[offset],
            clipped_output[offset + 1],
            clipped_output[offset + 2],
            clipped_output[offset + 3],
        ]
    };
    assert_eq!(clipped_pixel(0, 0), [0, 0, 0, 0]);
    assert_eq!(clipped_pixel(1, 1), [255, 0, 0, 255]);
    assert_eq!(clipped_pixel(2, 2), [255, 0, 0, 255]);
    assert_eq!(clipped_pixel(3, 3), [0, 0, 0, 0]);

    let mut alpha_builder = substrate.create_scene_builder()?;
    alpha_builder.draw_rect(rect(0.0, 0.0, 1.0, 1.0), &solid_paint(1.0, 0.0, 0.0, 0.5))?;
    let alpha_scene = alpha_builder.build()?;
    let mut alpha_output = vec![0_u8; 4];
    substrate.render_headless(&alpha_scene, metrics(1), &mut alpha_output)?;
    assert_eq!(alpha_output, vec![128, 0, 0, 128]);

    let mut child_builder = substrate.create_scene_builder()?;
    child_builder.draw_rect(rect(0.0, 0.0, 1.0, 1.0), &solid_paint(0.0, 0.0, 1.0, 1.0))?;
    let child = child_builder.build()?;
    let mut parent_builder = substrate.create_scene_builder()?;
    parent_builder.draw_picture(&child, translation_transform(1.0, 1.0))?;
    let parent = parent_builder.build()?;
    let mut nested_output = vec![0_u8; 36];
    substrate.render_headless(&parent, metrics(3), &mut nested_output)?;
    let nested_pixel = |x: usize, y: usize| {
        let offset = (y * 3 + x) * 4;
        [
            nested_output[offset],
            nested_output[offset + 1],
            nested_output[offset + 2],
            nested_output[offset + 3],
        ]
    };
    assert_eq!(nested_pixel(0, 0), [0, 0, 0, 0]);
    assert_eq!(nested_pixel(1, 1), [0, 0, 255, 255]);
    Ok(())
}

#[test]
fn submission_acknowledgement_and_ordered_shutdown_are_exact() -> Result<(), NullError> {
    let (mut substrate, events, mut view) = setup()?;
    let scene = empty_scene(&mut substrate)?;
    let post_shutdown_scene = empty_scene(&mut substrate)?;
    substrate.submit(
        &mut view,
        &scene,
        Submission {
            view: ViewGeneration(1),
            frame: FrameGeneration(1),
            target_ns: 50,
        },
    )?;
    drop(scene);
    assert!(events.snapshot().presentations.is_empty());
    substrate.pump_host_tasks(70)?;
    assert_eq!(events.snapshot().presentations.len(), 1);
    assert_eq!(
        events.snapshot().presentations[0],
        (
            ViewGeneration(1),
            FrameGeneration(1),
            Some(70),
            PresentationStatus::Presented,
        )
    );
    substrate.pump_host_tasks(71)?;
    assert_eq!(events.snapshot().presentations.len(), 1);

    substrate.begin_shutdown()?;
    substrate.begin_shutdown()?;
    assert!(matches!(
        substrate.submit(
            &mut view,
            &post_shutdown_scene,
            Submission {
                view: ViewGeneration(1),
                frame: FrameGeneration(2),
                target_ns: 80,
            },
        ),
        Err(NullError::ShutdownStarted)
    ));
    substrate.drain(90)?;
    substrate.destroy_view(view)?;
    assert!(matches!(
        substrate.update_semantics(ViewGeneration(1), &[], &[]),
        Err(NullError::StaleGeneration {
            kind: GenerationKind::View,
            generation: 1,
        })
    ));
    assert!(matches!(
        substrate.create_view(ViewGeneration(4), view_metrics()),
        Err(NullError::ShutdownStarted)
    ));
    assert!(matches!(
        substrate.pump_host_tasks(100),
        Err(NullError::CallbacksDisabled)
    ));

    let (mut before_begin, _events, _view) = setup()?;
    assert!(matches!(
        before_begin.drain(10),
        Err(NullError::DrainBeforeShutdown)
    ));
    let (mut before_drain, _events, view) = setup()?;
    before_drain.begin_shutdown()?;
    assert!(matches!(
        before_drain.destroy_view(view),
        Err(NullError::DrainRequired)
    ));
    Ok(())
}

#[test]
fn drain_delivers_queued_work_and_expires_unacknowledged_requests() -> Result<(), NullError> {
    let (mut substrate, events, view) = setup()?;
    substrate.inject_semantics_action(50, ViewGeneration(1), 3, 7, b"semantics")?;
    substrate.inject_ime_request(ViewGeneration(1), ime_request(51))?;
    substrate.request_platform_service(
        52,
        ViewGeneration(1),
        PlatformService::Message,
        b"service",
    )?;

    substrate.begin_shutdown()?;
    assert!(matches!(
        substrate.inject_frame_opportunity(frame_opportunity(9)),
        Err(NullError::ShutdownStarted)
    ));
    substrate.drain(100)?;
    substrate.drain(101)?;
    let snapshot = events.snapshot();
    assert_eq!(snapshot.semantics_actions.len(), 1);
    assert_eq!(snapshot.platform_events.len(), 1);
    assert_eq!(
        snapshot.platform_responses,
        vec![(52, 0, b"service".to_vec())]
    );
    assert_eq!(
        substrate.platform_service_state(52),
        Some((
            PlatformService::Message,
            NullPlatformServiceState::Completed
        ))
    );
    assert!(matches!(
        substrate.respond_semantics_action(50, SemanticsActionResult::Accepted),
        Err(NullError::StaleGeneration {
            kind: GenerationKind::SemanticsRequest,
            generation: 50,
        })
    ));
    assert!(matches!(
        substrate.respond_ime_request(51, ImeResponseStatus::Cancelled, None),
        Err(NullError::StaleGeneration {
            kind: GenerationKind::ImeRequest,
            generation: 51,
        })
    ));
    substrate.destroy_view(view)?;
    Ok(())
}

fn test_semantics_node(
    generation: u64,
    selection: bool,
    attributed: bool,
    layout: Option<TextLayoutGeneration>,
) -> SemanticsNode {
    SemanticsNode {
        generation,
        role: 1,
        states: 0,
        actions: 1,
        value: String::new(),
        label: "label".to_owned(),
        accessible_name: "name".to_owned(),
        description: String::new(),
        hint: String::new(),
        help: String::new(),
        tooltip: String::new(),
        attributed_text: if attributed {
            vec![SemanticsTextSegment {
                range: TextRange {
                    start: TextIndex::Utf16Units(0),
                    end: TextIndex::Utf16Units(1),
                },
                attributes: 1,
            }]
        } else {
            Vec::new()
        },
        identifier: "node".to_owned(),
        bounds: rect(0.0, 0.0, 10.0, 10.0),
        transform: identity_transform(),
        traversal_children: Vec::new(),
        hit_test_children: Vec::new(),
        relations: Vec::new(),
        selection_utf16: if selection { Some((0, 1)) } else { None },
        text_layout: layout,
        scroll: None,
        heading_level: 0,
        text_direction: 0,
        language: "en".to_owned(),
        live_region: false,
        input_focus: false,
        accessibility_focus: false,
        hidden: false,
        disabled: false,
        secure_field: false,
    }
}

#[test]
fn semantics_updates_invariants_deletions_and_action_acknowledgements_work() -> Result<(), NullError>
{
    let (mut substrate, events, _view) = setup()?;
    let invalid_selection = test_semantics_node(1, true, false, None);
    assert!(matches!(
        substrate.update_semantics(ViewGeneration(1), &[invalid_selection], &[]),
        Err(NullError::SemanticsTextLayoutRequired { node_generation: 1 })
    ));
    let invalid_attributed = test_semantics_node(2, false, true, None);
    assert!(matches!(
        substrate.update_semantics(ViewGeneration(1), &[invalid_attributed], &[]),
        Err(NullError::SemanticsTextLayoutRequired { node_generation: 2 })
    ));
    assert_eq!(substrate.semantics_node_count(ViewGeneration(1))?, 0);

    let node = test_semantics_node(3, true, true, Some(TextLayoutGeneration(1)));
    substrate.update_semantics(ViewGeneration(1), &[node], &[])?;
    assert_eq!(substrate.semantics_node_count(ViewGeneration(1))?, 1);
    assert!(substrate.semantics_node(ViewGeneration(1), 3)?.is_some());
    let replacement = test_semantics_node(3, true, true, Some(TextLayoutGeneration(2)));
    assert!(matches!(
        substrate.update_semantics(ViewGeneration(1), &[replacement], &[]),
        Err(NullError::StaleGeneration {
            kind: GenerationKind::SemanticsNode,
            generation: 3,
        })
    ));

    substrate.inject_semantics_action(20, ViewGeneration(1), 3, 7, b"payload")?;
    assert!(events.snapshot().semantics_actions.is_empty());
    substrate.pump_host_tasks(11)?;
    assert_eq!(
        events.snapshot().semantics_actions,
        vec![(20, ViewGeneration(1), 3, 7, b"payload".to_vec())]
    );
    substrate.respond_semantics_action(20, SemanticsActionResult::Accepted)?;
    assert_eq!(
        substrate.semantics_action_result(20),
        Some(SemanticsActionResult::Accepted)
    );
    assert!(matches!(
        substrate.respond_semantics_action(20, SemanticsActionResult::Accepted),
        Err(NullError::DuplicateGeneration {
            kind: GenerationKind::SemanticsRequest,
            generation: 20,
        })
    ));
    assert!(matches!(
        substrate.respond_semantics_action(99, SemanticsActionResult::Accepted),
        Err(NullError::UnknownGeneration {
            kind: GenerationKind::SemanticsRequest,
            generation: 99,
        })
    ));

    substrate.update_semantics(ViewGeneration(1), &[], &[3])?;
    assert_eq!(substrate.semantics_node_count(ViewGeneration(1))?, 0);
    assert!(substrate.semantics_node(ViewGeneration(1), 3)?.is_none());
    assert!(matches!(
        substrate.update_semantics(ViewGeneration(1), &[], &[3]),
        Err(NullError::UnknownSemanticsNode { generation: 3 })
    ));
    Ok(())
}

fn ime_request(generation: u64) -> ImeRequest {
    ImeRequest {
        generation,
        kind: ImeRequestKind::SurroundingText,
        native_index_unit: NativeTextIndexUnit::Utf16Units,
        range: Some(NativeTextRange { start: 0, end: 4 }),
        point: Point { x: 0.0, y: 0.0 },
        maximum_units: 32,
    }
}

fn ime_response<'a>(text: &'a str, segments: &'a [ImeTextSegment]) -> ImeResponse<'a> {
    ImeResponse {
        text_range: Some(NativeTextRange { start: 0, end: 1 }),
        selection: NativeTextRange { start: 0, end: 0 },
        marked: None,
        text_rect: rect(0.0, 0.0, 4.0, 8.0),
        character_index: Some(0),
        input_context: 1,
        sensitive_field: false,
        text,
        segments,
    }
}

#[test]
fn ime_platform_event_payloads_are_copied_into_the_host_queue() -> Result<(), NullError> {
    let (mut substrate, events, _view) = setup()?;
    let segments = [ImeTextSegment {
        range: NativeTextRange { start: 0, end: 1 },
        attributes: 3,
    }];
    let event = PlatformEvent::Ime {
        transaction: 9,
        kind: 2,
        native_index_unit: NativeTextIndexUnit::Utf8Bytes,
        replacement: Some(NativeTextRange { start: 0, end: 1 }),
        selection: NativeTextRange { start: 1, end: 1 },
        marked: Some(NativeTextRange { start: 0, end: 1 }),
        candidate_rect: rect(1.0, 2.0, 3.0, 4.0),
        action: 5,
        input_context: 6,
        sensitive_field: true,
        segments: &segments,
        text: "composed",
    };
    substrate.inject_platform_event(ViewGeneration(1), &event)?;
    assert!(events.snapshot().platform_events.is_empty());
    substrate.pump_host_tasks(30)?;
    assert_eq!(
        events.snapshot().platform_events,
        vec![ObservedPlatformEvent::Ime {
            transaction: 9,
            text: "composed".to_owned(),
            segments: 1,
        }]
    );
    Ok(())
}

#[test]
fn ime_requests_are_delivered_and_response_pairing_is_exactly_once() -> Result<(), NullError> {
    let (mut substrate, events, _view) = setup()?;
    substrate.inject_ime_request(ViewGeneration(1), ime_request(30))?;
    assert!(events.snapshot().platform_events.is_empty());
    substrate.pump_host_tasks(12)?;
    let snapshot = events.snapshot();
    assert_eq!(snapshot.platform_events.len(), 1);
    assert!(matches!(
        snapshot.platform_events.first(),
        Some(ObservedPlatformEvent::ImeRequest(request)) if request.generation == 30
    ));

    let segments = [];
    let response = ime_response("text", &segments);
    assert!(matches!(
        substrate.respond_ime_request(30, ImeResponseStatus::Ok, None),
        Err(NullError::ImeResponsePayloadMismatch {
            status: ImeResponseStatus::Ok,
            has_response: false,
        })
    ));
    substrate.respond_ime_request(30, ImeResponseStatus::Ok, Some(response))?;
    assert_eq!(
        substrate.ime_response_status(30),
        Some(ImeResponseStatus::Ok)
    );
    assert!(matches!(
        substrate.respond_ime_request(30, ImeResponseStatus::Ok, Some(response)),
        Err(NullError::DuplicateGeneration {
            kind: GenerationKind::ImeRequest,
            generation: 30,
        })
    ));

    let statuses = [
        (31, ImeResponseStatus::Stale),
        (32, ImeResponseStatus::InvalidRange),
        (33, ImeResponseStatus::Unsupported),
        (34, ImeResponseStatus::Cancelled),
    ];
    for (generation, status) in statuses {
        substrate.inject_ime_request(ViewGeneration(1), ime_request(generation))?;
        assert!(matches!(
            substrate.respond_ime_request(generation, status, Some(response)),
            Err(NullError::ImeResponsePayloadMismatch {
                status: current_status,
                has_response: true,
            }) if current_status == status
        ));
        substrate.respond_ime_request(generation, status, None)?;
        assert_eq!(substrate.ime_response_status(generation), Some(status));
        assert!(matches!(
            substrate.respond_ime_request(generation, status, None),
            Err(NullError::DuplicateGeneration {
                kind: GenerationKind::ImeRequest,
                generation: current_generation,
            }) if current_generation == generation
        ));
    }
    Ok(())
}

#[test]
fn platform_services_complete_or_cancel_deterministically() -> Result<(), NullError> {
    let (mut substrate, events, _view) = setup()?;
    substrate.request_platform_service(40, ViewGeneration(1), PlatformService::Dialog, b"abc")?;
    assert_eq!(
        substrate.platform_service_state(40),
        Some((PlatformService::Dialog, NullPlatformServiceState::Pending))
    );
    assert!(matches!(
        substrate.request_platform_service(40, ViewGeneration(1), PlatformService::Dialog, b"abc"),
        Err(NullError::DuplicateGeneration {
            kind: GenerationKind::PlatformServiceRequest,
            generation: 40,
        })
    ));
    substrate.pump_host_tasks(13)?;
    assert_eq!(
        events.snapshot().platform_responses,
        vec![(40, 0, b"abc".to_vec())]
    );
    assert_eq!(
        substrate.platform_service_state(40),
        Some((PlatformService::Dialog, NullPlatformServiceState::Completed))
    );

    substrate.request_platform_service(
        41,
        ViewGeneration(1),
        PlatformService::ClipboardRead,
        b"z",
    )?;
    substrate.cancel_platform_service(41)?;
    assert_eq!(
        substrate.platform_service_state(41),
        Some((
            PlatformService::ClipboardRead,
            NullPlatformServiceState::Cancelled,
        ))
    );
    substrate.pump_host_tasks(14)?;
    assert_eq!(events.snapshot().platform_responses.len(), 1);
    assert!(matches!(
        substrate.cancel_platform_service(41),
        Err(NullError::StaleGeneration {
            kind: GenerationKind::PlatformServiceRequest,
            generation: 41,
        })
    ));
    assert!(matches!(
        substrate.cancel_platform_service(99),
        Err(NullError::UnknownGeneration {
            kind: GenerationKind::PlatformServiceRequest,
            generation: 99,
        })
    ));

    let large_payload = vec![0_u8; MAX_CALLBACK_PAYLOAD_BYTES + 1];
    assert!(matches!(
        substrate.request_platform_service(
            42,
            ViewGeneration(1),
            PlatformService::Message,
            &large_payload,
        ),
        Err(NullError::PayloadTooLarge {
            maximum: MAX_CALLBACK_PAYLOAD_BYTES,
            actual,
        }) if actual == MAX_CALLBACK_PAYLOAD_BYTES + 1
    ));
    Ok(())
}

#[test]
fn recovery_validates_one_based_attempts_budgets_and_view_ownership() -> Result<(), NullError> {
    let (mut substrate, _events, mut view) = setup()?;
    let valid = RecoveryRequest {
        view: ViewGeneration(1),
        fault: RecoveryFault::SurfaceLoss,
        attempt: 1,
        deadline_ns: 100,
        transient_memory_cap_bytes: 1024,
    };
    let mut zero_attempt = valid;
    zero_attempt.attempt = 0;
    assert!(matches!(
        substrate.recover(&mut view, zero_attempt),
        Err(NullError::InvalidRecoveryAttempt { attempt: 0 })
    ));
    let mut zero_deadline = valid;
    zero_deadline.deadline_ns = 0;
    assert!(matches!(
        substrate.recover(&mut view, zero_deadline),
        Err(NullError::InvalidRecoveryDeadline)
    ));
    let mut zero_cap = valid;
    zero_cap.transient_memory_cap_bytes = 0;
    assert!(matches!(
        substrate.recover(&mut view, zero_cap),
        Err(NullError::InvalidRecoveryMemoryCap)
    ));
    let mut wrong_view = valid;
    wrong_view.view = ViewGeneration(2);
    assert!(matches!(
        substrate.recover(&mut view, wrong_view),
        Err(NullError::GenerationMismatch {
            kind: GenerationKind::View,
            expected: 2,
            actual: 1,
        })
    ));
    substrate.recover(&mut view, valid)?;
    assert_eq!(view.recovery_requests(), &[valid]);
    Ok(())
}

fn text_style_run(text: &str) -> Result<TextStyleRun, NullError> {
    let end = u32::try_from(text.len()).map_err(|_| NullError::TextTooLarge)?;
    Ok(TextStyleRun {
        start_utf8: 0,
        end_utf8: end,
        font_family: "test".to_owned(),
        locale: "en".to_owned(),
        font_size: 10.0,
        color: Color {
            red: 0.0,
            green: 0.0,
            blue: 0.0,
            alpha: 1.0,
        },
    })
}

fn assert_close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.001,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn deterministic_text_layout_exercises_geometry_hit_testing_and_conversion() -> Result<(), NullError>
{
    let mut substrate = NullSubstrate::new();
    assert!(matches!(
        substrate.text().register_font(&[]),
        Err(NullError::EmptyFont)
    ));
    let font = substrate.text().register_font(b"font bytes")?;
    assert_eq!(font, ResourceGeneration(1));
    assert_eq!(
        substrate.text().font_bytes(font),
        Some(b"font bytes".as_slice())
    );

    let text = "aé\nb";
    let run = text_style_run(text)?;
    let paragraph = substrate.text().layout_paragraph(&[run], text, 100.0)?;
    assert_eq!(paragraph.text(), text);
    assert_eq!(paragraph.scalar_count(), 4);
    assert_eq!(paragraph.line_count(), 2);
    assert_close(paragraph.width(), 12.0);
    assert_close(paragraph.height(), 24.0);

    let first_caret =
        substrate
            .text()
            .caret_rect(&paragraph, TextIndex::Logical(1), TextAffinity::Downstream)?;
    assert_close(first_caret.origin.x, 6.0);
    assert_close(first_caret.origin.y, 0.0);
    assert_close(first_caret.size.height, 12.0);
    let upstream_boundary_caret =
        substrate
            .text()
            .caret_rect(&paragraph, TextIndex::Logical(3), TextAffinity::Upstream)?;
    assert_close(upstream_boundary_caret.origin.x, 12.0);
    assert_close(upstream_boundary_caret.origin.y, 0.0);
    let downstream_boundary_caret =
        substrate
            .text()
            .caret_rect(&paragraph, TextIndex::Logical(3), TextAffinity::Downstream)?;
    assert_close(downstream_boundary_caret.origin.x, 0.0);
    assert_close(downstream_boundary_caret.origin.y, 12.0);

    let range = TextRange {
        start: TextIndex::Logical(0),
        end: TextIndex::Logical(4),
    };
    let mut one_slot = [rect(0.0, 0.0, 0.0, 0.0)];
    let required = substrate
        .text()
        .selection_rects(&paragraph, range, &mut one_slot)?;
    assert_eq!(required, 2);
    assert_close(one_slot[0].size.width, 12.0);
    let mut two_slots = [rect(0.0, 0.0, 0.0, 0.0); 2];
    let required = substrate
        .text()
        .selection_rects(&paragraph, range, &mut two_slots)?;
    assert_eq!(required, 2);
    assert_close(two_slots[0].origin.y, 0.0);
    assert_close(two_slots[1].origin.y, 12.0);
    assert_close(two_slots[1].size.width, 6.0);
    let inverted = TextRange {
        start: TextIndex::Logical(2),
        end: TextIndex::Logical(1),
    };
    assert!(matches!(
        substrate
            .text()
            .selection_rects(&paragraph, inverted, &mut two_slots),
        Err(NullError::InvalidTextRange)
    ));

    let first_hit = substrate
        .text()
        .hit_test(&paragraph, Point { x: 1.0, y: 1.0 })?;
    assert_eq!(first_hit.index, TextIndex::Logical(0));
    assert!(first_hit.inside);
    assert!(first_hit.grapheme_boundary);
    let second_hit = substrate
        .text()
        .hit_test(&paragraph, Point { x: 7.0, y: 1.0 })?;
    assert_eq!(second_hit.index, TextIndex::Logical(1));
    let outside_hit = substrate
        .text()
        .hit_test(&paragraph, Point { x: -1.0, y: 1.0 })?;
    assert!(!outside_hit.inside);
    assert_eq!(outside_hit.index, TextIndex::Logical(0));

    assert_eq!(
        substrate.text().convert_index(
            &paragraph,
            TextIndex::Utf8Bytes(1),
            TextIndexUnit::Logical,
        )?,
        TextIndex::Logical(1)
    );
    assert_eq!(
        substrate.text().convert_index(
            &paragraph,
            TextIndex::Logical(1),
            TextIndexUnit::Utf16Units,
        )?,
        TextIndex::Utf16Units(1)
    );
    assert_eq!(
        substrate.text().convert_index(
            &paragraph,
            TextIndex::Utf16Units(2),
            TextIndexUnit::Grapheme,
        )?,
        TextIndex::Grapheme(2)
    );
    assert_eq!(
        substrate.text().convert_index(
            &paragraph,
            TextIndex::Grapheme(1),
            TextIndexUnit::Utf8Bytes,
        )?,
        TextIndex::Utf8Bytes(1)
    );
    assert!(matches!(
        substrate
            .text()
            .convert_index(&paragraph, TextIndex::Utf8Bytes(2), TextIndexUnit::Logical,),
        Err(NullError::InvalidTextIndex)
    ));
    assert!(matches!(
        substrate
            .text()
            .convert_index(&paragraph, TextIndex::Logical(5), TextIndexUnit::Utf8Bytes,),
        Err(NullError::InvalidTextIndex)
    ));

    let non_bmp = "😀";
    let non_bmp_run = text_style_run(non_bmp)?;
    let non_bmp_paragraph = substrate
        .text()
        .layout_paragraph(&[non_bmp_run], non_bmp, 100.0)?;
    assert_eq!(non_bmp_paragraph.scalar_count(), 1);
    assert_eq!(
        substrate.text().convert_index(
            &non_bmp_paragraph,
            TextIndex::Logical(1),
            TextIndexUnit::Utf16Units,
        )?,
        TextIndex::Utf16Units(2)
    );
    assert_eq!(
        substrate.text().convert_index(
            &non_bmp_paragraph,
            TextIndex::Utf16Units(2),
            TextIndexUnit::Utf8Bytes,
        )?,
        TextIndex::Utf8Bytes(4)
    );

    let mut invalid_run = text_style_run("é")?;
    invalid_run.end_utf8 = 1;
    assert!(matches!(
        substrate
            .text()
            .layout_paragraph(&[invalid_run], "é", 100.0),
        Err(NullError::InvalidTextStyleRun)
    ));
    Ok(())
}

#[test]
fn newline_terminated_line_hit_testing_returns_pre_newline_boundary() -> Result<(), NullError> {
    let mut substrate = NullSubstrate::new();
    let text = "aé\nb";
    let run = text_style_run(text)?;
    let paragraph = substrate.text().layout_paragraph(&[run], text, 100.0)?;

    let past_first_line_end = substrate
        .text()
        .hit_test(&paragraph, Point { x: 50.0, y: 1.0 })?;
    assert_eq!(past_first_line_end.index, TextIndex::Logical(2));
    assert_eq!(past_first_line_end.affinity, TextAffinity::Upstream);

    let exact_first_line_end = substrate
        .text()
        .hit_test(&paragraph, Point { x: 12.0, y: 1.0 })?;
    assert_eq!(exact_first_line_end.index, TextIndex::Logical(2));
    assert_eq!(exact_first_line_end.affinity, TextAffinity::Upstream);

    let second_line_start = substrate
        .text()
        .hit_test(&paragraph, Point { x: 1.0, y: 13.0 })?;
    assert_eq!(second_line_start.index, TextIndex::Logical(3));
    assert_eq!(second_line_start.affinity, TextAffinity::Downstream);

    let past_final_line_end = substrate
        .text()
        .hit_test(&paragraph, Point { x: 50.0, y: 13.0 })?;
    assert_eq!(past_final_line_end.index, TextIndex::Logical(4));
    assert_eq!(past_final_line_end.affinity, TextAffinity::Upstream);

    let pre_newline_caret =
        substrate
            .text()
            .caret_rect(&paragraph, TextIndex::Logical(2), TextAffinity::Upstream)?;
    assert_close(pre_newline_caret.origin.x, 12.0);
    assert_close(pre_newline_caret.origin.y, 0.0);

    let wrapped_text = "abcd";
    let wrapped_run = text_style_run(wrapped_text)?;
    let wrapped_paragraph =
        substrate
            .text()
            .layout_paragraph(&[wrapped_run], wrapped_text, 13.0)?;
    assert_eq!(wrapped_paragraph.line_count(), 2);
    let past_wrapped_line_end = substrate
        .text()
        .hit_test(&wrapped_paragraph, Point { x: 50.0, y: 1.0 })?;
    assert_eq!(past_wrapped_line_end.index, TextIndex::Logical(2));
    assert_eq!(past_wrapped_line_end.affinity, TextAffinity::Upstream);
    Ok(())
}

#[test]
fn semantics_node_generation_zero_is_rejected_before_mutation() -> Result<(), NullError> {
    let (mut substrate, _events, _view) = setup()?;
    let zero_node = test_semantics_node(0, false, false, None);
    assert!(matches!(
        substrate.update_semantics(ViewGeneration(1), &[zero_node], &[]),
        Err(NullError::InvalidGeneration {
            kind: GenerationKind::SemanticsNode,
            generation: 0,
        })
    ));
    assert_eq!(substrate.semantics_node_count(ViewGeneration(1))?, 0);
    assert!(substrate.semantics_node(ViewGeneration(1), 0)?.is_none());
    Ok(())
}

#[test]
fn empty_path_clip_clips_away_subsequent_drawing() -> Result<(), NullError> {
    let mut substrate = NullSubstrate::new();
    let mut builder = substrate.create_scene_builder()?;
    let empty_path = Path {
        verbs: Vec::new(),
        points: Vec::new(),
        fill_rule: 0,
    };
    builder.clip_path(&empty_path)?;
    builder.draw_rect(rect(0.0, 0.0, 4.0, 4.0), &solid_paint(1.0, 0.0, 0.0, 1.0))?;
    let scene = builder.build()?;
    let metrics = HeadlessMetrics {
        logical_size: Size {
            width: 4.0,
            height: 4.0,
        },
        physical_size: PixelSize {
            width: 4,
            height: 4,
        },
        device_pixel_ratio: 1.0,
    };
    let mut output = vec![0_u8; 64];
    substrate.render_headless(&scene, metrics, &mut output)?;
    assert!(output.iter().all(|byte| *byte == 0));

    let mut unclipped_builder = substrate.create_scene_builder()?;
    unclipped_builder.draw_rect(rect(0.0, 0.0, 4.0, 4.0), &solid_paint(1.0, 0.0, 0.0, 1.0))?;
    let unclipped_scene = unclipped_builder.build()?;
    let mut unclipped_output = vec![0_u8; 64];
    substrate.render_headless(&unclipped_scene, metrics, &mut unclipped_output)?;
    assert!(unclipped_output.iter().any(|byte| *byte != 0));
    Ok(())
}

#[test]
fn ime_response_payloads_are_validated_before_acknowledgement() -> Result<(), NullError> {
    let (mut substrate, _events, _view) = setup()?;
    let segments = [];
    substrate.inject_ime_request(ViewGeneration(1), ime_request(60))?;

    let mut inverted_selection = ime_response("text", &segments);
    inverted_selection.selection = NativeTextRange { start: 2, end: 1 };
    assert!(matches!(
        substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(inverted_selection)),
        Err(NullError::InvalidTextRange)
    ));
    assert_eq!(substrate.ime_response_status(60), None);

    let mut inverted_text_range = ime_response("text", &segments);
    inverted_text_range.text_range = Some(NativeTextRange { start: 3, end: 1 });
    assert!(matches!(
        substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(inverted_text_range)),
        Err(NullError::InvalidTextRange)
    ));
    assert_eq!(substrate.ime_response_status(60), None);

    let mut inverted_marked = ime_response("text", &segments);
    inverted_marked.marked = Some(NativeTextRange { start: 4, end: 2 });
    assert!(matches!(
        substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(inverted_marked)),
        Err(NullError::InvalidTextRange)
    ));
    assert_eq!(substrate.ime_response_status(60), None);

    let inverted_segment = [ImeTextSegment {
        range: NativeTextRange { start: 2, end: 0 },
        attributes: 0,
    }];
    let segment_response = ime_response("text", &inverted_segment);
    assert!(matches!(
        substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(segment_response)),
        Err(NullError::InvalidTextRange)
    ));
    assert_eq!(substrate.ime_response_status(60), None);

    let mut negative_rect = ime_response("text", &segments);
    negative_rect.text_rect = rect(0.0, 0.0, -1.0, 1.0);
    assert!(matches!(
        substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(negative_rect)),
        Err(NullError::InvalidRect)
    ));
    assert_eq!(substrate.ime_response_status(60), None);

    let mut nonfinite_rect = ime_response("text", &segments);
    nonfinite_rect.text_rect = rect(0.0, 0.0, f32::NAN, 1.0);
    assert!(matches!(
        substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(nonfinite_rect)),
        Err(NullError::InvalidRect)
    ));
    assert_eq!(substrate.ime_response_status(60), None);

    let oversized_text = "x".repeat(MAX_CALLBACK_PAYLOAD_BYTES + 1);
    let oversized_response = ime_response(&oversized_text, &segments);
    assert!(matches!(
        substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(oversized_response)),
        Err(NullError::PayloadTooLarge {
            maximum: MAX_CALLBACK_PAYLOAD_BYTES,
            actual,
        }) if actual == MAX_CALLBACK_PAYLOAD_BYTES + 1
    ));
    assert_eq!(substrate.ime_response_status(60), None);

    let too_many_segments = vec![
        ImeTextSegment {
            range: NativeTextRange { start: 0, end: 0 },
            attributes: 0,
        };
        MAX_CALLBACK_SEGMENTS + 1
    ];
    let many_segment_response = ime_response("text", &too_many_segments);
    assert!(matches!(
        substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(many_segment_response)),
        Err(NullError::PayloadTooLarge {
            maximum: MAX_CALLBACK_SEGMENTS,
            actual,
        }) if actual == MAX_CALLBACK_SEGMENTS + 1
    ));
    assert_eq!(substrate.ime_response_status(60), None);

    let mut sparse = ime_response("text", &segments);
    sparse.text_range = None;
    sparse.marked = None;
    sparse.character_index = None;
    substrate.respond_ime_request(60, ImeResponseStatus::Ok, Some(sparse))?;
    assert_eq!(
        substrate.ime_response_status(60),
        Some(ImeResponseStatus::Ok)
    );
    Ok(())
}

#[test]
fn empty_and_blank_line_hit_testing_keeps_caret_on_the_hit_line() -> Result<(), NullError> {
    let mut substrate = NullSubstrate::new();

    let trailing_text = "a\n";
    let trailing_run = text_style_run(trailing_text)?;
    let trailing = substrate
        .text()
        .layout_paragraph(&[trailing_run], trailing_text, 100.0)?;
    assert_eq!(trailing.line_count(), 2);
    let trailing_hit = substrate
        .text()
        .hit_test(&trailing, Point { x: 1.0, y: 13.0 })?;
    assert_eq!(trailing_hit.index, TextIndex::Logical(2));
    assert_eq!(trailing_hit.affinity, TextAffinity::Downstream);
    let trailing_caret =
        substrate
            .text()
            .caret_rect(&trailing, trailing_hit.index, trailing_hit.affinity)?;
    assert_close(trailing_caret.origin.x, 0.0);
    assert_close(trailing_caret.origin.y, 12.0);

    let blank_text = "a\n\nb";
    let blank_run = text_style_run(blank_text)?;
    let blank = substrate
        .text()
        .layout_paragraph(&[blank_run], blank_text, 100.0)?;
    assert_eq!(blank.line_count(), 3);
    let blank_hit = substrate
        .text()
        .hit_test(&blank, Point { x: 1.0, y: 13.0 })?;
    assert_eq!(blank_hit.index, TextIndex::Logical(2));
    assert_eq!(blank_hit.affinity, TextAffinity::Downstream);
    let blank_caret = substrate
        .text()
        .caret_rect(&blank, blank_hit.index, blank_hit.affinity)?;
    assert_close(blank_caret.origin.x, 0.0);
    assert_close(blank_caret.origin.y, 12.0);

    let non_empty_hit = substrate
        .text()
        .hit_test(&trailing, Point { x: 50.0, y: 1.0 })?;
    assert_eq!(non_empty_hit.index, TextIndex::Logical(1));
    assert_eq!(non_empty_hit.affinity, TextAffinity::Upstream);
    let non_empty_caret =
        substrate
            .text()
            .caret_rect(&trailing, non_empty_hit.index, non_empty_hit.affinity)?;
    assert_close(non_empty_caret.origin.x, 6.0);
    assert_close(non_empty_caret.origin.y, 0.0);
    Ok(())
}

#[test]
fn headless_only_substrate_drains_without_installed_events() -> Result<(), NullError> {
    let mut substrate = NullSubstrate::new();
    let texture = substrate.realize_texture(
        ResourceGeneration(1),
        PixelSize {
            width: 1,
            height: 1,
        },
        PixelFormat::Rgba8888,
        &[255, 255, 255, 255],
    )?;
    let text = "hi";
    let run = text_style_run(text)?;
    let paragraph = substrate.text().layout_paragraph(&[run], text, 100.0)?;
    let mut builder = substrate.create_scene_builder()?;
    builder.draw_rect(rect(0.0, 0.0, 2.0, 2.0), &solid_paint(1.0, 0.0, 0.0, 1.0))?;
    builder.draw_texture(
        &texture,
        rect(0.0, 0.0, 1.0, 1.0),
        &solid_paint(1.0, 1.0, 1.0, 1.0),
    )?;
    builder.draw_paragraph(&paragraph, Point { x: 0.0, y: 0.0 })?;
    let scene = builder.build()?;
    let metrics = HeadlessMetrics {
        logical_size: Size {
            width: 4.0,
            height: 4.0,
        },
        physical_size: PixelSize {
            width: 4,
            height: 4,
        },
        device_pixel_ratio: 1.0,
    };
    let mut output = vec![0_u8; 64];
    substrate.render_headless(&scene, metrics, &mut output)?;
    assert!(output.iter().any(|byte| *byte != 0));

    substrate.begin_shutdown()?;
    substrate.drain(10)?;
    substrate.drain(11)?;
    assert_eq!(substrate.host_queue_len(), 0);
    Ok(())
}

#[test]
fn zero_area_rectangles_rasterize_no_pixels_at_fractional_origins() -> Result<(), NullError> {
    let mut substrate = NullSubstrate::new();
    let metrics = HeadlessMetrics {
        logical_size: Size {
            width: 4.0,
            height: 4.0,
        },
        physical_size: PixelSize {
            width: 4,
            height: 4,
        },
        device_pixel_ratio: 1.0,
    };
    let paint = solid_paint(1.0, 0.0, 0.0, 1.0);

    let zero_area_rects = [
        rect(0.5, 0.0, 0.0, 4.0),
        rect(0.0, 0.5, 4.0, 0.0),
        rect(0.5, 0.5, 0.0, 0.0),
    ];
    for zero_area in zero_area_rects {
        let mut builder = substrate.create_scene_builder()?;
        builder.draw_rect(zero_area, &paint)?;
        let scene = builder.build()?;
        let mut output = vec![0_u8; 64];
        substrate.render_headless(&scene, metrics, &mut output)?;
        assert!(output.iter().all(|byte| *byte == 0));
    }

    let mut control_builder = substrate.create_scene_builder()?;
    control_builder.draw_rect(rect(0.5, 0.0, 1.0, 4.0), &paint)?;
    let control_scene = control_builder.build()?;
    let mut control_output = vec![0_u8; 64];
    substrate.render_headless(&control_scene, metrics, &mut control_output)?;
    assert!(control_output.iter().any(|byte| *byte != 0));
    Ok(())
}

#[test]
fn inbound_ime_events_with_inverted_segment_ranges_are_rejected() -> Result<(), NullError> {
    let (mut substrate, events, _view) = setup()?;
    macro_rules! ime_event {
        ($segments:expr) => {
            PlatformEvent::Ime {
                transaction: 10,
                kind: 2,
                native_index_unit: NativeTextIndexUnit::Utf8Bytes,
                replacement: None,
                selection: NativeTextRange { start: 0, end: 0 },
                marked: None,
                candidate_rect: rect(0.0, 0.0, 1.0, 1.0),
                action: 0,
                input_context: 0,
                sensitive_field: false,
                segments: $segments,
                text: "text",
            }
        };
    }

    let inverted = [ImeTextSegment {
        range: NativeTextRange { start: 3, end: 1 },
        attributes: 0,
    }];
    assert!(matches!(
        substrate.inject_platform_event(ViewGeneration(1), &ime_event!(&inverted)),
        Err(NullError::InvalidTextRange)
    ));
    assert_eq!(substrate.host_queue_len(), 0);
    assert_eq!(events.snapshot().wake_count, 0);
    substrate.pump_host_tasks(40)?;
    assert!(events.snapshot().platform_events.is_empty());

    let valid = [ImeTextSegment {
        range: NativeTextRange { start: 1, end: 3 },
        attributes: 0,
    }];
    substrate.inject_platform_event(ViewGeneration(1), &ime_event!(&valid))?;
    substrate.pump_host_tasks(41)?;
    assert_eq!(
        events.snapshot().platform_events,
        vec![ObservedPlatformEvent::Ime {
            transaction: 10,
            text: "text".to_owned(),
            segments: 1,
        }]
    );
    Ok(())
}
