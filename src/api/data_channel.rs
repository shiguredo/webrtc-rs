use crate::helper::handler::{HandlerState, create_with_handler, destroy_handler};
use crate::helper::non_null::expect_non_null;
use crate::helper::ref_count::DataChannelHandle;
use crate::{CxxString, Result, ScopedRef, ffi};
use std::os::raw::c_void;
use std::ptr::NonNull;
use std::slice;

/// DataChannel の状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataChannelState {
    Connecting,
    Open,
    Closing,
    Closed,
    Unknown(i32),
}

impl DataChannelState {
    pub fn from_raw(value: i32) -> Self {
        unsafe {
            if value == ffi::webrtc_DataChannelInterface_DataState_kConnecting {
                DataChannelState::Connecting
            } else if value == ffi::webrtc_DataChannelInterface_DataState_kOpen {
                DataChannelState::Open
            } else if value == ffi::webrtc_DataChannelInterface_DataState_kClosing {
                DataChannelState::Closing
            } else if value == ffi::webrtc_DataChannelInterface_DataState_kClosed {
                DataChannelState::Closed
            } else {
                DataChannelState::Unknown(value)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        unsafe {
            match self {
                DataChannelState::Connecting => {
                    ffi::webrtc_DataChannelInterface_DataState_kConnecting
                }
                DataChannelState::Open => ffi::webrtc_DataChannelInterface_DataState_kOpen,
                DataChannelState::Closing => ffi::webrtc_DataChannelInterface_DataState_kClosing,
                DataChannelState::Closed => ffi::webrtc_DataChannelInterface_DataState_kClosed,
                DataChannelState::Unknown(value) => value,
            }
        }
    }
}

/// DataChannel のラッパー。
pub struct DataChannel {
    raw_ref: ScopedRef<DataChannelHandle>,
}

unsafe impl Send for DataChannel {}

// SAFETY: DataChannelInterface の実体はシーケンシャルにする Proxy 経由で
// アクセスするためスレッドセーフに使用できる。
// https://source.chromium.org/chromium/chromium/src/+/main:third_party/webrtc/pc/sctp_data_channel.cc;l=56-84;drc=b610a104128a46d031dc5ae3e6d486430b61efa6
unsafe impl Sync for DataChannel {}

impl DataChannel {
    pub(crate) fn from_scoped_ref(raw_ref: ScopedRef<DataChannelHandle>) -> Self {
        Self { raw_ref }
    }

    /// DataChannel のラベルを取得する。
    pub fn label(&self) -> Result<String> {
        let ptr = expect_non_null(
            unsafe { ffi::webrtc_DataChannelInterface_label(self.raw_ref.as_ptr()) },
            "webrtc_DataChannelInterface_label",
        );
        CxxString::from_unique(ptr).to_string()
    }

    /// DataChannel の状態を取得する。
    pub fn state(&self) -> DataChannelState {
        let state = unsafe { ffi::webrtc_DataChannelInterface_state(self.raw_ref.as_ptr()) };
        DataChannelState::from_raw(state)
    }

    /// データを送信する。
    pub fn send(&self, data: &[u8], is_binary: bool) -> bool {
        let result = unsafe {
            ffi::webrtc_DataChannelInterface_Send(
                self.raw_ref.as_ptr(),
                data.as_ptr(),
                data.len(),
                if is_binary { 1 } else { 0 },
            )
        };
        result != 0
    }

    /// DataChannel を閉じる。
    ///
    /// 閉じても observer の登録は解除されない。`unregister_observer` で登録を解除する
    /// まで observer を drop しないこと。
    pub fn close(&self) {
        unsafe { ffi::webrtc_DataChannelInterface_Close(self.raw_ref.as_ptr()) };
    }

    /// Observer を登録する。
    ///
    /// この DataChannel に登録した `observer` は、`unregister_observer` で登録を解除する
    /// まで drop してはならない。
    ///
    /// 本メソッドと `unregister_observer` は network thread 以外のどのスレッドからでも
    /// 呼べるが、コールバック内から呼んではならない。コールバックは signaling thread
    /// で発火する。
    pub fn register_observer(&self, observer: &DataChannelObserver) {
        unsafe {
            ffi::webrtc_DataChannelInterface_RegisterObserver(
                self.raw_ref.as_ptr(),
                observer.as_ptr(),
            )
        };
    }

    /// Observer を解除する。
    ///
    /// network thread 以外のどのスレッドからでも呼べるが、network thread からの
    /// 呼び出しとコールバック内からの呼び出しは不可。
    pub fn unregister_observer(&self) {
        unsafe { ffi::webrtc_DataChannelInterface_UnregisterObserver(self.raw_ref.as_ptr()) };
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_DataChannelInterface {
        self.raw_ref.as_ptr()
    }
}

impl Clone for DataChannel {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}

// -------------------------
// DataChannelObserver
// -------------------------

pub trait DataChannelObserverHandler: Send {
    fn on_state_change(&mut self) {}
    #[expect(unused_variables)]
    fn on_message(&mut self, data: &[u8], is_binary: bool) {}
}

type DataChannelObserverHandlerState = HandlerState<dyn DataChannelObserverHandler>;

unsafe extern "C" fn dc_observer_on_state_change(user_data: *mut c_void) {
    assert!(
        !user_data.is_null(),
        "dc_observer_on_state_change: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut DataChannelObserverHandlerState) };
    state.handler.on_state_change();
}

unsafe extern "C" fn dc_observer_on_message(
    data: *const u8,
    len: usize,
    is_binary: i32,
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "dc_observer_on_message: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut DataChannelObserverHandlerState) };
    // C++ 側 (CopyOnWriteBuffer::data) は空バッファで null を渡すことがあるが、
    // from_raw_parts は null では UB なので空スライスで置き換える。
    let data = if data.is_null() || len == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(data, len) }
    };
    state.handler.on_message(data, is_binary != 0);
}

unsafe extern "C" fn dc_observer_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<DataChannelObserverHandlerState>("dc_observer_on_destroy", user_data)
    };
}

/// DataChannelObserver のラッパー。
pub struct DataChannelObserver {
    raw: NonNull<ffi::webrtc_DataChannelObserver>,
}

unsafe impl Send for DataChannelObserver {}

impl DataChannelObserver {
    pub fn new_with_handler(handler: Box<dyn DataChannelObserverHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_DataChannelObserver_cbs {
            OnStateChange: Some(dc_observer_on_state_change),
            OnMessage: Some(dc_observer_on_message),
            OnDestroy: Some(dc_observer_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<DataChannelObserverHandlerState, _>(
                "webrtc_DataChannelObserver_new",
                user_data,
                |user_data| ffi::webrtc_DataChannelObserver_new(&cbs, user_data),
            )
        };
        Self { raw }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_DataChannelObserver {
        self.raw.as_ptr()
    }
}

impl Drop for DataChannelObserver {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_DataChannelObserver_delete(self.raw.as_ptr()) };
    }
}

// -------------------------
// DataChannelInit
// -------------------------

/// DataChannelInit のラッパー。
pub struct DataChannelInit {
    raw: NonNull<ffi::webrtc_DataChannelInit>,
}

unsafe impl Send for DataChannelInit {}

impl DataChannelInit {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_DataChannelInit_new() },
            "webrtc_DataChannelInit_new",
        );
        Self { raw }
    }

    pub fn set_ordered(&mut self, ordered: bool) {
        unsafe {
            ffi::webrtc_DataChannelInit_set_ordered(self.raw.as_ptr(), if ordered { 1 } else { 0 });
        }
    }

    pub fn set_protocol(&mut self, protocol: &str) {
        unsafe {
            ffi::webrtc_DataChannelInit_set_protocol(
                self.raw.as_ptr(),
                protocol.as_ptr() as *const _,
                protocol.len(),
            );
        }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_DataChannelInit {
        self.raw.as_ptr()
    }
}

impl Default for DataChannelInit {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for DataChannelInit {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_DataChannelInit_delete(self.raw.as_ptr()) };
    }
}
