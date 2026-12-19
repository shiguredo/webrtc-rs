use crate::ffi;
use crate::helper::non_null::expect_non_null;
use std::ptr::NonNull;

/// webrtc::WinsockInitializer のラッパー。
///
/// 生成すると Winsock を初期化し、破棄すると Winsock を解放する。
pub struct WinsockInitializer {
    raw: NonNull<ffi::webrtc_WinsockInitializer>,
}

unsafe impl Send for WinsockInitializer {}

impl WinsockInitializer {
    /// Winsock を初期化する。
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_WinsockInitializer_new() },
            "webrtc_WinsockInitializer_new",
        );
        Self { raw }
    }

    /// WSAStartup の戻り値を返す。
    ///
    /// 0 の場合は初期化に成功している。
    pub fn error(&mut self) -> i32 {
        unsafe { ffi::webrtc_WinsockInitializer_error(self.raw.as_ptr()) }
    }
}

impl Default for WinsockInitializer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for WinsockInitializer {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_WinsockInitializer_delete(self.raw.as_ptr()) };
    }
}
