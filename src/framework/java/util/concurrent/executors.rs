use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_INTERFACE, ACC_PUBLIC,
};

// cite: libcore Executor.java#Executor
// cite: libcore ExecutorService.java#ExecutorService
// cite: libcore Executors.java#Executors
// cite: libcore Future.java#Future
// cite: libcore RunnableFuture.java#RunnableFuture
// cite: libcore FutureTask.java#FutureTask
// cite: libcore ExecutionException.java#ExecutionException
// cite: libcore CancellationException.java#CancellationException
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Executor;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: frameworks-base HandlerExecutor.java#execute
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_post,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ExecutorService;",
        superclass: None,
        interfaces: &["Ljava/util/concurrent/Executor;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore ThreadPoolExecutor.java#execute, submit
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_runnable,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_callable,
            },
            MethodSpec {
                name: "shutdown",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ScheduledExecutorService;",
        superclass: None,
        interfaces: &["Ljava/util/concurrent/ExecutorService;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_runnable,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_callable,
            },
            MethodSpec {
                name: "shutdown",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    // cite: libcore ThreadFactory.java#ThreadFactory, newThread
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadFactory;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "newThread",
            proto: "(Ljava/lang/Runnable;)Ljava/lang/Thread;",
            handler: thread_factory_new_thread,
        }],
    },
    // cite: libcore ThreadPoolExecutor.java#ThreadPoolExecutor, prestartAllCoreThreads, setKeepAliveTime, allowCoreThreadTimeOut
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ThreadPoolExecutor;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/ExecutorService;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/RejectedExecutionHandler;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IIJLjava/util/concurrent/TimeUnit;Ljava/util/concurrent/BlockingQueue;Ljava/util/concurrent/ThreadFactory;Ljava/util/concurrent/RejectedExecutionHandler;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_runnable,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_callable,
            },
            MethodSpec {
                name: "prestartAllCoreThreads",
                proto: "()I",
                handler: return_zero,
            },
            MethodSpec {
                name: "setKeepAliveTime",
                proto: "(JLjava/util/concurrent/TimeUnit;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "allowCoreThreadTimeOut",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "shutdown",
                proto: "()V",
                handler: noop_void,
            },
        ],
    },
    // cite: libcore ScheduledThreadPoolExecutor.java#ScheduledThreadPoolExecutor
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ScheduledThreadPoolExecutor;",
        superclass: Some("Ljava/util/concurrent/ThreadPoolExecutor;"),
        interfaces: &["Ljava/util/concurrent/ScheduledExecutorService;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(ILjava/util/concurrent/ThreadFactory;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "setKeepAliveTime",
                proto: "(JLjava/util/concurrent/TimeUnit;)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "allowCoreThreadTimeOut",
                proto: "(Z)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "execute",
                proto: "(Ljava/lang/Runnable;)V",
                handler: executor_service_execute,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/lang/Runnable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_runnable,
            },
            MethodSpec {
                name: "submit",
                proto: "(Ljava/util/concurrent/Callable;)Ljava/util/concurrent/Future;",
                handler: executor_service_submit_callable,
            },
        ],
    },
    // cite: libcore CountDownLatch.java#CountDownLatch, countDown, await, getCount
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
                handler: noop_void,
            },
            MethodSpec {
                name: "await",
                proto: "(JLjava/util/concurrent/TimeUnit;)Z",
                handler: return_one,
            },
        ],
    },
    // cite: libcore Semaphore.java#Semaphore, acquire, release, tryAcquire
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
                handler: noop_void,
            },
            MethodSpec {
                name: "<init>",
                proto: "(IZ)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "acquire",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "acquire",
                proto: "(I)V",
                handler: noop_void,
            },
            MethodSpec {
                name: "tryAcquire",
                proto: "()Z",
                handler: return_one,
            },
            MethodSpec {
                name: "release",
                proto: "()V",
                handler: noop_void,
            },
            MethodSpec {
                name: "release",
                proto: "(I)V",
                handler: noop_void,
            },
        ],
    },
    // cite: libcore PriorityBlockingQueue.java#PriorityBlockingQueue
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/PriorityBlockingQueue;",
        superclass: Some("Ljava/util/AbstractQueue;"),
        interfaces: &["Ljava/util/Queue;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: queue_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: queue_init,
            },
            MethodSpec {
                name: "add",
                proto: "(Ljava/lang/Object;)Z",
                handler: queue_add,
            },
            MethodSpec {
                name: "offer",
                proto: "(Ljava/lang/Object;)Z",
                handler: queue_add,
            },
            MethodSpec {
                name: "poll",
                proto: "()Ljava/lang/Object;",
                handler: queue_poll,
            },
            MethodSpec {
                name: "peek",
                proto: "()Ljava/lang/Object;",
                handler: queue_peek,
            },
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: queue_size,
            },
            MethodSpec {
                name: "isEmpty",
                proto: "()Z",
                handler: queue_is_empty,
            },
        ],
    },
    // cite: libcore LinkedBlockingQueue.java#LinkedBlockingQueue
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/LinkedBlockingQueue;",
        superclass: Some("Ljava/util/AbstractQueue;"),
        interfaces: &["Ljava/util/Queue;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: queue_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(I)V",
                handler: queue_init,
            },
            MethodSpec {
                name: "add",
                proto: "(Ljava/lang/Object;)Z",
                handler: queue_add,
            },
            MethodSpec {
                name: "offer",
                proto: "(Ljava/lang/Object;)Z",
                handler: queue_add,
            },
            MethodSpec {
                name: "put",
                proto: "(Ljava/lang/Object;)V",
                handler: queue_put,
            },
            MethodSpec {
                name: "poll",
                proto: "()Ljava/lang/Object;",
                handler: queue_poll,
            },
            MethodSpec {
                name: "peek",
                proto: "()Ljava/lang/Object;",
                handler: queue_peek,
            },
            MethodSpec {
                name: "size",
                proto: "()I",
                handler: queue_size,
            },
            MethodSpec {
                name: "isEmpty",
                proto: "()Z",
                handler: queue_is_empty,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Executors;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Executors.java#newFixedThreadPool, newCachedThreadPool, newSingleThreadExecutor, newSingleThreadScheduledExecutor
            MethodSpec {
                name: "newFixedThreadPool",
                proto: "(ILjava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_fixed_thread_pool,
            },
            MethodSpec {
                name: "newCachedThreadPool",
                proto: "()Ljava/util/concurrent/ExecutorService;",
                handler: new_cached_thread_pool,
            },
            MethodSpec {
                name: "newCachedThreadPool",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_cached_thread_pool,
            },
            MethodSpec {
                name: "newSingleThreadExecutor",
                proto: "()Ljava/util/concurrent/ExecutorService;",
                handler: new_single_thread_executor,
            },
            MethodSpec {
                name: "newSingleThreadExecutor",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ExecutorService;",
                handler: new_single_thread_executor,
            },
            MethodSpec {
                name: "newSingleThreadScheduledExecutor",
                proto: "()Ljava/util/concurrent/ScheduledExecutorService;",
                handler: new_single_thread_scheduled_executor,
            },
            MethodSpec {
                name: "newSingleThreadScheduledExecutor",
                proto: "(Ljava/util/concurrent/ThreadFactory;)Ljava/util/concurrent/ScheduledExecutorService;",
                handler: new_single_thread_scheduled_executor,
            },
            // cite: libcore Executors.java#defaultThreadFactory
            MethodSpec {
                name: "defaultThreadFactory",
                proto: "()Ljava/util/concurrent/ThreadFactory;",
                handler: default_thread_factory,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/Future;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore Future.java#get
            MethodSpec {
                name: "get",
                proto: "()Ljava/lang/Object;",
                handler: future_get,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/RunnableFuture;",
        superclass: None,
        interfaces: &["Ljava/lang/Runnable;", "Ljava/util/concurrent/Future;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/FutureTask;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/concurrent/RunnableFuture;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            // cite: libcore FutureTask.java#FutureTask, cancel, isCancelled, isDone, get
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/util/concurrent/Callable;)V",
                handler: future_task_init,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Ljava/lang/Runnable;Ljava/lang/Object;)V",
                handler: future_task_init_runnable,
            },
            MethodSpec {
                name: "cancel",
                proto: "(Z)Z",
                handler: future_task_cancel,
            },
            MethodSpec {
                name: "isCancelled",
                proto: "()Z",
                handler: future_task_is_cancelled,
            },
            MethodSpec {
                name: "isDone",
                proto: "()Z",
                handler: future_task_is_done,
            },
            MethodSpec {
                name: "get",
                proto: "()Ljava/lang/Object;",
                handler: future_task_get,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ExecutionException;",
        superclass: Some("Ljava/lang/Exception;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/CancellationException;",
        superclass: Some("Ljava/lang/IllegalStateException;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: crate::framework::java::lang::throwable::THROWABLE_INIT_METHODS,
    },
];

fn executor_post(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.vm().executor_execute(invocation).is_some() {
        return Ok(Some(DexExecutionResult::Void));
    }
    Ok(call
        .vm()
        .post_handler_runnable(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn executor_service_execute(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .executor_execute(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn new_fixed_thread_pool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let DexValue::Int(thread_count) = args[0] else {
        return Ok(None);
    };
    if thread_count <= 0 {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!(
            "Ljava/util/concurrent/ExecutorService;.fixed/{thread_count}"
        )),
    ))))
}

fn new_cached_thread_pool(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ExecutorService;.cached"),
    ))))
}

fn new_single_thread_executor(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ExecutorService;.single"),
    ))))
}

fn new_single_thread_scheduled_executor(
    _call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ScheduledExecutorService;.single"),
    ))))
}

fn future_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 1 {
        return Ok(None);
    }
    let DexValue::Reference(reference) = &args[0] else {
        return Ok(None);
    };
    let Some(tag) = reference
        .strip_prefix("Lcom/google/common/util/concurrent/ListenableFuture;:workInfosByTag:")
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from(format!("Ljava/util/List;:workInfosByTag:{tag}:empty")),
    ))))
}

fn future_task_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_init(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn future_task_init_runnable(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_init_runnable(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn future_task_cancel(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_cancel(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_is_cancelled(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_is_cancelled(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_is_done(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .future_task_is_done(invocation)
        .map(DexExecutionResult::Int))
}

fn future_task_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(Some(call.vm().future_task_get(invocation, call.depth())?))
}

fn noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn return_zero(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(0)))
}

fn return_one(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Int(1)))
}

fn default_thread_factory(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        Rc::from("Ljava/util/concurrent/ThreadFactory;.default"),
    ))))
}

// cite: libcore Executors.java#DefaultThreadFactory
fn thread_factory_new_thread(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([_, runnable]) = call.args() else {
        return Ok(None);
    };
    let runnable = runnable.clone();
    let thread = call.alloc_object("Ljava/lang/Thread;");
    call.write_field(
        &thread,
        &crate::dex::DexFieldId {
            class_descriptor: "Ljava/lang/Thread;".to_owned(),
            name: "target".to_owned(),
            type_descriptor: "Ljava/lang/Runnable;".to_owned(),
        },
        runnable,
    );
    Ok(Some(DexExecutionResult::Value(thread)))
}

// cite: libcore AbstractExecutorService.java#submit
fn executor_service_submit_runnable(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([_, runnable]) = call.args() else {
        return Ok(None);
    };
    let runnable = runnable.clone();
    let task = call.alloc_object("Ljava/util/concurrent/FutureTask;");
    let init_inv = crate::dex_interpreter::DexInvocation {
        kind: crate::dex_interpreter::DexInvokeKind::Direct,
        range: false,
        method_index: 0,
        argument_registers: smallvec::SmallVec::new(),
        arguments: smallvec::smallvec![task.clone(), runnable.clone(), DexValue::Null],
    };
    let _ = call.vm().future_task_init_runnable(&init_inv);
    call.vm()
        .vm_post_handler_runnable("android.os.Handler:main".to_owned(), runnable, 0, false);
    Ok(Some(DexExecutionResult::Value(task)))
}

// cite: libcore AbstractExecutorService.java#submit
fn executor_service_submit_callable(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some([_, callable]) = call.args() else {
        return Ok(None);
    };
    let callable = callable.clone();
    let task = call.alloc_object("Ljava/util/concurrent/FutureTask;");
    let init_inv = crate::dex_interpreter::DexInvocation {
        kind: crate::dex_interpreter::DexInvokeKind::Direct,
        range: false,
        method_index: 0,
        argument_registers: smallvec::SmallVec::new(),
        arguments: smallvec::smallvec![task.clone(), callable],
    };
    let _ = call.vm().future_task_init(&init_inv);
    Ok(Some(DexExecutionResult::Value(task)))
}

fn latch_count_field() -> crate::dex::DexFieldId {
    crate::dex::DexFieldId {
        class_descriptor: "Ljava/util/concurrent/CountDownLatch;".to_owned(),
        name: "mCount".to_owned(),
        type_descriptor: "I".to_owned(),
    }
}

fn latch_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, DexValue::Int(count)]) = call.args() else {
        return Ok(None);
    };
    let receiver = receiver.clone();
    let count = (*count).max(0);
    call.write_field(&receiver, &latch_count_field(), DexValue::Int(count));
    Ok(Some(DexExecutionResult::Void))
}

fn latch_count_down(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0).cloned() else {
        return Ok(None);
    };
    let count = match call.read_field(&receiver, &latch_count_field()) {
        Some(DexValue::Int(c)) if c > 0 => c - 1,
        _ => 0,
    };
    call.write_field(&receiver, &latch_count_field(), DexValue::Int(count));
    Ok(Some(DexExecutionResult::Void))
}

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

fn queue_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    call.collections_mut().list_entries.entry(key).or_default();
    Ok(Some(DexExecutionResult::Void))
}

fn queue_add(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, item]) = call.args() else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let item = item.clone();
    call.collections_mut()
        .list_entries
        .entry(key)
        .or_default()
        .push(item);
    Ok(Some(DexExecutionResult::Int(1)))
}

fn queue_put(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let _ = queue_add(call)?;
    Ok(Some(DexExecutionResult::Void))
}

fn queue_poll(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let item = call
        .collections_mut()
        .list_entries
        .get_mut(&key)
        .and_then(|v| {
            if v.is_empty() {
                None
            } else {
                Some(v.remove(0))
            }
        })
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(item)))
}

fn queue_peek(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let item = call
        .collections()
        .list_entries
        .get(&key)
        .and_then(|v| v.first().cloned())
        .unwrap_or(DexValue::Null);
    Ok(Some(DexExecutionResult::Value(item)))
}

fn queue_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let len = call
        .collections()
        .list_entries
        .get(&key)
        .map_or(0, Vec::len) as i32;
    Ok(Some(DexExecutionResult::Int(len)))
}

fn queue_is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(receiver) = call.arg(0) else {
        return Ok(None);
    };
    let key = call.value_identity_key(receiver);
    let empty = call
        .collections()
        .list_entries
        .get(&key)
        .is_none_or(Vec::is_empty);
    Ok(Some(DexExecutionResult::Int(i32::from(empty))))
}
