use crate::helper::handler::{HandlerState, create_with_handler, destroy_handler};
use crate::helper::ref_count::DtlsTransportHandle;
use crate::{ScopedRef, ffi};
use std::os::raw::c_void;
use std::ptr::NonNull;

/// DtlsTransport の状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DtlsTransportState {
    New,
    Connecting,
    Connected,
    Closed,
    Failed,
    Unknown(i32),
}

impl DtlsTransportState {
    pub fn from_raw(value: i32) -> Self {
        unsafe {
            if value == ffi::webrtc_DtlsTransportState_kNew {
                DtlsTransportState::New
            } else if value == ffi::webrtc_DtlsTransportState_kConnecting {
                DtlsTransportState::Connecting
            } else if value == ffi::webrtc_DtlsTransportState_kConnected {
                DtlsTransportState::Connected
            } else if value == ffi::webrtc_DtlsTransportState_kClosed {
                DtlsTransportState::Closed
            } else if value == ffi::webrtc_DtlsTransportState_kFailed {
                DtlsTransportState::Failed
            } else {
                DtlsTransportState::Unknown(value)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        unsafe {
            match self {
                DtlsTransportState::New => ffi::webrtc_DtlsTransportState_kNew,
                DtlsTransportState::Connecting => ffi::webrtc_DtlsTransportState_kConnecting,
                DtlsTransportState::Connected => ffi::webrtc_DtlsTransportState_kConnected,
                DtlsTransportState::Closed => ffi::webrtc_DtlsTransportState_kClosed,
                DtlsTransportState::Failed => ffi::webrtc_DtlsTransportState_kFailed,
                DtlsTransportState::Unknown(value) => value,
            }
        }
    }
}

/// DtlsTransportInterface のラッパー。
///
/// この transport は libwebrtc のネットワークスレッド (ファクトリに設定した network thread) で
/// 生成され、[DtlsTransport::register_observer] と [DtlsTransport::unregister_observer] は
/// そのスレッドから呼び出す必要がある。別スレッドから呼び出すとデバッグビルドではスレッド違反
/// として検出されてプロセスが異常終了する。[DtlsTransport] は `Send` なので、
/// [Thread::blocking_call](crate::Thread::blocking_call) でネットワークスレッドへ移動してから
/// 呼び出すこと。
pub struct DtlsTransport {
    raw_ref: ScopedRef<DtlsTransportHandle>,
}

unsafe impl Send for DtlsTransport {}

impl DtlsTransport {
    pub(crate) fn from_scoped_ref(raw_ref: ScopedRef<DtlsTransportHandle>) -> Self {
        Self { raw_ref }
    }

    /// DtlsTransport の状態を取得する。
    ///
    /// どのスレッドからでも呼び出せる。
    pub fn state(&self) -> DtlsTransportState {
        let state = unsafe { ffi::webrtc_DtlsTransportInterface_state(self.raw_ref.as_ptr()) };
        DtlsTransportState::from_raw(state)
    }

    /// Observer を登録する。
    ///
    /// この DtlsTransport に登録した `observer` は、`unregister_observer` で登録を解除する
    /// まで drop してはならない。
    ///
    /// この transport を生成したネットワークスレッドから呼び出すこと ([DtlsTransport] を参照)。
    pub fn register_observer(&self, observer: &DtlsTransportObserver) {
        unsafe {
            ffi::webrtc_DtlsTransportInterface_RegisterObserver(
                self.raw_ref.as_ptr(),
                observer.as_ptr(),
            )
        };
    }

    /// Observer を解除する。
    ///
    /// この transport を生成したネットワークスレッドから呼び出すこと ([DtlsTransport] を参照)。
    pub fn unregister_observer(&self) {
        unsafe { ffi::webrtc_DtlsTransportInterface_UnregisterObserver(self.raw_ref.as_ptr()) };
    }
}

impl Clone for DtlsTransport {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}

// -------------------------
// DtlsTransportObserver
// -------------------------

/// DtlsTransport の状態変化を受け取るハンドラ。
///
/// 各メソッドはこの transport を生成したネットワークスレッド (ファクトリに設定した network
/// thread) で呼び出される ([DtlsTransport] を参照)。
pub trait DtlsTransportObserverHandler: Send {
    /// DTLS の状態が変化したときに呼び出される。
    #[expect(unused_variables)]
    fn on_state_change(&mut self, new_state: DtlsTransportState) {}
    /// DTLS でエラーが発生したときに呼び出される。
    fn on_error(&mut self) {}
}

type DtlsTransportObserverHandlerState = HandlerState<dyn DtlsTransportObserverHandler>;

unsafe extern "C" fn dtls_observer_on_state_change(new_state: i32, user_data: *mut c_void) {
    assert!(
        !user_data.is_null(),
        "dtls_observer_on_state_change: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut DtlsTransportObserverHandlerState) };
    state
        .handler
        .on_state_change(DtlsTransportState::from_raw(new_state));
}

unsafe extern "C" fn dtls_observer_on_error(user_data: *mut c_void) {
    assert!(
        !user_data.is_null(),
        "dtls_observer_on_error: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut DtlsTransportObserverHandlerState) };
    state.handler.on_error();
}

unsafe extern "C" fn dtls_observer_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<DtlsTransportObserverHandlerState>("dtls_observer_on_destroy", user_data)
    };
}

/// DtlsTransportObserver のラッパー。
pub struct DtlsTransportObserver {
    raw: NonNull<ffi::webrtc_DtlsTransportObserver>,
}

unsafe impl Send for DtlsTransportObserver {}

impl DtlsTransportObserver {
    pub fn new_with_handler(handler: Box<dyn DtlsTransportObserverHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_DtlsTransportObserver_cbs {
            OnStateChange: Some(dtls_observer_on_state_change),
            OnError: Some(dtls_observer_on_error),
            OnDestroy: Some(dtls_observer_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<DtlsTransportObserverHandlerState, _>(
                "webrtc_DtlsTransportObserver_new",
                user_data,
                |user_data| ffi::webrtc_DtlsTransportObserver_new(&cbs, user_data),
            )
        };
        Self { raw }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_DtlsTransportObserver {
        self.raw.as_ptr()
    }
}

impl Drop for DtlsTransportObserver {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_DtlsTransportObserver_delete(self.raw.as_ptr()) };
    }
}
