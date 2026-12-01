use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::contract::{
    AlphaType, ColorSpace, FrameGeneration, FrameOpportunity, HeadlessMetrics, ImeRequest,
    ImeResponse, ImeResponseStatus, ImeTextSegment, NativeTextIndexUnit, NativeTextRange,
    PixelFormat, PixelSize, PlatformEvent, PlatformService, Point, PresentationStatus,
    RasterDescriptor, RecoveryRequest, Rect, ResourceGeneration, SceneBuilder,
    SemanticsActionResult, SemanticsNode, Submission, SubstrateAdapter, SubstrateEvents, Transform,
    ViewGeneration, ViewMetrics,
};
use crate::null::error::{GenerationKind, NullError};
use crate::null::scene::{
    NullScene, NullSceneBuilder, NullTexture, SceneCommand, concat_transforms, identity_transform,
    transformed_rect_bounds, validate_paint, validate_path, validate_point, validate_rect,
    validate_transform,
};
use crate::null::text::NullText;

/// Default fixed capacity of the null substrate's host-task queue.
pub const DEFAULT_HOST_QUEUE_CAPACITY: usize = 64;

/// Maximum byte length of one copied callback or platform-service payload.
pub const MAX_CALLBACK_PAYLOAD_BYTES: usize = 4096;

/// Maximum number of attributed IME segments copied for one callback.
pub const MAX_CALLBACK_SEGMENTS: usize = 256;

static NEXT_ADAPTER_ID: AtomicU64 = AtomicU64::new(1);

/// Terminal or pending state of a null platform-service request.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NullPlatformServiceState {
    /// The request has been accepted but its completion callback has not been delivered.
    Pending,
    /// Its deterministic completion callback was delivered successfully.
    Completed,
    /// It was cancelled before completion publication.
    Cancelled,
    /// Ordered teardown expired it before completion publication.
    Expired,
}

/// A view mechanism produced by [`NullSubstrate`].
///
/// The contract requires view objects to be `Send` so ownership can move to the graphics domain. This implementation is additionally structurally not `Sync` through a `Cell` marker; shared access is therefore not part of the tested owner model.
#[derive(Debug)]
pub struct NullView {
    generation: ViewGeneration,
    metrics: ViewMetrics,
    owner: u64,
    recovery_requests: Vec<RecoveryRequest>,
    sync_marker: PhantomData<Cell<()>>,
}

impl NullView {
    fn new(generation: ViewGeneration, metrics: ViewMetrics, owner: u64) -> Self {
        Self {
            generation,
            metrics,
            owner,
            recovery_requests: Vec::new(),
            sync_marker: PhantomData,
        }
    }

    /// Returns the live view generation assigned at creation.
    pub fn generation(&self) -> ViewGeneration {
        self.generation
    }

    /// Returns the most recently accepted interactive metrics.
    pub fn metrics(&self) -> ViewMetrics {
        self.metrics
    }

    /// Returns the ordered recovery requests accepted for this view.
    pub fn recovery_requests(&self) -> &[RecoveryRequest] {
        &self.recovery_requests
    }
}

/// Deterministic pure-standard-library substrate used for contract and host-integration tests.
///
/// The implementation is deliberately not a production renderer or text shaper. External input is copied into a fixed-size host queue and is never delivered inline; successful wake requests coalesce while a pump is pending. Successful service requests automatically queue a status-zero response whose payload echoes the request payload. Interactive submissions become runnable immediately and report the pump timestamp as their presentation timestamp. Because every queued test task is immediately runnable, the drain deadline is used as the deterministic delivery timestamp rather than as a lateness simulation input. The headless rasterizer applies transforms and rectangular/bounding-box clips only to directly recorded solid rectangles, recursively including solid rectangles in nested pictures; gradients, paths, textures, paragraphs, effects, and layers are validated and retained but are not rasterized. Pixel blending is deterministic byte-space source-over for premultiplied sRGB output.
///
/// The null implementation reserves generation zero in owned generation domains, requires strictly increasing frame generations per view, and treats zero recovery deadlines or memory caps as unusable recovery budgets. These policies are test-harness policies layered on the candidate-neutral contract, not general substrate semantics. The mutable adapter is structurally neither `Send` nor `Sync`.
pub struct NullSubstrate {
    events: Option<Box<dyn SubstrateEvents<NullError> + Send>>,
    host_queue: VecDeque<HostTask>,
    host_queue_capacity: usize,
    wake_pending: bool,
    views: BTreeMap<u64, ViewRecord>,
    text: NullText,
    resource_generations: BTreeSet<u64>,
    semantics_requests: BTreeMap<u64, SemanticsRequestRecord>,
    ime_requests: BTreeMap<u64, ImeRequestRecord>,
    platform_services: BTreeMap<u64, PlatformServiceRecord>,
    shutdown_started: bool,
    drained: bool,
    adapter_id: u64,
    domain_marker: PhantomData<Rc<()>>,
}

impl NullSubstrate {
    /// Creates a null substrate with the default bounded host-queue capacity.
    pub fn new() -> Self {
        Self::assemble(DEFAULT_HOST_QUEUE_CAPACITY)
    }

    /// Creates a null substrate with a caller-selected nonzero bounded host-queue capacity.
    pub fn with_queue_capacity(capacity: usize) -> Result<Self, NullError> {
        if capacity == 0 {
            return Err(NullError::QueueCapacityInvalid);
        }
        Ok(Self::assemble(capacity))
    }

    fn assemble(capacity: usize) -> Self {
        Self {
            events: None,
            host_queue: VecDeque::new(),
            host_queue_capacity: capacity,
            wake_pending: false,
            views: BTreeMap::new(),
            text: NullText::new(),
            resource_generations: BTreeSet::new(),
            semantics_requests: BTreeMap::new(),
            ime_requests: BTreeMap::new(),
            platform_services: BTreeMap::new(),
            shutdown_started: false,
            drained: false,
            adapter_id: next_adapter_id(),
            domain_marker: PhantomData,
        }
    }

    /// Returns the configured fixed host-queue capacity.
    pub fn host_queue_capacity(&self) -> usize {
        self.host_queue_capacity
    }

    /// Returns the number of currently queued host tasks.
    pub fn host_queue_len(&self) -> usize {
        self.host_queue.len()
    }

    /// Queues one frame opportunity without invoking the installed receiver inline.
    pub fn inject_frame_opportunity(
        &mut self,
        opportunity: FrameOpportunity,
    ) -> Result<(), NullError> {
        self.ensure_intake_open()?;
        self.validate_live_view_generation(opportunity.view)?;
        self.enqueue_host_task(HostTask::FrameOpportunity(opportunity))
    }

    /// Copies and queues one platform event without invoking the installed receiver inline.
    ///
    /// IME request events also become pending exactly-once acknowledgement generations.
    pub fn inject_platform_event(
        &mut self,
        view: ViewGeneration,
        event: &PlatformEvent<'_>,
    ) -> Result<(), NullError> {
        self.ensure_intake_open()?;
        self.validate_live_view_generation(view)?;
        let (owned_event, ime_request) = copy_platform_event(event)?;
        if let Some(request) = ime_request {
            self.validate_new_request_generation(
                request.generation,
                GenerationKind::ImeRequest,
                self.ime_requests.contains_key(&request.generation),
            )?;
        }
        self.enqueue_host_task(HostTask::PlatformEvent {
            view,
            event: owned_event,
        })?;
        if let Some(request) = ime_request {
            self.ime_requests.insert(
                request.generation,
                ImeRequestRecord {
                    state: RequestState::Pending,
                    status: None,
                },
            );
        }
        Ok(())
    }

    /// Copies and queues one IME request for delivery as [`PlatformEvent::ImeRequest`].
    pub fn inject_ime_request(
        &mut self,
        view: ViewGeneration,
        request: ImeRequest,
    ) -> Result<(), NullError> {
        self.inject_platform_event(view, &PlatformEvent::ImeRequest(request))
    }

    /// Copies and queues one semantics action without invoking the installed receiver inline.
    pub fn inject_semantics_action(
        &mut self,
        request_generation: u64,
        view: ViewGeneration,
        node_generation: u64,
        action: u32,
        payload: &[u8],
    ) -> Result<(), NullError> {
        self.ensure_intake_open()?;
        self.validate_live_view_generation(view)?;
        self.validate_new_request_generation(
            request_generation,
            GenerationKind::SemanticsRequest,
            self.semantics_requests.contains_key(&request_generation),
        )?;
        validate_payload_size(payload)?;
        self.enqueue_host_task(HostTask::SemanticsAction {
            request_generation,
            view,
            node_generation,
            action,
            payload: payload.to_vec(),
        })?;
        self.semantics_requests.insert(
            request_generation,
            SemanticsRequestRecord {
                state: RequestState::Pending,
                result: None,
            },
        );
        Ok(())
    }

    /// Returns the recorded result for an acknowledged semantics action, when available.
    pub fn semantics_action_result(
        &self,
        request_generation: u64,
    ) -> Option<SemanticsActionResult> {
        self.semantics_requests
            .get(&request_generation)
            .and_then(|record| record.result)
    }

    /// Returns the recorded status for an acknowledged IME request, when available.
    pub fn ime_response_status(&self, request_generation: u64) -> Option<ImeResponseStatus> {
        self.ime_requests
            .get(&request_generation)
            .and_then(|record| record.status)
    }

    /// Returns the service and deterministic state for a request generation, when known.
    pub fn platform_service_state(
        &self,
        request_generation: u64,
    ) -> Option<(PlatformService, NullPlatformServiceState)> {
        self.platform_services
            .get(&request_generation)
            .map(|record| (record.service, record.state))
    }

    /// Returns a currently stored semantics node for a live view.
    pub fn semantics_node(
        &self,
        view: ViewGeneration,
        node_generation: u64,
    ) -> Result<Option<&SemanticsNode>, NullError> {
        self.validate_live_view_generation(view)?;
        let record = self
            .views
            .get(&view.0)
            .ok_or(NullError::InternalInconsistency)?;
        Ok(record.semantics.get(&node_generation))
    }

    /// Returns the number of currently stored semantics nodes for a live view.
    pub fn semantics_node_count(&self, view: ViewGeneration) -> Result<usize, NullError> {
        self.validate_live_view_generation(view)?;
        let record = self
            .views
            .get(&view.0)
            .ok_or(NullError::InternalInconsistency)?;
        Ok(record.semantics.len())
    }

    fn ensure_intake_open(&self) -> Result<(), NullError> {
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        if self.events.is_none() {
            return Err(NullError::EventsNotInstalled);
        }
        Ok(())
    }

    fn validate_live_view_generation(&self, generation: ViewGeneration) -> Result<(), NullError> {
        if generation.0 == 0 {
            return Err(NullError::InvalidGeneration {
                kind: GenerationKind::View,
                generation: generation.0,
            });
        }
        match self.views.get(&generation.0) {
            Some(record) => match record.lifecycle {
                ViewLifecycle::Live => Ok(()),
                ViewLifecycle::Destroyed => Err(NullError::StaleGeneration {
                    kind: GenerationKind::View,
                    generation: generation.0,
                }),
            },
            None => Err(NullError::UnknownGeneration {
                kind: GenerationKind::View,
                generation: generation.0,
            }),
        }
    }

    fn validate_view_object(&self, view: &NullView) -> Result<(), NullError> {
        if view.owner != self.adapter_id {
            return Err(NullError::ForeignView);
        }
        self.validate_live_view_generation(view.generation)
    }

    fn validate_view_object_and_generation(
        &self,
        view: &NullView,
        generation: ViewGeneration,
    ) -> Result<(), NullError> {
        if view.owner != self.adapter_id {
            return Err(NullError::ForeignView);
        }
        if view.generation != generation {
            return Err(NullError::GenerationMismatch {
                kind: GenerationKind::View,
                expected: generation.0,
                actual: view.generation.0,
            });
        }
        self.validate_live_view_generation(view.generation)
    }

    fn validate_new_request_generation(
        &self,
        generation: u64,
        kind: GenerationKind,
        duplicate: bool,
    ) -> Result<(), NullError> {
        if generation == 0 {
            return Err(NullError::InvalidGeneration { kind, generation });
        }
        if duplicate {
            return Err(NullError::DuplicateGeneration { kind, generation });
        }
        Ok(())
    }

    fn enqueue_host_task(&mut self, task: HostTask) -> Result<(), NullError> {
        if self.host_queue.len() >= self.host_queue_capacity {
            return Err(NullError::QueueSaturated {
                capacity: self.host_queue_capacity,
            });
        }
        self.host_queue.push_back(task);
        if self.wake_pending {
            return Ok(());
        }
        let wake_result = match self.events.as_ref() {
            Some(events) => events.wake_host(),
            None => Err(NullError::EventsNotInstalled),
        };
        match wake_result {
            Ok(()) => {
                self.wake_pending = true;
                Ok(())
            }
            Err(error) => {
                let _ = self.host_queue.pop_back();
                Err(error)
            }
        }
    }

    fn pump_tasks(&mut self, monotonic_ns: u64) -> Result<(), NullError> {
        if self.events.is_none() {
            return Err(NullError::EventsNotInstalled);
        }
        if self.drained {
            return Err(NullError::CallbacksDisabled);
        }
        self.wake_pending = false;
        while let Some(task) = self.host_queue.front().cloned() {
            if let Err(error) = self.deliver_task(&task, monotonic_ns) {
                self.wake_pending = !self.host_queue.is_empty();
                return Err(error);
            }
            if self.host_queue.pop_front().is_none() {
                return Err(NullError::InternalInconsistency);
            }
            self.mark_task_delivered(&task);
        }
        Ok(())
    }

    fn deliver_task(&mut self, task: &HostTask, monotonic_ns: u64) -> Result<(), NullError> {
        let events = self.events.as_mut().ok_or(NullError::EventsNotInstalled)?;
        match task {
            HostTask::FrameOpportunity(opportunity) => events.frame_opportunity(*opportunity),
            HostTask::Presented { view, frame } => events.presented(
                *view,
                *frame,
                Some(monotonic_ns),
                PresentationStatus::Presented,
            ),
            HostTask::PlatformEvent { view, event } => {
                events.platform_event(*view, borrowed_platform_event(event))
            }
            HostTask::PlatformResponse {
                request_generation,
                status,
                payload,
            } => events.platform_response(*request_generation, *status, payload),
            HostTask::SemanticsAction {
                request_generation,
                view,
                node_generation,
                action,
                payload,
            } => events.semantics_action(
                *request_generation,
                *view,
                *node_generation,
                *action,
                payload,
            ),
        }
    }

    fn mark_task_delivered(&mut self, task: &HostTask) {
        match task {
            HostTask::Presented { view, frame } => {
                if let Some(view_record) = self.views.get_mut(&view.0)
                    && let Some(frame_record) = view_record.frames.get_mut(&frame.0)
                {
                    frame_record.state = FrameState::Presented;
                    frame_record.retained_scene = None;
                }
            }
            HostTask::PlatformResponse {
                request_generation, ..
            } => {
                if let Some(record) = self.platform_services.get_mut(request_generation)
                    && record.state == NullPlatformServiceState::Pending
                {
                    record.state = NullPlatformServiceState::Completed;
                }
            }
            HostTask::FrameOpportunity(_)
            | HostTask::PlatformEvent { .. }
            | HostTask::SemanticsAction { .. } => {}
        }
    }

    fn expire_unacknowledged_requests(&mut self) {
        for record in self.semantics_requests.values_mut() {
            if record.state == RequestState::Pending {
                record.state = RequestState::Expired;
            }
        }
        for record in self.ime_requests.values_mut() {
            if record.state == RequestState::Pending {
                record.state = RequestState::Expired;
            }
        }
        for record in self.platform_services.values_mut() {
            if record.state == NullPlatformServiceState::Pending {
                record.state = NullPlatformServiceState::Expired;
            }
        }
    }
}

impl Default for NullSubstrate {
    fn default() -> Self {
        Self::new()
    }
}

impl SubstrateAdapter for NullSubstrate {
    type Error = NullError;
    type View = NullView;
    type Builder = NullSceneBuilder;
    type Text = NullText;

    fn install_events(
        &mut self,
        events: Box<dyn SubstrateEvents<Self::Error> + Send>,
    ) -> Result<(), Self::Error> {
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        if self.events.is_some() {
            return Err(NullError::EventsAlreadyInstalled);
        }
        if !self.views.is_empty() {
            return Err(NullError::EventsAlreadyInstalled);
        }
        self.events = Some(events);
        Ok(())
    }

    fn check_compatibility(&self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn text(&mut self) -> &mut Self::Text {
        &mut self.text
    }

    fn create_view(
        &mut self,
        generation: ViewGeneration,
        metrics: ViewMetrics,
    ) -> Result<Self::View, Self::Error> {
        if self.events.is_none() {
            return Err(NullError::EventsNotInstalled);
        }
        if generation.0 == 0 {
            return Err(NullError::InvalidGeneration {
                kind: GenerationKind::View,
                generation: generation.0,
            });
        }
        if self.views.contains_key(&generation.0) {
            return Err(NullError::DuplicateGeneration {
                kind: GenerationKind::View,
                generation: generation.0,
            });
        }
        validate_view_metrics(metrics)?;
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        self.views.insert(
            generation.0,
            ViewRecord {
                lifecycle: ViewLifecycle::Live,
                frames: BTreeMap::new(),
                semantics: BTreeMap::new(),
            },
        );
        Ok(NullView::new(generation, metrics, self.adapter_id))
    }

    fn update_view_metrics(
        &mut self,
        view: &mut Self::View,
        metrics: ViewMetrics,
    ) -> Result<(), Self::Error> {
        self.validate_view_object(view)?;
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        validate_view_metrics(metrics)?;
        view.metrics = metrics;
        Ok(())
    }

    fn create_scene_builder(&mut self) -> Result<Self::Builder, Self::Error> {
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        Ok(NullSceneBuilder::new())
    }

    fn submit(
        &mut self,
        view: &mut Self::View,
        scene: &<Self::Builder as SceneBuilder<Self::Error>>::Scene,
        submission: Submission,
    ) -> Result<(), Self::Error> {
        self.validate_view_object_and_generation(view, submission.view)?;
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        if submission.frame.0 == 0 {
            return Err(NullError::InvalidGeneration {
                kind: GenerationKind::Frame,
                generation: submission.frame.0,
            });
        }
        {
            let record = self
                .views
                .get(&submission.view.0)
                .ok_or(NullError::InternalInconsistency)?;
            if record.frames.contains_key(&submission.frame.0) {
                return Err(NullError::DuplicateGeneration {
                    kind: GenerationKind::Frame,
                    generation: submission.frame.0,
                });
            }
            if let Some(last_frame) = record.frames.keys().next_back()
                && submission.frame.0 < *last_frame
            {
                return Err(NullError::StaleGeneration {
                    kind: GenerationKind::Frame,
                    generation: submission.frame.0,
                });
            }
        }
        self.enqueue_host_task(HostTask::Presented {
            view: submission.view,
            frame: submission.frame,
        })?;
        let record = self
            .views
            .get_mut(&submission.view.0)
            .ok_or(NullError::InternalInconsistency)?;
        record.frames.insert(
            submission.frame.0,
            FrameRecord {
                retained_scene: Some(scene.clone()),
                state: FrameState::Pending,
            },
        );
        Ok(())
    }

    fn render_headless(
        &mut self,
        scene: &<Self::Builder as SceneBuilder<Self::Error>>::Scene,
        metrics: HeadlessMetrics,
        output: &mut [u8],
    ) -> Result<RasterDescriptor, Self::Error> {
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        validate_headless_metrics(metrics)?;
        let row_bytes = metrics
            .physical_size
            .width
            .checked_mul(4)
            .ok_or(NullError::InvalidHeadlessMetrics)?;
        let width = usize::try_from(metrics.physical_size.width)
            .map_err(|_| NullError::InvalidHeadlessMetrics)?;
        let height = usize::try_from(metrics.physical_size.height)
            .map_err(|_| NullError::InvalidHeadlessMetrics)?;
        let required = width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or(NullError::InvalidHeadlessMetrics)?;
        if output.len() < required {
            return Err(NullError::OutputTooSmall {
                required,
                actual: output.len(),
            });
        }
        output[..required].fill(0);
        render_commands(scene.commands(), identity_transform(), &[], metrics, output)?;
        Ok(RasterDescriptor {
            width: metrics.physical_size.width,
            height: metrics.physical_size.height,
            row_bytes,
            pixel_format: PixelFormat::Rgba8888,
            alpha_type: AlphaType::Premultiplied,
            color_space: ColorSpace::Srgb,
        })
    }

    fn realize_texture(
        &mut self,
        generation: ResourceGeneration,
        size: PixelSize,
        pixel_format: PixelFormat,
        pixels: &[u8],
    ) -> Result<<Self::Builder as SceneBuilder<Self::Error>>::Texture, Self::Error> {
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        if generation.0 == 0 {
            return Err(NullError::InvalidGeneration {
                kind: GenerationKind::Resource,
                generation: generation.0,
            });
        }
        if self.resource_generations.contains(&generation.0) {
            return Err(NullError::DuplicateGeneration {
                kind: GenerationKind::Resource,
                generation: generation.0,
            });
        }
        if size.width == 0 || size.height == 0 {
            return Err(NullError::InvalidTextureDimensions {
                width: size.width,
                height: size.height,
            });
        }
        match pixel_format {
            PixelFormat::Rgba8888 => {}
        }
        let width =
            usize::try_from(size.width).map_err(|_| NullError::InvalidTextureDimensions {
                width: size.width,
                height: size.height,
            })?;
        let height =
            usize::try_from(size.height).map_err(|_| NullError::InvalidTextureDimensions {
                width: size.width,
                height: size.height,
            })?;
        let expected = width
            .checked_mul(height)
            .and_then(|count| count.checked_mul(4))
            .ok_or(NullError::InvalidTextureDimensions {
                width: size.width,
                height: size.height,
            })?;
        if pixels.len() != expected {
            return Err(NullError::InvalidTextureLength {
                expected,
                actual: pixels.len(),
            });
        }
        self.resource_generations.insert(generation.0);
        Ok(NullTexture::new(generation, size, pixels.to_vec()))
    }

    fn update_semantics(
        &mut self,
        view: ViewGeneration,
        nodes: &[SemanticsNode],
        deleted_generations: &[u64],
    ) -> Result<(), Self::Error> {
        self.validate_live_view_generation(view)?;
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }

        let mut updated_generations = BTreeSet::new();
        for node in nodes {
            if !updated_generations.insert(node.generation) {
                return Err(NullError::DuplicateSemanticsNode {
                    generation: node.generation,
                });
            }
            validate_semantics_node(node)?;
        }
        let mut deletions = BTreeSet::new();
        for generation in deleted_generations {
            if !deletions.insert(*generation) {
                return Err(NullError::DuplicateSemanticsNode {
                    generation: *generation,
                });
            }
            if updated_generations.contains(generation) {
                return Err(NullError::DuplicateSemanticsNode {
                    generation: *generation,
                });
            }
        }

        let record = self
            .views
            .get_mut(&view.0)
            .ok_or(NullError::InternalInconsistency)?;
        for generation in &deletions {
            if !record.semantics.contains_key(generation) {
                return Err(NullError::UnknownSemanticsNode {
                    generation: *generation,
                });
            }
        }
        for node in nodes {
            if let Some(existing) = record.semantics.get(&node.generation)
                && existing.text_layout != node.text_layout
            {
                return Err(NullError::StaleGeneration {
                    kind: GenerationKind::SemanticsNode,
                    generation: node.generation,
                });
            }
        }
        for generation in deletions {
            record.semantics.remove(&generation);
        }
        for node in nodes {
            record.semantics.insert(node.generation, node.clone());
        }
        Ok(())
    }

    fn respond_semantics_action(
        &mut self,
        request_generation: u64,
        result: SemanticsActionResult,
    ) -> Result<(), Self::Error> {
        if request_generation == 0 {
            return Err(NullError::InvalidGeneration {
                kind: GenerationKind::SemanticsRequest,
                generation: request_generation,
            });
        }
        let state = self
            .semantics_requests
            .get(&request_generation)
            .map(|record| record.state)
            .ok_or(NullError::UnknownGeneration {
                kind: GenerationKind::SemanticsRequest,
                generation: request_generation,
            })?;
        match state {
            RequestState::Pending => {
                let record = self
                    .semantics_requests
                    .get_mut(&request_generation)
                    .ok_or(NullError::InternalInconsistency)?;
                record.state = RequestState::Completed;
                record.result = Some(result);
                Ok(())
            }
            RequestState::Completed => Err(NullError::DuplicateGeneration {
                kind: GenerationKind::SemanticsRequest,
                generation: request_generation,
            }),
            RequestState::Expired => Err(NullError::StaleGeneration {
                kind: GenerationKind::SemanticsRequest,
                generation: request_generation,
            }),
        }
    }

    fn request_platform_service(
        &mut self,
        request_generation: u64,
        view: ViewGeneration,
        service: PlatformService,
        payload: &[u8],
    ) -> Result<(), Self::Error> {
        self.validate_live_view_generation(view)?;
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        self.validate_new_request_generation(
            request_generation,
            GenerationKind::PlatformServiceRequest,
            self.platform_services.contains_key(&request_generation),
        )?;
        validate_payload_size(payload)?;
        self.enqueue_host_task(HostTask::PlatformResponse {
            request_generation,
            status: 0,
            payload: payload.to_vec(),
        })?;
        self.platform_services.insert(
            request_generation,
            PlatformServiceRecord {
                service,
                state: NullPlatformServiceState::Pending,
            },
        );
        Ok(())
    }

    fn respond_ime_request(
        &mut self,
        request_generation: u64,
        status: ImeResponseStatus,
        response: Option<ImeResponse<'_>>,
    ) -> Result<(), Self::Error> {
        if request_generation == 0 {
            return Err(NullError::InvalidGeneration {
                kind: GenerationKind::ImeRequest,
                generation: request_generation,
            });
        }
        let state = self
            .ime_requests
            .get(&request_generation)
            .map(|record| record.state)
            .ok_or(NullError::UnknownGeneration {
                kind: GenerationKind::ImeRequest,
                generation: request_generation,
            })?;
        match state {
            RequestState::Completed => {
                return Err(NullError::DuplicateGeneration {
                    kind: GenerationKind::ImeRequest,
                    generation: request_generation,
                });
            }
            RequestState::Expired => {
                return Err(NullError::StaleGeneration {
                    kind: GenerationKind::ImeRequest,
                    generation: request_generation,
                });
            }
            RequestState::Pending => {}
        }

        let has_response = response.is_some();
        let payload_matches_status = match status {
            ImeResponseStatus::Ok => has_response,
            ImeResponseStatus::Stale
            | ImeResponseStatus::InvalidRange
            | ImeResponseStatus::Unsupported
            | ImeResponseStatus::Cancelled => !has_response,
        };
        if !payload_matches_status {
            return Err(NullError::ImeResponsePayloadMismatch {
                status,
                has_response,
            });
        }
        if let Some(payload) = response {
            validate_ime_response_payload(&payload)?;
        }
        let record = self
            .ime_requests
            .get_mut(&request_generation)
            .ok_or(NullError::InternalInconsistency)?;
        record.state = RequestState::Completed;
        record.status = Some(status);
        Ok(())
    }

    fn cancel_platform_service(&mut self, request_generation: u64) -> Result<(), Self::Error> {
        if request_generation == 0 {
            return Err(NullError::InvalidGeneration {
                kind: GenerationKind::PlatformServiceRequest,
                generation: request_generation,
            });
        }
        let state = self
            .platform_services
            .get(&request_generation)
            .map(|record| record.state)
            .ok_or(NullError::UnknownGeneration {
                kind: GenerationKind::PlatformServiceRequest,
                generation: request_generation,
            })?;
        if state != NullPlatformServiceState::Pending {
            return Err(NullError::StaleGeneration {
                kind: GenerationKind::PlatformServiceRequest,
                generation: request_generation,
            });
        }
        self.host_queue.retain(|task| match task {
            HostTask::PlatformResponse {
                request_generation: queued_generation,
                ..
            } => *queued_generation != request_generation,
            HostTask::FrameOpportunity(_)
            | HostTask::Presented { .. }
            | HostTask::PlatformEvent { .. }
            | HostTask::SemanticsAction { .. } => true,
        });
        let record = self
            .platform_services
            .get_mut(&request_generation)
            .ok_or(NullError::InternalInconsistency)?;
        record.state = NullPlatformServiceState::Cancelled;
        Ok(())
    }

    fn recover(
        &mut self,
        view: &mut Self::View,
        request: RecoveryRequest,
    ) -> Result<(), Self::Error> {
        self.validate_view_object_and_generation(view, request.view)?;
        if self.shutdown_started {
            return Err(NullError::ShutdownStarted);
        }
        if request.attempt == 0 {
            return Err(NullError::InvalidRecoveryAttempt {
                attempt: request.attempt,
            });
        }
        if request.deadline_ns == 0 {
            return Err(NullError::InvalidRecoveryDeadline);
        }
        if request.transient_memory_cap_bytes == 0 {
            return Err(NullError::InvalidRecoveryMemoryCap);
        }
        view.recovery_requests.push(request);
        Ok(())
    }

    fn pump_host_tasks(&mut self, monotonic_ns: u64) -> Result<(), Self::Error> {
        self.pump_tasks(monotonic_ns)
    }

    fn begin_shutdown(&mut self) -> Result<(), Self::Error> {
        self.shutdown_started = true;
        Ok(())
    }

    fn drain(&mut self, monotonic_deadline_ns: u64) -> Result<(), Self::Error> {
        if !self.shutdown_started {
            return Err(NullError::DrainBeforeShutdown);
        }
        if self.drained {
            return Ok(());
        }
        if self.events.is_some() || !self.host_queue.is_empty() {
            self.pump_tasks(monotonic_deadline_ns)?;
        }
        self.expire_unacknowledged_requests();
        self.drained = true;
        self.wake_pending = false;
        Ok(())
    }

    fn destroy_view(&mut self, view: Self::View) -> Result<(), Self::Error> {
        if !self.shutdown_started || !self.drained {
            return Err(NullError::DrainRequired);
        }
        self.validate_view_object(&view)?;
        let record = self
            .views
            .get_mut(&view.generation.0)
            .ok_or(NullError::InternalInconsistency)?;
        record.lifecycle = ViewLifecycle::Destroyed;
        record.frames.clear();
        record.semantics.clear();
        Ok(())
    }
}

#[derive(Debug)]
struct ViewRecord {
    lifecycle: ViewLifecycle,
    frames: BTreeMap<u64, FrameRecord>,
    semantics: BTreeMap<u64, SemanticsNode>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ViewLifecycle {
    Live,
    Destroyed,
}

#[derive(Debug)]
struct FrameRecord {
    retained_scene: Option<NullScene>,
    state: FrameState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FrameState {
    Pending,
    Presented,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RequestState {
    Pending,
    Completed,
    Expired,
}

#[derive(Debug)]
struct SemanticsRequestRecord {
    state: RequestState,
    result: Option<SemanticsActionResult>,
}

#[derive(Debug)]
struct ImeRequestRecord {
    state: RequestState,
    status: Option<ImeResponseStatus>,
}

#[derive(Debug)]
struct PlatformServiceRecord {
    service: PlatformService,
    state: NullPlatformServiceState,
}

#[derive(Clone, Debug)]
enum HostTask {
    FrameOpportunity(FrameOpportunity),
    Presented {
        view: ViewGeneration,
        frame: FrameGeneration,
    },
    PlatformEvent {
        view: ViewGeneration,
        event: OwnedPlatformEvent,
    },
    PlatformResponse {
        request_generation: u64,
        status: u32,
        payload: Vec<u8>,
    },
    SemanticsAction {
        request_generation: u64,
        view: ViewGeneration,
        node_generation: u64,
        action: u32,
        payload: Vec<u8>,
    },
}

#[derive(Clone, Debug)]
enum OwnedPlatformEvent {
    Pointer {
        pointer: u64,
        phase: u32,
        position: Point,
        delta: Point,
        buttons: u64,
        modifiers: u64,
        device_kind: u32,
        monotonic_ns: u64,
    },
    Key {
        physical: u32,
        logical: u32,
        action: u32,
        modifiers: u64,
        monotonic_ns: u64,
        repeat: bool,
    },
    Ime {
        transaction: u64,
        kind: u32,
        native_index_unit: NativeTextIndexUnit,
        replacement: Option<NativeTextRange>,
        selection: NativeTextRange,
        marked: Option<NativeTextRange>,
        candidate_rect: Rect,
        action: u32,
        input_context: u32,
        sensitive_field: bool,
        segments: Vec<ImeTextSegment>,
        text: String,
    },
    ImeRequest(ImeRequest),
    Lifecycle {
        kind: u32,
        display_id: u64,
        metrics: ViewMetrics,
    },
}

fn next_adapter_id() -> u64 {
    NEXT_ADAPTER_ID.fetch_add(1, Ordering::Relaxed)
}

fn validate_view_metrics(metrics: ViewMetrics) -> Result<(), NullError> {
    if metrics.logical_size.width.is_finite()
        && metrics.logical_size.height.is_finite()
        && metrics.logical_size.width >= 0.0
        && metrics.logical_size.height >= 0.0
        && metrics.device_pixel_ratio.is_finite()
        && metrics.device_pixel_ratio > 0.0
    {
        Ok(())
    } else {
        Err(NullError::InvalidMetrics)
    }
}

fn validate_payload_size(payload: &[u8]) -> Result<(), NullError> {
    if payload.len() > MAX_CALLBACK_PAYLOAD_BYTES {
        Err(NullError::PayloadTooLarge {
            maximum: MAX_CALLBACK_PAYLOAD_BYTES,
            actual: payload.len(),
        })
    } else {
        Ok(())
    }
}

fn validate_native_range(range: NativeTextRange) -> Result<(), NullError> {
    if range.start <= range.end {
        Ok(())
    } else {
        Err(NullError::InvalidTextRange)
    }
}

fn validate_optional_native_range(range: Option<NativeTextRange>) -> Result<(), NullError> {
    match range {
        Some(range) => validate_native_range(range),
        None => Ok(()),
    }
}

fn validate_ime_response_payload(response: &ImeResponse<'_>) -> Result<(), NullError> {
    validate_payload_size(response.text.as_bytes())?;
    if response.segments.len() > MAX_CALLBACK_SEGMENTS {
        return Err(NullError::PayloadTooLarge {
            maximum: MAX_CALLBACK_SEGMENTS,
            actual: response.segments.len(),
        });
    }
    validate_optional_native_range(response.text_range)?;
    validate_native_range(response.selection)?;
    validate_optional_native_range(response.marked)?;
    for segment in response.segments {
        validate_native_range(segment.range)?;
    }
    validate_rect(&response.text_rect)?;
    Ok(())
}

fn copy_platform_event(
    event: &PlatformEvent<'_>,
) -> Result<(OwnedPlatformEvent, Option<ImeRequest>), NullError> {
    match *event {
        PlatformEvent::Pointer {
            pointer,
            phase,
            position,
            delta,
            buttons,
            modifiers,
            device_kind,
            monotonic_ns,
        } => {
            validate_point(&position)?;
            validate_point(&delta)?;
            Ok((
                OwnedPlatformEvent::Pointer {
                    pointer,
                    phase,
                    position,
                    delta,
                    buttons,
                    modifiers,
                    device_kind,
                    monotonic_ns,
                },
                None,
            ))
        }
        PlatformEvent::Key {
            physical,
            logical,
            action,
            modifiers,
            monotonic_ns,
            repeat,
        } => Ok((
            OwnedPlatformEvent::Key {
                physical,
                logical,
                action,
                modifiers,
                monotonic_ns,
                repeat,
            },
            None,
        )),
        PlatformEvent::Ime {
            transaction,
            kind,
            native_index_unit,
            replacement,
            selection,
            marked,
            candidate_rect,
            action,
            input_context,
            sensitive_field,
            segments,
            text,
        } => {
            validate_payload_size(text.as_bytes())?;
            if segments.len() > MAX_CALLBACK_SEGMENTS {
                return Err(NullError::PayloadTooLarge {
                    maximum: MAX_CALLBACK_SEGMENTS,
                    actual: segments.len(),
                });
            }
            validate_optional_native_range(replacement)?;
            validate_native_range(selection)?;
            validate_optional_native_range(marked)?;
            for segment in segments {
                validate_native_range(segment.range)?;
            }
            validate_rect(&candidate_rect)?;
            Ok((
                OwnedPlatformEvent::Ime {
                    transaction,
                    kind,
                    native_index_unit,
                    replacement,
                    selection,
                    marked,
                    candidate_rect,
                    action,
                    input_context,
                    sensitive_field,
                    segments: segments.to_vec(),
                    text: text.to_owned(),
                },
                None,
            ))
        }
        PlatformEvent::ImeRequest(request) => {
            validate_optional_native_range(request.range)?;
            validate_point(&request.point)?;
            Ok((OwnedPlatformEvent::ImeRequest(request), Some(request)))
        }
        PlatformEvent::Lifecycle {
            kind,
            display_id,
            metrics,
        } => {
            validate_view_metrics(metrics)?;
            Ok((
                OwnedPlatformEvent::Lifecycle {
                    kind,
                    display_id,
                    metrics,
                },
                None,
            ))
        }
    }
}

fn borrowed_platform_event(event: &OwnedPlatformEvent) -> PlatformEvent<'_> {
    match event {
        OwnedPlatformEvent::Pointer {
            pointer,
            phase,
            position,
            delta,
            buttons,
            modifiers,
            device_kind,
            monotonic_ns,
        } => PlatformEvent::Pointer {
            pointer: *pointer,
            phase: *phase,
            position: *position,
            delta: *delta,
            buttons: *buttons,
            modifiers: *modifiers,
            device_kind: *device_kind,
            monotonic_ns: *monotonic_ns,
        },
        OwnedPlatformEvent::Key {
            physical,
            logical,
            action,
            modifiers,
            monotonic_ns,
            repeat,
        } => PlatformEvent::Key {
            physical: *physical,
            logical: *logical,
            action: *action,
            modifiers: *modifiers,
            monotonic_ns: *monotonic_ns,
            repeat: *repeat,
        },
        OwnedPlatformEvent::Ime {
            transaction,
            kind,
            native_index_unit,
            replacement,
            selection,
            marked,
            candidate_rect,
            action,
            input_context,
            sensitive_field,
            segments,
            text,
        } => PlatformEvent::Ime {
            transaction: *transaction,
            kind: *kind,
            native_index_unit: *native_index_unit,
            replacement: *replacement,
            selection: *selection,
            marked: *marked,
            candidate_rect: *candidate_rect,
            action: *action,
            input_context: *input_context,
            sensitive_field: *sensitive_field,
            segments,
            text,
        },
        OwnedPlatformEvent::ImeRequest(request) => PlatformEvent::ImeRequest(*request),
        OwnedPlatformEvent::Lifecycle {
            kind,
            display_id,
            metrics,
        } => PlatformEvent::Lifecycle {
            kind: *kind,
            display_id: *display_id,
            metrics: *metrics,
        },
    }
}

fn validate_semantics_node(node: &SemanticsNode) -> Result<(), NullError> {
    if node.generation == 0 {
        return Err(NullError::InvalidGeneration {
            kind: GenerationKind::SemanticsNode,
            generation: node.generation,
        });
    }
    if (node.selection_utf16.is_some() || !node.attributed_text.is_empty())
        && node.text_layout.is_none()
    {
        return Err(NullError::SemanticsTextLayoutRequired {
            node_generation: node.generation,
        });
    }
    if let Some(layout) = node.text_layout
        && layout.0 == 0
    {
        return Err(NullError::InvalidGeneration {
            kind: GenerationKind::TextLayout,
            generation: layout.0,
        });
    }
    if let Some((start, end)) = node.selection_utf16
        && start > end
    {
        return Err(NullError::InvalidTextRange);
    }
    validate_rect(&node.bounds)?;
    crate::null::scene::validate_transform(&node.transform)?;
    Ok(())
}

fn validate_headless_metrics(metrics: HeadlessMetrics) -> Result<(), NullError> {
    if !metrics.logical_size.width.is_finite()
        || !metrics.logical_size.height.is_finite()
        || !metrics.device_pixel_ratio.is_finite()
        || metrics.logical_size.width <= 0.0
        || metrics.logical_size.height <= 0.0
        || metrics.device_pixel_ratio <= 0.0
        || metrics.physical_size.width == 0
        || metrics.physical_size.height == 0
    {
        return Err(NullError::InvalidHeadlessMetrics);
    }
    let expected_width =
        rounded_physical_extent(metrics.logical_size.width, metrics.device_pixel_ratio)
            .ok_or(NullError::InvalidHeadlessMetrics)?;
    let expected_height =
        rounded_physical_extent(metrics.logical_size.height, metrics.device_pixel_ratio)
            .ok_or(NullError::InvalidHeadlessMetrics)?;
    if expected_width == metrics.physical_size.width
        && expected_height == metrics.physical_size.height
    {
        Ok(())
    } else {
        Err(NullError::InvalidHeadlessMetrics)
    }
}

fn rounded_physical_extent(logical_extent: f32, device_pixel_ratio: f32) -> Option<u32> {
    let scaled = logical_extent * device_pixel_ratio;
    if !scaled.is_finite() || scaled <= 0.0 {
        return None;
    }
    let rounded = scaled.round();
    if rounded < 1.0 || rounded >= 4_294_967_296.0 {
        None
    } else {
        Some(rounded as u32)
    }
}

fn render_commands(
    commands: &[SceneCommand],
    base_transform: Transform,
    inherited_clips: &[Rect],
    metrics: HeadlessMetrics,
    output: &mut [u8],
) -> Result<(), NullError> {
    for command in commands {
        match command {
            SceneCommand::Rect {
                bounds,
                transform,
                clips,
                paint,
            } => {
                let effective_transform = concat_transforms(base_transform, *transform);
                let clip_rects = effective_clips(base_transform, clips, inherited_clips)?;
                rasterize_solid_rect(
                    *bounds,
                    effective_transform,
                    &clip_rects,
                    paint,
                    metrics,
                    output,
                )?;
            }
            SceneCommand::Picture {
                picture,
                transform,
                clips,
            } => {
                let effective_transform = concat_transforms(base_transform, *transform);
                let clip_rects = effective_clips(base_transform, clips, inherited_clips)?;
                render_commands(
                    picture.commands(),
                    effective_transform,
                    &clip_rects,
                    metrics,
                    output,
                )?;
            }
            SceneCommand::Path {
                path,
                transform,
                clips,
                paint,
            } => {
                validate_path(path)?;
                validate_transform(transform)?;
                validate_clip_shapes(clips)?;
                validate_paint(paint)?;
            }
            SceneCommand::Texture {
                texture,
                destination,
                transform,
                clips,
                paint,
            } => {
                validate_texture_consistency(texture)?;
                validate_rect(destination)?;
                validate_transform(transform)?;
                validate_clip_shapes(clips)?;
                validate_paint(paint)?;
            }
            SceneCommand::Paragraph {
                paragraph,
                origin,
                transform,
                clips,
            } => {
                validate_point(origin)?;
                validate_transform(transform)?;
                validate_clip_shapes(clips)?;
                if !paragraph.width().is_finite()
                    || !paragraph.height().is_finite()
                    || paragraph.line_count() == 0
                {
                    return Err(NullError::InternalInconsistency);
                }
            }
            SceneCommand::BeginLayer {
                bounds,
                transform,
                clips,
                paint,
            } => {
                validate_rect(bounds)?;
                validate_transform(transform)?;
                validate_clip_shapes(clips)?;
                validate_paint(paint)?;
            }
            SceneCommand::EndLayer => {}
        }
    }
    Ok(())
}

fn validate_clip_shapes(clips: &[crate::null::scene::ClipShape]) -> Result<(), NullError> {
    for clip in clips {
        validate_rect(&clip.bounds)?;
        validate_transform(&clip.transform)?;
    }
    Ok(())
}

fn validate_texture_consistency(texture: &NullTexture) -> Result<(), NullError> {
    let size = texture.size();
    let width = usize::try_from(size.width).map_err(|_| NullError::InternalInconsistency)?;
    let height = usize::try_from(size.height).map_err(|_| NullError::InternalInconsistency)?;
    let expected = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(NullError::InternalInconsistency)?;
    if texture.pixels().len() == expected && size.width != 0 && size.height != 0 {
        Ok(())
    } else {
        Err(NullError::InternalInconsistency)
    }
}

fn effective_clips(
    base_transform: Transform,
    clips: &[crate::null::scene::ClipShape],
    inherited_clips: &[Rect],
) -> Result<Vec<Rect>, NullError> {
    let mut output = inherited_clips.to_vec();
    for clip in clips {
        let transformed = transformed_rect_bounds(
            clip.bounds,
            concat_transforms(base_transform, clip.transform),
        );
        if !transformed.origin.x.is_finite()
            || !transformed.origin.y.is_finite()
            || !transformed.size.width.is_finite()
            || !transformed.size.height.is_finite()
        {
            return Err(NullError::InvalidTransform);
        }
        output.push(transformed);
    }
    Ok(output)
}

fn rasterize_solid_rect(
    bounds: Rect,
    transform: Transform,
    clips: &[Rect],
    paint: &crate::contract::Paint,
    metrics: HeadlessMetrics,
    output: &mut [u8],
) -> Result<(), NullError> {
    let color = match &paint.source {
        crate::contract::PaintSource::Solid(color) => *color,
        crate::contract::PaintSource::LinearGradient { .. } => return Ok(()),
    };
    if paint.effect.is_some() {
        return Ok(());
    }
    let mut rectangle = transformed_rect_bounds(bounds, transform);
    if !rectangle.origin.x.is_finite()
        || !rectangle.origin.y.is_finite()
        || !rectangle.size.width.is_finite()
        || !rectangle.size.height.is_finite()
    {
        return Err(NullError::InvalidTransform);
    }
    if rectangle.size.width <= 0.0 || rectangle.size.height <= 0.0 {
        return Ok(());
    }
    for clip in clips {
        match intersect_rects(rectangle, *clip) {
            Some(intersection) => rectangle = intersection,
            None => return Ok(()),
        }
    }

    let ratio = metrics.device_pixel_ratio;
    let left = (rectangle.origin.x * ratio).floor();
    let right = ((rectangle.origin.x + rectangle.size.width) * ratio).ceil();
    let top = (rectangle.origin.y * ratio).floor();
    let bottom = ((rectangle.origin.y + rectangle.size.height) * ratio).ceil();
    if !left.is_finite() || !right.is_finite() || !top.is_finite() || !bottom.is_finite() {
        return Err(NullError::InvalidTransform);
    }
    let x_start = clamp_coordinate(left, metrics.physical_size.width);
    let x_end = clamp_coordinate(right, metrics.physical_size.width);
    let y_start = clamp_coordinate(top, metrics.physical_size.height);
    let y_end = clamp_coordinate(bottom, metrics.physical_size.height);
    if x_start >= x_end || y_start >= y_end {
        return Ok(());
    }

    let width = usize::try_from(metrics.physical_size.width)
        .map_err(|_| NullError::InvalidHeadlessMetrics)?;
    for row in y_start..y_end {
        for column in x_start..x_end {
            let row_index = usize::try_from(row).map_err(|_| NullError::InternalInconsistency)?;
            let column_index =
                usize::try_from(column).map_err(|_| NullError::InternalInconsistency)?;
            let offset = (row_index * width + column_index) * 4;
            if offset + 4 > output.len() {
                return Err(NullError::InternalInconsistency);
            }
            blend_premultiplied_pixel(&mut output[offset..offset + 4], color);
        }
    }
    Ok(())
}

fn intersect_rects(first: Rect, second: Rect) -> Option<Rect> {
    let left = first.origin.x.max(second.origin.x);
    let top = first.origin.y.max(second.origin.y);
    let right = (first.origin.x + first.size.width).min(second.origin.x + second.size.width);
    let bottom = (first.origin.y + first.size.height).min(second.origin.y + second.size.height);
    if right > left && bottom > top {
        Some(Rect {
            origin: Point { x: left, y: top },
            size: crate::contract::Size {
                width: right - left,
                height: bottom - top,
            },
        })
    } else {
        None
    }
}

fn clamp_coordinate(value: f32, maximum: u32) -> u32 {
    if value <= 0.0 {
        0
    } else if value >= maximum as f32 {
        maximum
    } else {
        value as u32
    }
}

fn blend_premultiplied_pixel(pixel: &mut [u8], color: crate::contract::Color) {
    if pixel.len() != 4 {
        return;
    }
    let source_alpha = color.alpha.clamp(0.0, 1.0);
    let inverse_alpha = 1.0 - source_alpha;
    let sources = [
        color.red * source_alpha,
        color.green * source_alpha,
        color.blue * source_alpha,
        source_alpha,
    ];
    for channel in 0..4 {
        let destination = f32::from(pixel[channel]) / 255.0;
        pixel[channel] = normalized_to_byte(sources[channel] + destination * inverse_alpha);
    }
}

fn normalized_to_byte(value: f32) -> u8 {
    let scaled = (value.clamp(0.0, 1.0) * 255.0).round();
    if scaled <= 0.0 {
        0
    } else if scaled >= 255.0 {
        255
    } else {
        scaled as u8
    }
}
