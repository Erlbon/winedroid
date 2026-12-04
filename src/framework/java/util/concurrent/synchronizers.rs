use crate::dex::DexFieldId;
use crate::dex_interpreter::{DexExecutionResult, DexParkedExecution, DexValue};
use crate::error::Result;
use crate::framework::java::util::concurrent::time_unit::duration_to_nanos;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

const MAIN_GUEST_THREAD_REF: &str = "Ljava/lang/Thread;:main";

// cite: libcore CountDownLatch.java#CountDownLatch, countDown, await, getCount
// cite: libcore Semaphore.java#Semaphore, acquire, release, tryAcquire, availablePermits
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/CountDownLatch;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: latch_init,
            },
            MethodSpec {
                name: "countDown",
                proto: "()V",
                handler: latch_count_down,
            },
            MethodSpec {
                name: "getCount",
                proto: "()J",
                handler: latch_get_count,
            },
            MethodSpec {
                name: "await",
                proto: "()V",
                handler: latch_await,
            },
            MethodSpec {
                name: "await",
                proto: "(JLjava/util/concurrent/TimeUnit;)Z",
                handler: latch_await_timeout,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Semaphore;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: semaphore_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IZ)V",
                handler: semaphore_init,
            },
            MethodSpec {
                name: "acquire",
                proto: "()V",
                handler: semaphore_acquire_one,
            },
            MethodSpec {
                name: "acquire",
                proto: "(I)V",
                handler: semaphore_acquire_n,
            },
            MethodSpec {
                name: "tryAcquire",
                proto: "()Z",
                handler: semaphore_try_acquire_one,
            },
            MethodSpec {
                name: "tryAcquire",
                proto: "(I)Z",
                handler: semaphore_try_acquire_n,
            },
            MethodSpec {
                name: "tryAcquire",
                proto: "(JLjava/util/concurrent/TimeUnit;)Z",
                handler: semaphore_try_acquire_timeout,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: semaphore_release_one,
            },
            MethodSpec {
                name: "release",
                proto: "(I)V",
                handler: semaphore_release_n,
            },
            MethodSpec {
                name: "availablePermits",
                proto: "()I",
                handler: semaphore_available_permits,
            },
        ],
    },
];

fn current_thread_is_main(thread: &DexValue) -> bool {
    matches!(thread, DexValue::Reference(r) if r.as_ref() == MAIN_GUEST_THREAD_REF)
}

fn latch_count_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Ljava/util/concurrent/CountDownLatch;".to_owned(),
        name: "mCount".to_owned(),
        type_descriptor: "I".to_owned(),
    }
}

fn semaphore_permits_field() -> DexFieldId {
    DexFieldId {
        class_descriptor: "Ljava/util/concurrent/Semaphore;".to_owned(),
        name: "mPermits".to_owned(),
        type_descriptor: "I".to_owned(),
    }
}

fn unpark_all_waiters(call: &mut FrameworkCall<'_>, key: &str) {
    let waiters = call
        .collections_mut()
        .condition_waiters
        .remove(key)
        .unwrap_or_default();
    for thread in waiters {
        let _ = call.vm().unpark_thread(&thread);
    }
}

fn enqueue_waiter(call: &mut FrameworkCall<'_>, key: String, thread: DexValue) {
    let mut collections = call.collections_mut();
    let waiters = collections.condition_waiters.entry(key).or_default();
    if !waiters.contains(&thread) {
        waiters.push(thread);
    }
}

// cite: libcore CountDownLatch.java#CountDownLatch
fn latch_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(count)]) = call.args() else {
        return Ok(None);
    };
    if *count < 0 {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let receiver = receiver.clone();
    call.write_field(&receiver, &latch_count_field(), DexValue::Int(*count));
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore CountDownLatch.java#countDown
fn latch_count_down(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let count = match call.read_field(&receiver, &latch_count_field()) {
        Some(DexValue::Int(c)) if c > 0 => c - 1,
        _ => 0,
    };
    call.write_field(&receiver, &latch_count_field(), DexValue::Int(count));
    if count == 0 {
        let key = call.value_identity_key(&receiver);
        unpark_all_waiters(call, &key);
    }
    Ok(Some(DexExecutionResult::Void))
}

// cite: libcore CountDownLatch.java#getCount
fn latch_get_count(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let count = match call.read_field(receiver, &latch_count_field()) {
        Some(DexValue::Int(c)) => i64::from(c),
        _ => 0,
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(count))))
}

// cite: libcore CountDownLatch.java#await
fn latch_await(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let count = match call.read_field(&receiver, &latch_count_field()) {
        Some(DexValue::Int(c)) => c,
        _ => 0,
    };
    if count <= 0 {
        return Ok(Some(DexExecutionResult::Void));
    }
    let current = call.vm().current_guest_thread();
    if current_thread_is_main(&current) {
        let _ = call.vm().pump_pending_threads(call.depth())?;
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = call.value_identity_key(&receiver);
    enqueue_waiter(call, key, current);
    Ok(Some(
        DexExecutionResult::Parked(DexParkedExecution::empty()),
    ))
}

// cite: libcore CountDownLatch.java#await
fn latch_await_timeout(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (receiver, amount, unit) = match args {
        [receiver, DexValue::Long(amount), unit] => (receiver.clone(), *amount, unit.clone()),
        [receiver, DexValue::Long(lo), DexValue::Long(hi), unit] if lo == hi => {
            (receiver.clone(), *lo, unit.clone())
        }
        _ => return Ok(None),
    };
    let count = match call.read_field(&receiver, &latch_count_field()) {
        Some(DexValue::Int(c)) => c,
        _ => 0,
    };
    if count <= 0 {
        return Ok(Some(DexExecutionResult::Int(1)));
    }
    if amount <= 0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let current = call.vm().current_guest_thread();
    if current_thread_is_main(&current) {
        let _ = call.vm().pump_pending_threads(call.depth())?;
        let remaining = match call.read_field(&receiver, &latch_count_field()) {
            Some(DexValue::Int(c)) => c,
            _ => 0,
        };
        return Ok(Some(DexExecutionResult::Int(i32::from(remaining <= 0))));
    }
    let key = call.value_identity_key(&receiver);
    enqueue_waiter(call, key, current);
    let timeout_nanos = duration_to_nanos(amount, &unit);
    let mut parked = DexParkedExecution::with_park_timeout(timeout_nanos);
    parked.replace_void_result_after_current_steps(DexValue::Int(1));
    Ok(Some(DexExecutionResult::Parked(parked)))
}

// cite: libcore Semaphore.java#Semaphore
fn semaphore_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (receiver, permits) = match args {
        [receiver, DexValue::Int(permits)] | [receiver, DexValue::Int(permits), _] => {
            (receiver.clone(), *permits)
        }
        _ => return Ok(None),
    };
    call.write_field(
        &receiver,
        &semaphore_permits_field(),
        DexValue::Int(permits),
    );
    Ok(Some(DexExecutionResult::Void))
}

fn read_permits(call: &FrameworkCall<'_>, receiver: &DexValue) -> i32 {
    match call.read_field(receiver, &semaphore_permits_field()) {
        Some(DexValue::Int(p)) => p,
        _ => 0,
    }
}

fn semaphore_acquire_impl(
    call: &mut FrameworkCall<'_>,
    receiver: DexValue,
    permits: i32,
) -> Result<Option<DexExecutionResult>> {
    if permits < 0 {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let available = read_permits(call, &receiver);
    if available >= permits {
        call.write_field(
            &receiver,
            &semaphore_permits_field(),
            DexValue::Int(available - permits),
        );
        return Ok(Some(DexExecutionResult::Void));
    }
    let current = call.vm().current_guest_thread();
    if current_thread_is_main(&current) {
        let _ = call.vm().pump_pending_threads(call.depth())?;
        let updated = read_permits(call, &receiver);
        if updated >= permits {
            call.write_field(
                &receiver,
                &semaphore_permits_field(),
                DexValue::Int(updated - permits),
            );
        }
        return Ok(Some(DexExecutionResult::Void));
    }
    let key = call.value_identity_key(&receiver);
    enqueue_waiter(call, key, current);
    Ok(Some(
        DexExecutionResult::Parked(DexParkedExecution::empty()),
    ))
}

// cite: libcore Semaphore.java#acquire
fn semaphore_acquire_one(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    semaphore_acquire_impl(call, receiver, 1)
}

fn semaphore_acquire_n(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(permits)]) = call.args() else {
        return Ok(None);
    };
    semaphore_acquire_impl(call, receiver.clone(), *permits)
}

// cite: libcore Semaphore.java#tryAcquire
fn semaphore_try_acquire_impl(
    call: &mut FrameworkCall<'_>,
    receiver: &DexValue,
    permits: i32,
) -> Result<Option<DexExecutionResult>> {
    if permits < 0 {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let available = read_permits(call, receiver);
    if available >= permits {
        call.write_field(
            receiver,
            &semaphore_permits_field(),
            DexValue::Int(available - permits),
        );
        Ok(Some(DexExecutionResult::Int(1)))
    } else {
        Ok(Some(DexExecutionResult::Int(0)))
    }
}

fn semaphore_try_acquire_one(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    semaphore_try_acquire_impl(call, &receiver, 1)
}

fn semaphore_try_acquire_n(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(permits)]) = call.args() else {
        return Ok(None);
    };
    semaphore_try_acquire_impl(call, &receiver.clone(), *permits)
}

fn semaphore_try_acquire_timeout(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    let (receiver, amount, unit) = match args {
        [receiver, DexValue::Long(amount), unit] => (receiver.clone(), *amount, unit.clone()),
        [receiver, DexValue::Long(lo), DexValue::Long(hi), unit] if lo == hi => {
            (receiver.clone(), *lo, unit.clone())
        }
        _ => return Ok(None),
    };
    let available = read_permits(call, &receiver);
    if available >= 1 {
        call.write_field(
            &receiver,
            &semaphore_permits_field(),
            DexValue::Int(available - 1),
        );
        return Ok(Some(DexExecutionResult::Int(1)));
    }
    if amount <= 0 {
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let current = call.vm().current_guest_thread();
    if current_thread_is_main(&current) {
        let _ = call.vm().pump_pending_threads(call.depth())?;
        let updated = read_permits(call, &receiver);
        if updated >= 1 {
            call.write_field(
                &receiver,
                &semaphore_permits_field(),
                DexValue::Int(updated - 1),
            );
            return Ok(Some(DexExecutionResult::Int(1)));
        }
        return Ok(Some(DexExecutionResult::Int(0)));
    }
    let key = call.value_identity_key(&receiver);
    enqueue_waiter(call, key, current);
    let timeout_nanos = duration_to_nanos(amount, &unit);
    let mut parked = DexParkedExecution::with_park_timeout(timeout_nanos);
    parked.replace_void_result_after_current_steps(DexValue::Int(1));
    Ok(Some(DexExecutionResult::Parked(parked)))
}

// cite: libcore Semaphore.java#release
fn semaphore_release_impl(
    call: &mut FrameworkCall<'_>,
    receiver: &DexValue,
    permits: i32,
) -> Result<Option<DexExecutionResult>> {
    if permits < 0 {
        let ex = call.alloc_object("Ljava/lang/IllegalArgumentException;");
        return Ok(Some(DexExecutionResult::Throw(ex)));
    }
    let available = read_permits(call, receiver);
    call.write_field(
        receiver,
        &semaphore_permits_field(),
        DexValue::Int(available.saturating_add(permits)),
    );
    let key = call.value_identity_key(receiver);
    unpark_all_waiters(call, &key);
    Ok(Some(DexExecutionResult::Void))
}

fn semaphore_release_one(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    semaphore_release_impl(call, &receiver, 1)
}

fn semaphore_release_n(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(permits)]) = call.args() else {
        return Ok(None);
    };
    semaphore_release_impl(call, &receiver.clone(), *permits)
}

// cite: libcore Semaphore.java#availablePermits
fn semaphore_available_permits(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(read_permits(call, receiver))))
}
