//! Serialized-intake, ownership, wakeup, saturation, and candidate-surface tests.

use std::num::NonZeroUsize;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use oxyflut_platform::{
    CallbackDrain, CallbackIntake, CandidateCallbackIntake, InputEvent, KeyAction,
    NormalizedCallback, NormalizedEvent, OwnerIdentity, OxyError, PointerPhase, RawCallback,
    RawCallbackFamily, RawInputCallback, RawKeyEvent, RawPointerEvent, RuntimeId, ViewId,
};

fn capacity(value: usize) -> Result<NonZeroUsize, OxyError> {
    NonZeroUsize::new(value).ok_or(OxyError::InvalidInput)
}

fn wakeup_counter() -> (Arc<AtomicUsize>, impl Fn() + Send + Sync + 'static) {
    let count = Arc::new(AtomicUsize::new(0));
    let hook_count = Arc::clone(&count);
    (count, move || {
        hook_count.fetch_add(1, Ordering::SeqCst);
    })
}

fn owner_intake(drain: &mut CallbackDrain, view: u64) -> Result<CallbackIntake, OxyError> {
    drain.register_owner(RuntimeId::new(7), ViewId::new(view))
}

fn key_callback(monotonic_ns: u64, physical_key: u32) -> RawCallback {
    RawCallback {
        monotonic_ns,
        family: RawCallbackFamily::Input(RawInputCallback::Key(RawKeyEvent {
            physical_key,
            logical_key: physical_key + 1_000,
            action: KeyAction::Down,
            modifiers: 0,
        })),
    }
}

fn pointer_callback(monotonic_ns: u64, pointer: u64) -> RawCallback {
    RawCallback {
        monotonic_ns,
        family: RawCallbackFamily::Input(RawInputCallback::Pointer(RawPointerEvent {
            pointer,
            phase: PointerPhase::Move,
            x: 10.0,
            y: 20.0,
        })),
    }
}

fn nan_pointer_callback(monotonic_ns: u64) -> RawCallback {
    RawCallback {
        monotonic_ns,
        family: RawCallbackFamily::Input(RawInputCallback::Pointer(RawPointerEvent {
            pointer: 99,
            phase: PointerPhase::Move,
            x: f32::NAN,
            y: 20.0,
        })),
    }
}

#[test]
fn reentrant_submission_is_deferred_until_a_later_drain() -> Result<(), OxyError> {
    let (wakeups, wakeup) = wakeup_counter();
    let mut drain = CallbackDrain::new(capacity(4)?, wakeup);
    let intake = owner_intake(&mut drain, 1)?;
    intake.submit(pointer_callback(1, 1))?;
    assert_eq!(wakeups.load(Ordering::SeqCst), 1);

    let reentrant_intake = intake.clone();
    let mut submitted = false;
    let mut first_sequences = Vec::new();
    let mut application_mutations = 0usize;
    let first_report = drain.drain(|callback| {
        application_mutations += 1;
        first_sequences.push(callback.sequence);
        if !submitted {
            submitted = true;
            let submission = reentrant_intake.submit(pointer_callback(2, 2));
            assert!(submission.is_ok());
            assert_eq!(application_mutations, 1);
        }
    });

    assert_eq!(first_report.delivered, 1);
    assert_eq!(first_report.rejected, 0);
    assert_eq!(first_sequences, vec![0]);
    assert_eq!(application_mutations, 1);
    assert_eq!(drain.queued_len(), 1);
    assert_eq!(wakeups.load(Ordering::SeqCst), 2);

    let mut second_sequences = Vec::new();
    let second_report = drain.drain(|callback| {
        application_mutations += 1;
        second_sequences.push(callback.sequence);
    });
    assert_eq!(second_report.delivered, 1);
    assert_eq!(second_report.rejected, 0);
    assert_eq!(second_sequences, vec![1]);
    assert_eq!(application_mutations, 2);
    assert_eq!(drain.queued_len(), 0);
    assert_eq!(wakeups.load(Ordering::SeqCst), 2);
    Ok(())
}

#[test]
fn concurrent_producers_are_serialized_without_loss() -> Result<(), OxyError> {
    let (wakeups, wakeup) = wakeup_counter();
    let mut drain = CallbackDrain::new(capacity(128)?, wakeup);
    let intake = owner_intake(&mut drain, 2)?;

    let mut handles = Vec::new();
    for thread_index in 0u64..4 {
        let thread_intake = intake.clone();
        handles.push(thread::spawn(move || -> Result<(), OxyError> {
            for event_index in 0u64..16 {
                let pointer = thread_index * 16 + event_index;
                thread_intake.submit(pointer_callback(1, pointer))?;
            }
            Ok(())
        }));
    }
    for handle in handles {
        assert!(matches!(handle.join(), Ok(Ok(()))));
    }
    assert_eq!(wakeups.load(Ordering::SeqCst), 1);

    let mut delivered = Vec::new();
    let report = drain.drain(|callback| delivered.push(callback));
    assert_eq!(report.delivered, 64);
    assert_eq!(report.rejected, 0);
    assert_eq!(delivered.len(), 64);
    assert!(
        delivered
            .windows(2)
            .all(|pair| pair[0].sequence < pair[1].sequence)
    );

    let mut pointers = Vec::new();
    for callback in &delivered {
        if let NormalizedEvent::Input(InputEvent::Pointer(event)) = &callback.event {
            pointers.push(event.pointer);
        }
    }
    pointers.sort_unstable();
    let expected = (0u64..64).collect::<Vec<_>>();
    assert_eq!(pointers, expected);
    Ok(())
}

#[test]
fn wakeup_coalesces_while_pending_and_rearms_after_drain() -> Result<(), OxyError> {
    let (wakeups, wakeup) = wakeup_counter();
    let mut drain = CallbackDrain::new(capacity(8)?, wakeup);
    let intake = owner_intake(&mut drain, 3)?;

    intake.submit(key_callback(1, 1))?;
    intake.submit(key_callback(2, 2))?;
    intake.submit(key_callback(3, 3))?;
    assert_eq!(wakeups.load(Ordering::SeqCst), 1);

    let mut delivered = 0usize;
    let report = drain.drain(|_callback| {
        delivered += 1;
    });
    assert_eq!(report.delivered, 3);
    assert_eq!(delivered, 3);
    assert_eq!(wakeups.load(Ordering::SeqCst), 1);

    intake.submit(key_callback(4, 4))?;
    intake.submit(key_callback(5, 5))?;
    assert_eq!(wakeups.load(Ordering::SeqCst), 2);

    let report = drain.drain(|_callback| {});
    assert_eq!(report.delivered, 2);
    assert_eq!(wakeups.load(Ordering::SeqCst), 2);
    Ok(())
}

#[test]
fn submitting_thread_cannot_invoke_delivery_inline() -> Result<(), OxyError> {
    let (_wakeups, wakeup) = wakeup_counter();
    let mut drain = CallbackDrain::new(capacity(4)?, wakeup);
    let intake = owner_intake(&mut drain, 4)?;
    intake.submit(pointer_callback(1, 1))?;

    let drain_thread = thread::current().id();
    let mut worker_thread = None;
    let mut worker_failed = false;
    let mut delivery_threads = Vec::new();
    let worker_intake = intake.clone();
    let first_report = drain.drain(|_callback| {
        delivery_threads.push(thread::current().id());
        if worker_thread.is_none() && !worker_failed {
            let thread_intake = worker_intake.clone();
            let worker = thread::spawn(move || {
                let id = thread::current().id();
                (id, thread_intake.submit(pointer_callback(2, 2)))
            });
            match worker.join() {
                Ok((id, Ok(()))) => {
                    worker_thread = Some(id);
                }
                Ok((_id, Err(_submission_error))) => {
                    worker_failed = true;
                }
                Err(_join_error) => {
                    worker_failed = true;
                }
            }
        }
    });

    assert!(!worker_failed);
    assert_eq!(first_report.delivered, 1);
    assert_eq!(delivery_threads, vec![drain_thread]);
    assert!(worker_thread.is_some());
    assert_ne!(worker_thread, Some(drain_thread));
    assert_eq!(drain.queued_len(), 1);

    let mut later_delivery_threads = Vec::new();
    let second_report = drain.drain(|_callback| {
        later_delivery_threads.push(thread::current().id());
    });
    assert_eq!(second_report.delivered, 1);
    assert_eq!(later_delivery_threads, vec![drain_thread]);
    Ok(())
}

#[test]
fn saturation_returns_resource_limit_and_preserves_capacity() -> Result<(), OxyError> {
    let (_wakeups, wakeup) = wakeup_counter();
    let mut drain = CallbackDrain::new(capacity(2)?, wakeup);
    let intake = owner_intake(&mut drain, 5)?;

    intake.submit(key_callback(1, 1))?;
    assert_eq!(drain.queued_len(), 1);
    intake.submit(key_callback(2, 2))?;
    assert_eq!(drain.queued_len(), 2);
    assert_eq!(
        intake.submit(key_callback(3, 3)),
        Err(OxyError::ResourceLimit)
    );
    assert_eq!(drain.queued_len(), 2);

    let mut delivered = Vec::new();
    let report = drain.drain(|callback| delivered.push(callback.sequence));
    assert_eq!(report.delivered, 2);
    assert_eq!(report.rejected, 0);
    assert_eq!(delivered, vec![0, 1]);

    intake.submit(key_callback(3, 3))?;
    assert_eq!(drain.queued_len(), 1);
    Ok(())
}

#[test]
fn unknown_stale_and_closing_owners_are_rejected_and_drain_revalidates() -> Result<(), OxyError> {
    let (_wakeups, wakeup) = wakeup_counter();
    let mut drain = CallbackDrain::new(capacity(8)?, wakeup);

    let queued_intake = owner_intake(&mut drain, 6)?;
    let queued_owner = queued_intake.owner();
    queued_intake.submit(pointer_callback(1, 1))?;
    drain.begin_teardown(queued_owner)?;
    let mut delivered = 0usize;
    let report = drain.drain(|_callback| {
        delivered += 1;
    });
    assert_eq!(delivered, 0);
    assert_eq!(report.delivered, 0);
    assert_eq!(report.rejected, 1);

    let closing_intake = owner_intake(&mut drain, 7)?;
    let closing_owner = closing_intake.owner();
    drain.begin_teardown(closing_owner)?;
    assert_eq!(
        closing_intake.submit(pointer_callback(1, 2)),
        Err(OxyError::StaleOwner)
    );
    assert_eq!(
        closing_intake.submit(nan_pointer_callback(1)),
        Err(OxyError::StaleOwner)
    );

    let stale_intake = owner_intake(&mut drain, 8)?;
    let stale_owner = stale_intake.owner();
    drain.begin_teardown(stale_owner)?;
    let replacement_intake = drain.register_owner(RuntimeId::new(7), ViewId::new(8))?;
    assert_ne!(
        stale_owner.generation,
        replacement_intake.owner().generation
    );
    assert_eq!(
        stale_intake.submit(pointer_callback(1, 3)),
        Err(OxyError::StaleOwner)
    );
    replacement_intake.submit(pointer_callback(1, 4))?;

    let unknown_intake = owner_intake(&mut drain, 9)?;
    let unknown_owner = unknown_intake.owner();
    drain.begin_teardown(unknown_owner)?;
    drain.finish_teardown(unknown_owner)?;
    assert_eq!(
        unknown_intake.submit(pointer_callback(1, 5)),
        Err(OxyError::StaleOwner)
    );

    let report = drain.drain(|_callback| {});
    assert_eq!(report.delivered, 1);
    assert_eq!(report.rejected, 0);
    Ok(())
}

#[test]
fn candidate_trait_submits_without_policy_or_inline_state_mutation() -> Result<(), OxyError> {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<CallbackIntake>();
    assert_send_sync::<OwnerIdentity>();
    assert_send_sync::<NormalizedCallback>();
    assert_send_sync::<RuntimeId>();
    assert_send_sync::<ViewId>();

    let (_wakeups, wakeup) = wakeup_counter();
    let mut drain = CallbackDrain::new(capacity(2)?, wakeup);
    let intake = owner_intake(&mut drain, 10)?;
    let candidate: &dyn CandidateCallbackIntake = &intake;

    let mut application_mutations = 0usize;
    candidate.submit_raw(pointer_callback(1, 1))?;
    assert_eq!(application_mutations, 0);
    assert_eq!(drain.queued_len(), 1);

    let report = drain.drain(|callback| {
        assert!(matches!(
            callback.event,
            NormalizedEvent::Input(InputEvent::Pointer(_))
        ));
        application_mutations += 1;
    });
    assert_eq!(report.delivered, 1);
    assert_eq!(report.rejected, 0);
    assert_eq!(application_mutations, 1);
    Ok(())
}
