//! Public-interface contract tests for bounded local diagnostics.

mod support;

use oxyflut_diagnostics::{
    APPLICATION_LOCAL_DIAGNOSTIC_FILE_NAME, ContractViolation, CorrelationRejection,
    DiagnosticContext, DiagnosticEmission, DiagnosticEmitError, DiagnosticEvent,
    DiagnosticFieldDeclaration, DiagnosticRecordBuilder, DiagnosticRecorder, DiagnosticScope,
    DiagnosticValue, DiagnosticValueKind, FiniteDiagnosticNumber, LocalDiagnosticAdmission,
    LocalDiagnosticDestination, LocalDiagnosticSink, LocalDiagnosticSinkAdmission,
    LocalDiagnosticSinkDropCounts, MachineLocalDiagnosticSink, MemoryDiagnosticSink, OxyError,
    SamplingPolicy, SamplingRate, ScopedDiagnosticId,
};
use std::fs;
use std::num::NonZeroU32;
use std::sync::atomic::{AtomicU64, Ordering};
use support::validation::{
    assert_positions_increasing, scoped_parts, validate_authoritative_schema_contract,
    validate_embedded_registry_matches_authoritative, validate_schema_record,
};
use support::{ScratchDirectory, TestFailure, TestResult};

const SAMPLE_RECORD_JSON: &str = "{\"schemaVersion\":\"3.0.0\",\"registryVersion\":\"2.0.0\",\"name\":\"runtime.lifecycle\",\"monotonicNs\":1,\"runtimeId\":\"0000000000000001:0000000000000001\",\"fields\":{\"state\":{\"value\":1}}}";

#[test]
fn machine_local_admission_accepts_only_declared_verified_destinations() -> TestResult {
    validate_schema_record(SAMPLE_RECORD_JSON)?;
    let destinations = [
        LocalDiagnosticDestination::UserSelectedMachineLocalFile,
        LocalDiagnosticDestination::UserEnabledApplicationLocalFile,
        LocalDiagnosticDestination::UserEnabledMemoryBuffer,
    ];
    let mut unconfigured = LocalDiagnosticAdmission::new();
    for destination in destinations {
        assert_destination_is_closed(destination);
        assert_eq!(
            unconfigured.open_local(destination, NonZeroU32::MIN).err(),
            Some(OxyError::Unsupported)
        );
    }

    let mut admission = LocalDiagnosticAdmission::new();
    assert_eq!(
        admission
            .authorize_user_selected_machine_local_file("relative-diagnostics.jsonl")
            .err(),
        Some(OxyError::InvalidInput)
    );
    let scratch = ScratchDirectory::new("admission")?;
    let missing_parent_file = scratch
        .path()
        .join("missing-parent")
        .join("diagnostics.jsonl");
    assert!(
        admission
            .authorize_user_selected_machine_local_file(&missing_parent_file)
            .is_err()
    );

    let selected_file = scratch.path().join("user-selected.jsonl");
    admission.authorize_user_selected_machine_local_file(&selected_file)?;
    let selected_sink = admission.open_local(
        LocalDiagnosticDestination::UserSelectedMachineLocalFile,
        NonZeroU32::MIN,
    )?;
    selected_sink.try_emit(SAMPLE_RECORD_JSON.as_bytes())?;
    drop(selected_sink);
    assert_eq!(
        fs::read_to_string(&selected_file)?,
        format!("{SAMPLE_RECORD_JSON}\n")
    );

    admission.enable_application_local_file(scratch.path())?;
    let application_sink = admission.open_local(
        LocalDiagnosticDestination::UserEnabledApplicationLocalFile,
        NonZeroU32::MIN,
    )?;
    application_sink.try_emit(SAMPLE_RECORD_JSON.as_bytes())?;
    drop(application_sink);
    assert_eq!(
        fs::read_to_string(scratch.path().join(APPLICATION_LOCAL_DIAGNOSTIC_FILE_NAME))?,
        format!("{SAMPLE_RECORD_JSON}\n")
    );

    admission.enable_memory_buffer();
    let memory_sink = admission.open_local(
        LocalDiagnosticDestination::UserEnabledMemoryBuffer,
        NonZeroU32::MIN,
    )?;
    memory_sink.try_emit(SAMPLE_RECORD_JSON.as_bytes())?;
    match &memory_sink {
        MachineLocalDiagnosticSink::Memory(memory) => {
            assert_eq!(memory.snapshot_records()?.len(), 1);
        }
        MachineLocalDiagnosticSink::File(_) => {
            return Err(TestFailure::new("memory admission opened a file sink"));
        }
    }
    Ok(())
}

#[test]
fn file_sink_rotates_bounded_newline_delimited_output() -> TestResult {
    let scratch = ScratchDirectory::new("rotation")?;
    let diagnostic_file = scratch.path().join("rotating.jsonl");
    let mut admission = LocalDiagnosticAdmission::new();
    admission.authorize_user_selected_machine_local_file(&diagnostic_file)?;
    let capacity = NonZeroU32::new(6200)
        .ok_or_else(|| TestFailure::new("rotation test capacity must be nonzero"))?;
    let sink = admission.open_local(
        LocalDiagnosticDestination::UserSelectedMachineLocalFile,
        capacity,
    )?;
    let mut emitted = 0_usize;
    for _ in 0..100_000 {
        if sink.try_emit(SAMPLE_RECORD_JSON.as_bytes()).is_ok() {
            emitted += 1;
        }
        if emitted == 6100 {
            break;
        }
        std::thread::yield_now();
    }
    assert_eq!(emitted, 6100);
    drop(sink);

    let backup_file = diagnostic_file.with_file_name("rotating.jsonl.1");
    let active = fs::read_to_string(&diagnostic_file)?;
    let backup = fs::read_to_string(&backup_file)?;
    assert_eq!(active.lines().count() + backup.lines().count(), 6100);
    assert!(
        fs::metadata(&diagnostic_file)?.len() <= oxyflut_diagnostics::MAX_DIAGNOSTIC_FILE_BYTES
    );
    assert!(fs::metadata(&backup_file)?.len() <= oxyflut_diagnostics::MAX_DIAGNOSTIC_FILE_BYTES);
    Ok(())
}

#[test]
fn file_sink_io_failure_is_counted_and_rejects_promptly() -> TestResult {
    let scratch = ScratchDirectory::new("io-failure")?;
    let diagnostic_file = scratch.path().join("failing.jsonl");
    fs::create_dir(scratch.path().join("failing.jsonl.1"))?;
    let mut admission = LocalDiagnosticAdmission::new();
    admission.authorize_user_selected_machine_local_file(&diagnostic_file)?;
    let capacity = NonZeroU32::new(6200)
        .ok_or_else(|| TestFailure::new("failure test capacity must be nonzero"))?;
    let sink = admission.open_local(
        LocalDiagnosticDestination::UserSelectedMachineLocalFile,
        capacity,
    )?;
    let file_sink = match &sink {
        MachineLocalDiagnosticSink::File(file) => file,
        MachineLocalDiagnosticSink::Memory(_) => {
            return Err(TestFailure::new("file admission returned a memory sink"));
        }
    };
    // Rotation failure is observed only after the background worker writes enough bytes to rotate
    // and fails to replace the backup path. Wait on a finite wall-clock deadline with short sleeps
    // so the test neither depends on CPU-versus-disk throughput ratios nor hangs forever.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while !file_sink.is_failed() {
        if std::time::Instant::now() >= deadline {
            return Err(TestFailure::new(
                "file sink did not observe the rotation failure before the deadline",
            ));
        }
        if sink.try_emit(SAMPLE_RECORD_JSON.as_bytes()).is_err() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    assert!(file_sink.is_failed());
    assert!(sink.drop_counts().sink_failures > 0);
    assert_eq!(
        sink.try_emit(SAMPLE_RECORD_JSON.as_bytes()).err(),
        Some(OxyError::SubstrateFailure)
    );
    Ok(())
}

#[test]
fn recorder_drop_counts_include_asynchronous_file_worker_loss_exactly_once() -> TestResult {
    let scratch = ScratchDirectory::new("recorder-async-loss")?;
    let diagnostic_file = scratch.path().join("recorder-fail.jsonl");
    // A directory at the rotation backup path makes every rotation attempt fail, so the worker
    // discards accepted-but-unwritten records asynchronously once the active file fills.
    fs::create_dir(scratch.path().join("recorder-fail.jsonl.1"))?;
    let mut admission = LocalDiagnosticAdmission::new();
    admission.authorize_user_selected_machine_local_file(&diagnostic_file)?;
    let capacity = NonZeroU32::new(6200)
        .ok_or_else(|| TestFailure::new("async-loss test capacity must be nonzero"))?;
    let sink = admission.open_local(
        LocalDiagnosticDestination::UserSelectedMachineLocalFile,
        capacity,
    )?;
    let recorder = DiagnosticRecorder::new(sink);
    let runtime = recorder.correlation().open_runtime()?;
    let context = DiagnosticContext::runtime(runtime);
    let lifecycle_fields = [
        ("state", DiagnosticValue::Integer(1)),
        ("reason", DiagnosticValue::Integer(0)),
    ];
    let mut monotonic_ns = 10_u64;
    let mut synchronous_sink_failures = 0_u64;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    loop {
        let file_failed = match recorder.sink() {
            MachineLocalDiagnosticSink::File(file) => file.is_failed(),
            MachineLocalDiagnosticSink::Memory(_) => {
                return Err(TestFailure::new("file admission returned a memory sink"));
            }
        };
        if file_failed {
            break;
        }
        if std::time::Instant::now() >= deadline {
            return Err(TestFailure::new(
                "file worker did not observe the rotation failure before the deadline",
            ));
        }
        let outcome = recorder.emit(
            DiagnosticEvent::RuntimeLifecycle,
            context,
            monotonic_ns,
            &lifecycle_fields,
        )?;
        monotonic_ns = monotonic_ns.saturating_add(1);
        match outcome {
            DiagnosticEmission::Emitted => {}
            DiagnosticEmission::QueueFull => {
                std::thread::sleep(std::time::Duration::from_millis(1))
            }
            DiagnosticEmission::SinkFailed => {
                synchronous_sink_failures = synchronous_sink_failures.saturating_add(1);
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            DiagnosticEmission::SampledOut => {
                return Err(TestFailure::new("default policy must not sample out"));
            }
        }
    }

    let counts = recorder.drop_counts();
    let sink_counts = recorder.sink().drop_counts();
    // The sink baseline was zero at recorder construction, so recorder counters must equal the
    // sink counters exactly: no synchronous rejection is double-counted, and no asynchronous
    // worker loss is omitted.
    assert_eq!(counts.queue_full, sink_counts.queue_full);
    assert_eq!(counts.sink_failures, sink_counts.sink_failures);
    // The record that triggered the failed rotation was accepted into the queue before being
    // discarded, so at least one asynchronous loss must be present beyond synchronous rejections.
    assert!(
        counts.sink_failures > synchronous_sink_failures,
        "asynchronous worker loss absent from recorder drop counters"
    );

    // A synchronous rejection after the failure transition is still counted exactly once.
    let before = recorder.drop_counts().sink_failures;
    assert_eq!(
        recorder.emit(
            DiagnosticEvent::RuntimeLifecycle,
            context,
            monotonic_ns,
            &lifecycle_fields
        )?,
        DiagnosticEmission::SinkFailed
    );
    assert_eq!(recorder.drop_counts().sink_failures, before + 1);
    assert_eq!(
        recorder.drop_counts().sink_failures,
        recorder.sink().drop_counts().sink_failures
    );
    Ok(())
}

#[test]
fn recorder_drop_counts_exclude_sink_loss_predating_recorder_ownership() -> TestResult {
    let memory = memory_sink(1)?;
    memory.try_emit(SAMPLE_RECORD_JSON.as_bytes())?;
    assert_eq!(
        memory.try_emit(SAMPLE_RECORD_JSON.as_bytes()).err(),
        Some(OxyError::ResourceLimit)
    );
    assert_eq!(memory.drop_counts().queue_full, 1);

    let recorder = DiagnosticRecorder::new(memory);
    assert_eq!(recorder.drop_counts().queue_full, 0);
    assert_eq!(recorder.drop_counts().sink_failures, 0);
    assert_eq!(recorder.sink().drop_counts().queue_full, 1);

    recorder.sink().try_pop_record()?;
    let runtime = recorder.correlation().open_runtime()?;
    let context = DiagnosticContext::runtime(runtime);
    let lifecycle_fields = [
        ("state", DiagnosticValue::Integer(1)),
        ("reason", DiagnosticValue::Integer(0)),
    ];
    assert_eq!(
        recorder.emit(
            DiagnosticEvent::RuntimeLifecycle,
            context,
            10,
            &lifecycle_fields
        )?,
        DiagnosticEmission::Emitted
    );
    assert_eq!(
        recorder.emit(
            DiagnosticEvent::RuntimeLifecycle,
            context,
            11,
            &lifecycle_fields
        )?,
        DiagnosticEmission::QueueFull
    );
    assert_eq!(recorder.drop_counts().queue_full, 1);
    assert_eq!(recorder.sink().drop_counts().queue_full, 2);
    Ok(())
}

#[cfg(unix)]
#[test]
fn admission_resolves_symlinked_file_to_canonical_local_target() -> TestResult {
    let scratch = ScratchDirectory::new("symlink-admission")?;
    let target = scratch.path().join("target.jsonl");
    fs::write(&target, "")?;
    let link = scratch.path().join("link.jsonl");
    std::os::unix::fs::symlink(&target, &link)?;
    let mut admission = LocalDiagnosticAdmission::new();
    admission.authorize_user_selected_machine_local_file(&link)?;
    let sink = admission.open_local(
        LocalDiagnosticDestination::UserSelectedMachineLocalFile,
        NonZeroU32::MIN,
    )?;
    sink.try_emit(SAMPLE_RECORD_JSON.as_bytes())?;
    drop(sink);
    assert_eq!(
        fs::read_to_string(&target)?,
        format!("{SAMPLE_RECORD_JSON}\n")
    );
    Ok(())
}

#[test]
fn bounded_sinks_sampling_and_failures_are_counted_without_blocking() -> TestResult {
    let memory = memory_sink(1)?;
    memory.try_emit(SAMPLE_RECORD_JSON.as_bytes())?;
    assert_eq!(
        memory.try_emit(SAMPLE_RECORD_JSON.as_bytes()).err(),
        Some(OxyError::ResourceLimit)
    );
    assert_eq!(memory.drop_counts().queue_full, 1);
    assert_eq!(memory.dropped_records(), 1);
    assert_eq!(
        memory.try_pop_record()?.as_deref(),
        Some(SAMPLE_RECORD_JSON.as_bytes())
    );

    let recorder = DiagnosticRecorder::new(memory);
    let runtime = recorder.correlation().open_runtime()?;
    let context = DiagnosticContext::runtime(runtime);
    let lifecycle_fields = [
        ("state", DiagnosticValue::Integer(1)),
        ("reason", DiagnosticValue::Integer(0)),
    ];
    assert_eq!(
        recorder.emit(
            DiagnosticEvent::RuntimeLifecycle,
            context,
            10,
            &lifecycle_fields
        )?,
        DiagnosticEmission::Emitted
    );
    assert_eq!(
        recorder.emit(
            DiagnosticEvent::RuntimeLifecycle,
            context,
            11,
            &lifecycle_fields
        )?,
        DiagnosticEmission::QueueFull
    );
    assert_eq!(recorder.drop_counts().queue_full, 1);

    let failing_recorder = DiagnosticRecorder::new(FailingSink::default());
    let failing_runtime = failing_recorder.correlation().open_runtime()?;
    assert_eq!(
        failing_recorder.emit(
            DiagnosticEvent::RuntimeLifecycle,
            DiagnosticContext::runtime(failing_runtime),
            10,
            &lifecycle_fields
        )?,
        DiagnosticEmission::SinkFailed
    );
    assert_eq!(failing_recorder.drop_counts().sink_failures, 1);
    assert_eq!(failing_recorder.sink().dropped_records(), 1);

    let mut sampling_policy = SamplingPolicy::new();
    sampling_policy.set_rate(
        DiagnosticEvent::RuntimeLifecycle,
        SamplingRate::admit_none(),
    );
    let sampled_recorder =
        DiagnosticRecorder::with_sampling_policy(memory_sink(1)?, sampling_policy);
    let sampled_runtime = sampled_recorder.correlation().open_runtime()?;
    assert_eq!(
        sampled_recorder.emit(
            DiagnosticEvent::RuntimeLifecycle,
            DiagnosticContext::runtime(sampled_runtime),
            10,
            &lifecycle_fields
        )?,
        DiagnosticEmission::SampledOut
    );
    assert_eq!(sampled_recorder.drop_counts().sampled_out, 1);
    assert!(sampled_recorder.sink().is_empty()?);

    let correlation_recorder = DiagnosticRecorder::new(memory_sink(1)?);
    let stale_runtime = correlation_recorder.correlation().open_runtime()?;
    correlation_recorder
        .correlation()
        .close_runtime(stale_runtime)?;
    assert_eq!(
        correlation_recorder
            .emit(
                DiagnosticEvent::RuntimeLifecycle,
                DiagnosticContext::runtime(stale_runtime),
                10,
                &lifecycle_fields
            )
            .err(),
        Some(DiagnosticEmitError::Correlation(
            CorrelationRejection::StaleRuntime
        ))
    );
    assert_eq!(correlation_recorder.drop_counts().correlation_errors, 1);
    Ok(())
}

#[test]
fn correlation_enforces_monotonic_time_and_bounded_lifetimes() -> TestResult {
    let engine = oxyflut_diagnostics::CorrelationEngine::new();
    let runtime_a = engine.open_runtime()?;
    let view_a = engine.open_view(runtime_a)?;
    let frame_a = engine.begin_frame(view_a)?;
    let frame_context_a = DiagnosticContext::frame(runtime_a, view_a, frame_a);
    let stamp = engine.validate_context(frame_context_a, DiagnosticScope::Frame, 10)?;
    assert!(scoped_parts(&stamp.runtime_id().to_string()).is_some());
    assert!(
        scoped_parts(
            &stamp
                .view_id()
                .ok_or_else(|| TestFailure::new("frame stamp missing view id"))?
                .to_string()
        )
        .is_some()
    );
    assert!(
        scoped_parts(
            &stamp
                .frame_id()
                .ok_or_else(|| TestFailure::new("frame stamp missing frame id"))?
                .to_string()
        )
        .is_some()
    );
    engine.validate_context(frame_context_a, DiagnosticScope::Frame, 10)?;
    assert_eq!(
        engine
            .validate_context(frame_context_a, DiagnosticScope::Frame, 9)
            .err(),
        Some(CorrelationRejection::NonMonotonicTimestamp)
    );

    assert_eq!(
        engine
            .validate_context(
                DiagnosticContext::view(runtime_a, view_a),
                DiagnosticScope::Frame,
                11
            )
            .err(),
        Some(CorrelationRejection::MissingFrame)
    );
    assert_eq!(
        engine
            .validate_context(
                DiagnosticContext::runtime(runtime_a),
                DiagnosticScope::View,
                11
            )
            .err(),
        Some(CorrelationRejection::MissingView)
    );

    let runtime_b = engine.open_runtime()?;
    let view_b = engine.open_view(runtime_b)?;
    let frame_b = engine.begin_frame(view_b)?;
    assert_eq!(
        engine
            .validate_context(
                DiagnosticContext::frame(runtime_b, view_a, frame_a),
                DiagnosticScope::Frame,
                11
            )
            .err(),
        Some(CorrelationRejection::CrossRuntimeView)
    );
    assert_eq!(
        engine
            .validate_context(
                DiagnosticContext::frame(runtime_b, view_b, frame_a),
                DiagnosticScope::Frame,
                11
            )
            .err(),
        Some(CorrelationRejection::CrossRuntimeFrame)
    );
    engine.end_frame(frame_b)?;

    let foreign_engine = oxyflut_diagnostics::CorrelationEngine::new();
    assert_eq!(
        foreign_engine
            .validate_context(
                DiagnosticContext::runtime(runtime_a),
                DiagnosticScope::Runtime,
                10
            )
            .err(),
        Some(CorrelationRejection::StaleRuntime)
    );

    engine.end_frame(frame_a)?;
    assert_eq!(
        engine
            .validate_context(frame_context_a, DiagnosticScope::Frame, 11)
            .err(),
        Some(CorrelationRejection::StaleFrame)
    );
    engine.close_view(view_a)?;
    assert_eq!(
        engine
            .validate_context(
                DiagnosticContext::view(runtime_a, view_a),
                DiagnosticScope::View,
                11
            )
            .err(),
        Some(CorrelationRejection::StaleView)
    );
    engine.close_view(view_b)?;
    engine.close_runtime(runtime_b)?;
    assert_eq!(
        engine
            .validate_context(
                DiagnosticContext::runtime(runtime_b),
                DiagnosticScope::Runtime,
                11
            )
            .err(),
        Some(CorrelationRejection::StaleRuntime)
    );
    assert_eq!(
        engine.open_view(runtime_b).err(),
        Some(CorrelationRejection::StaleRuntime)
    );
    engine.close_runtime(runtime_a)?;

    let clock_engine = oxyflut_diagnostics::CorrelationEngine::new();
    let clock_runtime = clock_engine.open_runtime()?;
    let clock_context = DiagnosticContext::runtime(clock_runtime);
    let first = clock_engine.validate_context_now(clock_context, DiagnosticScope::Runtime)?;
    let second = clock_engine.validate_context_now(clock_context, DiagnosticScope::Runtime)?;
    assert!(second.monotonic_ns() >= first.monotonic_ns());
    clock_engine.close_runtime(clock_runtime)?;
    Ok(())
}

#[test]
fn engine_stamped_emissions_are_atomic_under_concurrency() -> TestResult {
    const THREADS: usize = 8;
    const ROUNDS: usize = 200;

    // Engine-stamped clock reads and reservations are atomic inside the correlation-state lock,
    // so concurrent validators can never reject one another as nonmonotonic. Every thread starts
    // at once to maximize overlap; post-fix this test cannot fail spuriously because serialized
    // clock reads are nondecreasing by construction.
    let engine = oxyflut_diagnostics::CorrelationEngine::new();
    let runtime = engine.open_runtime()?;
    let context = DiagnosticContext::runtime(runtime);
    let barrier = std::sync::Barrier::new(THREADS);
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..THREADS {
            let barrier = &barrier;
            let engine = &engine;
            handles.push(scope.spawn(move || {
                barrier.wait();
                for _ in 0..ROUNDS {
                    engine.validate_context_now(context, DiagnosticScope::Runtime)?;
                }
                Ok::<(), CorrelationRejection>(())
            }));
        }
        for handle in handles {
            match handle.join() {
                Ok(result) => result?,
                Err(_) => return Err(TestFailure::new("validate_context_now thread panicked")),
            }
        }
        Ok::<(), TestFailure>(())
    })?;
    engine.close_runtime(runtime)?;

    // The recorder's emit_now path uses the same atomic engine-stamped reservation, so concurrent
    // producers never observe a correlation rejection regardless of field-validation timing.
    let recorder = DiagnosticRecorder::new(memory_sink(1)?);
    let recorder_runtime = recorder.correlation().open_runtime()?;
    let recorder_context = DiagnosticContext::runtime(recorder_runtime);
    let lifecycle_fields = [
        ("state", DiagnosticValue::Integer(1)),
        ("reason", DiagnosticValue::Integer(0)),
    ];
    let recorder_barrier = std::sync::Barrier::new(THREADS);
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..THREADS {
            let barrier = &recorder_barrier;
            let recorder = &recorder;
            let fields = &lifecycle_fields;
            handles.push(scope.spawn(move || {
                barrier.wait();
                for _ in 0..ROUNDS {
                    recorder.emit_now(
                        DiagnosticEvent::RuntimeLifecycle,
                        recorder_context,
                        fields,
                    )?;
                }
                Ok::<(), DiagnosticEmitError>(())
            }));
        }
        for handle in handles {
            match handle.join() {
                Ok(result) => result?,
                Err(_) => return Err(TestFailure::new("emit_now thread panicked")),
            }
        }
        Ok::<(), TestFailure>(())
    })?;
    assert_eq!(recorder.drop_counts().correlation_errors, 0);
    Ok(())
}

#[test]
fn registry_privacy_and_version_validation_fail_closed() -> TestResult {
    assert_eq!(
        DiagnosticEvent::parse("clipboard.contents").err(),
        Some(ContractViolation::UnknownEventName)
    );
    assert_eq!(
        DiagnosticRecordBuilder::with_versions("4.0.0", "2.0.0", "runtime.lifecycle").err(),
        Some(ContractViolation::UnsupportedSchemaVersion)
    );
    assert_eq!(
        DiagnosticRecordBuilder::with_versions("3.0.0", "3.0.0", "runtime.lifecycle").err(),
        Some(ContractViolation::UnsupportedRegistryVersion)
    );
    assert_eq!(
        DiagnosticRecordBuilder::with_versions("3.0.0", "2.0.0", "platform.message").err(),
        Some(ContractViolation::UnknownEventName)
    );

    let mut builder = DiagnosticRecordBuilder::new(DiagnosticEvent::TextTransaction);
    for private_content_name in [
        "text",
        "clipboard",
        "clipboardText",
        "imeText",
        "accessibilityLabel",
        "path",
        "userPath",
        "messageBody",
    ] {
        assert_eq!(
            builder
                .insert_field(private_content_name, DiagnosticValue::Integer(1))
                .err(),
            Some(ContractViolation::UndeclaredField)
        );
    }
    assert_eq!(
        builder
            .insert_field("kind", DiagnosticValue::Boolean(true))
            .err(),
        Some(ContractViolation::WrongValueKind)
    );
    assert_eq!(
        builder
            .insert_field("kind", DiagnosticValue::Integer(9))
            .err(),
        Some(ContractViolation::EnumViolation)
    );
    assert_eq!(
        builder
            .insert_field("inputUnits", DiagnosticValue::Integer(-1))
            .err(),
        Some(ContractViolation::MinimumViolation)
    );
    assert_eq!(
        FiniteDiagnosticNumber::new(f64::NAN).err(),
        Some(ContractViolation::NonFiniteNumber)
    );
    assert_eq!(
        FiniteDiagnosticNumber::new(f64::INFINITY).err(),
        Some(ContractViolation::NonFiniteNumber)
    );

    builder.insert_field("kind", DiagnosticValue::Integer(1))?;
    assert_eq!(
        builder
            .insert_field("kind", DiagnosticValue::Integer(1))
            .err(),
        Some(ContractViolation::DuplicateField)
    );
    builder.insert_field("status", DiagnosticValue::Integer(1))?;
    builder.insert_field("inputUnits", DiagnosticValue::Integer(3))?;
    builder.insert_field("outputUnits", DiagnosticValue::Integer(2))?;
    let engine = oxyflut_diagnostics::CorrelationEngine::new();
    let runtime = engine.open_runtime()?;
    let view = engine.open_view(runtime)?;
    let stamp = engine.validate_context(
        DiagnosticContext::view(runtime, view),
        DiagnosticScope::View,
        10,
    )?;
    let record = builder.build(stamp)?;
    validate_schema_record(record.as_str())?;
    assert!(record.as_str().contains("\"inputUnits\":{\"value\":3}"));
    assert!(!record.as_str().contains("secret"));
    assert_scalar_value_model_is_closed()?;

    assert_eq!(
        ScopedDiagnosticId::parse("0000000000000000:0000000000000001")
            .map(|id| { (id.runtime_scope(), id.generation()) }),
        Ok((0, 1))
    );
    for malformed in [
        "",
        "0000000000000000:000000000000000",
        "0000000000000000-0000000000000001",
        "0000000000000000:000000000000000G",
        "0000000000000000:000000000000000A",
    ] {
        assert_eq!(
            ScopedDiagnosticId::parse(malformed).err(),
            Some(ContractViolation::MalformedIdentifier)
        );
    }

    let mut recovery_builder = DiagnosticRecordBuilder::new(DiagnosticEvent::RecoveryTransition);
    assert_eq!(
        recovery_builder
            .insert_field("attempt", DiagnosticValue::Integer(4))
            .err(),
        Some(ContractViolation::MaximumViolation)
    );

    let recorder = DiagnosticRecorder::new(memory_sink(1)?);
    let runtime = recorder.correlation().open_runtime()?;
    let view = recorder.correlation().open_view(runtime)?;
    let oversized = vec![("reason", DiagnosticValue::Integer(1)); 33];
    assert_eq!(
        recorder
            .emit(
                DiagnosticEvent::RuntimeLifecycle,
                DiagnosticContext::runtime(runtime),
                10,
                &oversized
            )
            .err(),
        Some(DiagnosticEmitError::Contract(
            ContractViolation::TooManyFields
        ))
    );
    assert_eq!(recorder.drop_counts().contract_errors, 1);
    assert_eq!(
        recorder
            .emit(
                DiagnosticEvent::TextTransaction,
                DiagnosticContext::view(runtime, view),
                11,
                &[("text", DiagnosticValue::Integer(1))]
            )
            .err(),
        Some(DiagnosticEmitError::Contract(
            ContractViolation::UndeclaredField
        ))
    );
    assert_eq!(recorder.drop_counts().contract_errors, 2);
    Ok(())
}

#[test]
fn encoded_records_match_schema_and_registry_authorities() -> TestResult {
    validate_authoritative_schema_contract()?;
    validate_embedded_registry_matches_authoritative()?;

    let all_event_recorder = DiagnosticRecorder::new(memory_sink(13)?);
    let all_runtime = all_event_recorder.correlation().open_runtime()?;
    let all_view = all_event_recorder.correlation().open_view(all_runtime)?;
    let all_frame = all_event_recorder.correlation().begin_frame(all_view)?;
    for (index, event) in DiagnosticEvent::ALL.iter().enumerate() {
        let declaration = event.declaration();
        let context = match declaration.scope() {
            DiagnosticScope::Runtime => DiagnosticContext::runtime(all_runtime),
            DiagnosticScope::View => DiagnosticContext::view(all_runtime, all_view),
            DiagnosticScope::Frame => DiagnosticContext::frame(all_runtime, all_view, all_frame),
        };
        let mut fields = Vec::new();
        for field in declaration.fields() {
            fields.push((field.name(), valid_registry_value(*field)?));
        }
        let monotonic_ns = u64::try_from(index)
            .map_err(|_| TestFailure::new("event index exceeds u64"))?
            .saturating_add(10);
        assert_eq!(
            all_event_recorder.emit(*event, context, monotonic_ns, &fields)?,
            DiagnosticEmission::Emitted
        );
    }
    let all_records = all_event_recorder.sink().snapshot_records()?;
    assert_eq!(all_records.len(), DiagnosticEvent::ALL.len());
    for (event, bytes) in DiagnosticEvent::ALL.iter().zip(all_records.iter()) {
        let encoded = std::str::from_utf8(bytes)?;
        let parsed = validate_schema_record(encoded)?;
        let root = parsed
            .as_object()
            .ok_or_else(|| TestFailure::new("parsed event record is not an object"))?;
        assert_eq!(
            root.get("name").and_then(|value| value.as_string()),
            Some(event.name())
        );
    }

    let recorder = DiagnosticRecorder::new(memory_sink(1)?);
    let runtime = recorder.correlation().open_runtime()?;
    let view = recorder.correlation().open_view(runtime)?;
    let frame = recorder.correlation().begin_frame(view)?;
    let fields = [
        ("targetNs", DiagnosticValue::Integer(200)),
        ("coalescedInvalidations", DiagnosticValue::Integer(2)),
        ("displayEpoch", DiagnosticValue::Integer(7)),
    ];
    assert_eq!(
        recorder.emit(
            DiagnosticEvent::FrameScheduled,
            DiagnosticContext::frame(runtime, view, frame),
            100,
            &fields
        )?,
        DiagnosticEmission::Emitted
    );
    let records = recorder.sink().snapshot_records()?;
    let encoded = records
        .first()
        .ok_or_else(|| TestFailure::new("memory sink did not retain the emitted record"))?;
    let encoded = std::str::from_utf8(encoded)?;
    let parsed = validate_schema_record(encoded)?;
    assert_positions_increasing(
        encoded,
        &[
            "\"schemaVersion\"",
            "\"registryVersion\"",
            "\"name\"",
            "\"monotonicNs\"",
            "\"runtimeId\"",
            "\"viewId\"",
            "\"frameId\"",
            "\"fields\"",
        ],
    )?;
    assert_positions_increasing(
        encoded,
        &[
            "\"coalescedInvalidations\"",
            "\"displayEpoch\"",
            "\"targetNs\"",
        ],
    )?;

    let root = parsed
        .as_object()
        .ok_or_else(|| TestFailure::new("parsed diagnostic root is not an object"))?;
    let runtime_id = root
        .get("runtimeId")
        .and_then(|value| value.as_string())
        .ok_or_else(|| TestFailure::new("runtimeId absent after schema validation"))?;
    let view_id = root
        .get("viewId")
        .and_then(|value| value.as_string())
        .ok_or_else(|| TestFailure::new("viewId absent after schema validation"))?;
    let frame_id = root
        .get("frameId")
        .and_then(|value| value.as_string())
        .ok_or_else(|| TestFailure::new("frameId absent after schema validation"))?;
    let runtime_parts = scoped_parts(runtime_id)
        .ok_or_else(|| TestFailure::new("runtimeId is not independently parseable"))?;
    let view_parts = scoped_parts(view_id)
        .ok_or_else(|| TestFailure::new("viewId is not independently parseable"))?;
    let frame_parts = scoped_parts(frame_id)
        .ok_or_else(|| TestFailure::new("frameId is not independently parseable"))?;
    assert_eq!(runtime_parts.0, view_parts.0);
    assert_eq!(runtime_parts.0, frame_parts.0);
    assert_ne!(runtime_parts.1, view_parts.1);
    assert_ne!(view_parts.1, frame_parts.1);
    Ok(())
}

/// A downstream-style sink implementing only the two pinned `LocalDiagnosticSink` contract
/// methods. It compiles as a `LocalDiagnosticSink` without the crate-local categorized-counter
/// extension; using it with `DiagnosticRecorder` would additionally require implementing
/// `LocalDiagnosticSinkDropCounts`, which downstream sinks are not required to provide.
#[derive(Default)]
struct PinnedContractOnlySink {
    dropped: AtomicU64,
}

impl LocalDiagnosticSink for PinnedContractOnlySink {
    fn try_emit(&self, _record: &[u8]) -> Result<(), OxyError> {
        self.dropped.fetch_add(1, Ordering::Relaxed);
        Err(OxyError::ResourceLimit)
    }

    fn dropped_records(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}

fn assert_is_local_diagnostic_sink<S: LocalDiagnosticSink>(sink: &S) -> &S {
    sink
}

#[test]
fn downstream_sink_implementing_only_pinned_contract_methods_is_a_local_diagnostic_sink() {
    let sink = PinnedContractOnlySink::default();
    let pinned: &PinnedContractOnlySink = assert_is_local_diagnostic_sink(&sink);
    assert_eq!(
        pinned.try_emit(SAMPLE_RECORD_JSON.as_bytes()).err(),
        Some(OxyError::ResourceLimit)
    );
    assert_eq!(pinned.dropped_records(), 1);
}

#[derive(Default)]
struct FailingSink {
    dropped: AtomicU64,
}

impl LocalDiagnosticSink for FailingSink {
    fn try_emit(&self, _record: &[u8]) -> Result<(), OxyError> {
        self.dropped.fetch_add(1, Ordering::Relaxed);
        Err(OxyError::SubstrateFailure)
    }

    fn dropped_records(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}

impl LocalDiagnosticSinkDropCounts for FailingSink {
    fn drop_counts(&self) -> oxyflut_diagnostics::SinkDropCounts {
        oxyflut_diagnostics::SinkDropCounts {
            queue_full: 0,
            sink_failures: self.dropped.load(Ordering::Relaxed),
        }
    }
}

fn memory_sink(capacity: u32) -> TestResult<MemoryDiagnosticSink> {
    let capacity = NonZeroU32::new(capacity)
        .ok_or_else(|| TestFailure::new("test requested a zero queue capacity"))?;
    let mut admission = LocalDiagnosticAdmission::new();
    admission.enable_memory_buffer();
    match admission.open_local(
        LocalDiagnosticDestination::UserEnabledMemoryBuffer,
        capacity,
    )? {
        MachineLocalDiagnosticSink::Memory(memory) => Ok(memory),
        MachineLocalDiagnosticSink::File(_) => {
            Err(TestFailure::new("memory admission returned a file sink"))
        }
    }
}

fn assert_destination_is_closed(destination: LocalDiagnosticDestination) {
    match destination {
        LocalDiagnosticDestination::UserSelectedMachineLocalFile => {}
        LocalDiagnosticDestination::UserEnabledApplicationLocalFile => {}
        LocalDiagnosticDestination::UserEnabledMemoryBuffer => {}
    }
}

fn valid_registry_value(declaration: DiagnosticFieldDeclaration) -> TestResult<DiagnosticValue> {
    match declaration.kind() {
        DiagnosticValueKind::Boolean => Ok(DiagnosticValue::Boolean(false)),
        DiagnosticValueKind::Integer => {
            if let Some(value) = declaration.enum_values().first() {
                return Ok(DiagnosticValue::Integer(*value));
            }
            if declaration.minimum().is_some_and(|minimum| minimum >= 1.0) {
                Ok(DiagnosticValue::Integer(1))
            } else {
                Ok(DiagnosticValue::Integer(0))
            }
        }
        DiagnosticValueKind::Number => {
            let value = declaration.minimum().unwrap_or(0.0);
            Ok(DiagnosticValue::Number(FiniteDiagnosticNumber::new(value)?))
        }
    }
}

fn assert_scalar_value_model_is_closed() -> TestResult {
    let finite = FiniteDiagnosticNumber::new(1.5)?;
    let values = [
        DiagnosticValue::Boolean(true),
        DiagnosticValue::Integer(1),
        DiagnosticValue::Number(finite),
    ];
    for value in values {
        match value {
            DiagnosticValue::Boolean(_) => {}
            DiagnosticValue::Integer(_) => {}
            DiagnosticValue::Number(_) => {}
        }
    }
    Ok(())
}
