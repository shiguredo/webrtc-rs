use crate::const_non_null::ConstNonNull;
use crate::helper::non_null::{expect_non_null, expect_non_null_const};
use crate::helper::optional::{
    get_optional_object, get_optional_ptr, get_optional_ptr_const, get_optional_scalar,
    set_optional_object, set_optional_scalar, set_optional_slice,
};
use crate::helper::out_param::call_with_void_and_error;
use crate::helper::ref_count::{
    AudioTrackHandle, MediaStreamTrackHandle, RtpReceiverHandle, RtpSenderHandle,
    RtpTransceiverHandle, VideoTrackHandle,
};
use crate::{
    AudioTrack, CodecParameterMapRef, CodecParameterMapRefMut, CxxString, CxxStringRef,
    FrameTransformer, MediaType, Result, RtcError, ScopedRef, StringVector, StringVectorRef,
    StringVectorRefMut, VideoTrack, ffi,
};
use std::marker::PhantomData;
use std::ptr::NonNull;

/// webrtc::RtpCapabilities のラッパー。
pub struct RtpCapabilities {
    raw: NonNull<ffi::webrtc_RtpCapabilities>,
}

unsafe impl Send for RtpCapabilities {}

impl RtpCapabilities {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_RtpCapabilities>) -> Self {
        Self { raw }
    }

    /// codecs の個数を返す。
    pub fn codec_len(&self) -> i32 {
        let codecs = unsafe { ffi::webrtc_RtpCapabilities_get_codecs(self.raw.as_ptr()) };
        if codecs.is_null() {
            return 0;
        }
        unsafe { ffi::webrtc_RtpCodecCapability_vector_size(codecs) }
    }

    /// codecs のベクタを借用する。
    pub fn codecs(&self) -> RtpCodecCapabilityVectorRef<'_> {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpCapabilities_get_codecs(self.raw.as_ptr()) },
            "webrtc_RtpCapabilities_get_codecs",
        );
        RtpCodecCapabilityVectorRef::from_raw(ConstNonNull::from(raw))
    }

    /// codecs のベクタを書き換え用に借用する。
    pub fn codecs_mut(&mut self) -> RtpCodecCapabilityVectorRefMut<'_> {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpCapabilities_get_codecs(self.raw.as_ptr()) },
            "webrtc_RtpCapabilities_get_codecs",
        );
        RtpCodecCapabilityVectorRefMut::from_raw(raw)
    }
}

impl Drop for RtpCapabilities {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpCapabilities_delete(self.raw.as_ptr()) };
    }
}

/// webrtc::RtpCodec のラッパー。
pub struct RtpCodec {
    raw: NonNull<ffi::webrtc_RtpCodec>,
}

unsafe impl Send for RtpCodec {}

impl RtpCodec {
    pub fn new() -> Self {
        let raw = unsafe { ffi::webrtc_RtpCodec_new() };
        Self {
            raw: expect_non_null(raw, "webrtc_RtpCodec_new"),
        }
    }

    pub fn as_ref(&self) -> RtpCodecRef<'_> {
        RtpCodecRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> RtpCodecRefMut<'_> {
        RtpCodecRefMut::from_raw(self.raw)
    }

    pub fn set_kind(&mut self, media_type: MediaType) {
        self.as_mut().set_kind(media_type);
    }

    pub fn set_name(&mut self, name: &str) {
        self.as_mut().set_name(name);
    }

    pub fn name(&self) -> Result<String> {
        self.as_ref().name()
    }

    pub fn clock_rate(&self) -> Option<i32> {
        self.as_ref().clock_rate()
    }

    pub fn set_clock_rate(&mut self, value: Option<i32>) {
        self.as_mut().set_clock_rate(value);
    }

    pub fn num_channels(&self) -> Option<i32> {
        self.as_ref().num_channels()
    }

    pub fn set_num_channels(&mut self, value: Option<i32>) {
        self.as_mut().set_num_channels(value);
    }

    /// コーデックパラメータへの参照を返す。
    pub fn parameters(&self) -> CodecParameterMapRef<'_> {
        self.as_ref().parameters()
    }

    /// コーデックパラメータへの可変参照を返す。
    pub fn parameters_mut(&mut self) -> CodecParameterMapRefMut<'_> {
        let raw = unsafe { ffi::webrtc_RtpCodec_get_parameters(self.raw.as_ptr()) };
        CodecParameterMapRefMut::from_raw(expect_non_null(raw, "webrtc_RtpCodec_get_parameters"))
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpCodec {
        self.raw.as_ptr()
    }
}

impl Default for RtpCodec {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RtpCodec {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpCodec_delete(self.raw.as_ptr()) };
    }
}

/// webrtc::RtpCodec の借用ラッパー。
#[derive(Clone, Copy)]
pub struct RtpCodecRef<'a> {
    raw: ConstNonNull<ffi::webrtc_RtpCodec>,
    _marker: PhantomData<&'a ffi::webrtc_RtpCodec>,
}

unsafe impl<'a> Send for RtpCodecRef<'a> {}

impl<'a> RtpCodecRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_RtpCodec>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn name(&self) -> Result<String> {
        let ptr = unsafe { ffi::webrtc_RtpCodec_get_name_const(self.raw.as_ptr()) };
        CxxStringRef::from_ptr(expect_non_null_const(ptr, "webrtc_RtpCodec_get_name_const"))
            .to_string()
    }

    pub fn clock_rate(&self) -> Option<i32> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpCodec_get_clock_rate(self.raw.as_ptr(), has, value)
        })
    }

    pub fn num_channels(&self) -> Option<i32> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpCodec_get_num_channels(self.raw.as_ptr(), has, value)
        })
    }

    /// コーデックパラメータへの参照を返す。
    pub fn parameters(&self) -> CodecParameterMapRef<'a> {
        let ptr = unsafe { ffi::webrtc_RtpCodec_get_parameters_const(self.raw.as_ptr()) };
        CodecParameterMapRef::from_raw(expect_non_null_const(
            ptr,
            "webrtc_RtpCodec_get_parameters_const",
        ))
    }

    pub fn as_ptr(&self) -> *const ffi::webrtc_RtpCodec {
        self.raw.as_ptr()
    }
}

/// webrtc::RtpCodec の可変借用ラッパー。
pub struct RtpCodecRefMut<'a> {
    raw: NonNull<ffi::webrtc_RtpCodec>,
    _marker: PhantomData<&'a mut ffi::webrtc_RtpCodec>,
    cref: RtpCodecRef<'a>,
}

unsafe impl<'a> Send for RtpCodecRefMut<'a> {}

impl<'a> RtpCodecRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_RtpCodec>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: RtpCodecRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_RtpCodec {
        self.raw.as_ptr()
    }

    pub fn set_kind(&mut self, media_type: MediaType) {
        unsafe { ffi::webrtc_RtpCodec_set_kind(self.raw.as_ptr(), media_type.to_raw()) };
    }

    pub fn set_name(&mut self, name: &str) {
        unsafe {
            ffi::webrtc_RtpCodec_set_name(self.raw.as_ptr(), name.as_ptr() as *const _, name.len());
        }
    }

    pub fn set_clock_rate(&mut self, value: Option<i32>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpCodec_set_clock_rate(self.raw.as_ptr(), has, value_ptr)
        });
    }

    pub fn set_num_channels(&mut self, value: Option<i32>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpCodec_set_num_channels(self.raw.as_ptr(), has, value_ptr)
        });
    }

    /// コーデックパラメータへの可変参照を返す。
    pub fn parameters_mut(&mut self) -> CodecParameterMapRefMut<'_> {
        let raw = unsafe { ffi::webrtc_RtpCodec_get_parameters(self.raw.as_ptr()) };
        CodecParameterMapRefMut::from_raw(expect_non_null(raw, "webrtc_RtpCodec_get_parameters"))
    }
    pub fn as_ref(&self) -> RtpCodecRef<'_> {
        self.cref
    }

    pub fn name(&self) -> Result<String> {
        self.cref.name()
    }

    pub fn clock_rate(&self) -> Option<i32> {
        self.cref.clock_rate()
    }

    pub fn num_channels(&self) -> Option<i32> {
        self.cref.num_channels()
    }

    pub fn parameters(&self) -> CodecParameterMapRef<'_> {
        self.cref.parameters()
    }
}

/// webrtc::RtpCodecCapability のラッパー。
pub struct RtpCodecCapability {
    raw: NonNull<ffi::webrtc_RtpCodecCapability>,
}

unsafe impl Send for RtpCodecCapability {}

impl RtpCodecCapability {
    pub fn new() -> Self {
        let raw = unsafe { ffi::webrtc_RtpCodecCapability_new() };
        Self {
            raw: expect_non_null(raw, "webrtc_RtpCodecCapability_new"),
        }
    }

    pub fn as_ref(&self) -> RtpCodecCapabilityRef<'_> {
        RtpCodecCapabilityRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> RtpCodecCapabilityRefMut<'_> {
        RtpCodecCapabilityRefMut::from_raw(self.raw)
    }

    pub fn cast_to_codec(&self) -> RtpCodecRef<'_> {
        self.as_ref().cast_to_codec()
    }

    pub fn set_kind(&mut self, media_type: MediaType) {
        self.as_mut().set_kind(media_type);
    }

    pub fn set_name(&mut self, name: &str) {
        self.as_mut().set_name(name);
    }

    pub fn name(&self) -> Result<String> {
        self.as_ref().name()
    }

    pub fn clock_rate(&self) -> Option<i32> {
        self.as_ref().clock_rate()
    }

    pub fn set_clock_rate(&mut self, value: Option<i32>) {
        self.as_mut().set_clock_rate(value);
    }

    pub fn num_channels(&self) -> Option<i32> {
        self.as_ref().num_channels()
    }

    pub fn set_num_channels(&mut self, value: Option<i32>) {
        self.as_mut().set_num_channels(value);
    }

    pub fn parameters_mut(&mut self) -> CodecParameterMapRefMut<'_> {
        let raw =
            unsafe { ffi::webrtc_RtpCodecCapability_cast_to_webrtc_RtpCodec(self.raw.as_ptr()) };
        let raw = expect_non_null(raw, "webrtc_RtpCodecCapability_cast_to_webrtc_RtpCodec");
        let ptr = unsafe { ffi::webrtc_RtpCodec_get_parameters(raw.as_ptr()) };
        CodecParameterMapRefMut::from_raw(expect_non_null(ptr, "webrtc_RtpCodec_get_parameters"))
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpCodecCapability {
        self.raw.as_ptr()
    }
}

impl Default for RtpCodecCapability {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RtpCodecCapability {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpCodecCapability_delete(self.raw.as_ptr()) };
    }
}

/// RtpCodecCapability の借用ラッパー。
#[derive(Clone, Copy)]
pub struct RtpCodecCapabilityRef<'a> {
    raw: ConstNonNull<ffi::webrtc_RtpCodecCapability>,
    _marker: PhantomData<&'a ffi::webrtc_RtpCodecCapability>,
}

unsafe impl<'a> Send for RtpCodecCapabilityRef<'a> {}

impl<'a> RtpCodecCapabilityRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_RtpCodecCapability>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn cast_to_codec(&self) -> RtpCodecRef<'a> {
        let raw = unsafe {
            ffi::webrtc_RtpCodecCapability_cast_to_webrtc_RtpCodec_const(self.raw.as_ptr())
        };
        RtpCodecRef::from_raw(expect_non_null_const(
            raw,
            "webrtc_RtpCodecCapability_cast_to_webrtc_RtpCodec_const",
        ))
    }

    pub fn name(&self) -> Result<String> {
        self.cast_to_codec().name()
    }

    pub fn clock_rate(&self) -> Option<i32> {
        self.cast_to_codec().clock_rate()
    }

    pub fn num_channels(&self) -> Option<i32> {
        self.cast_to_codec().num_channels()
    }

    /// コーデックパラメータへの参照を返す。
    pub fn parameters(&self) -> CodecParameterMapRef<'a> {
        self.cast_to_codec().parameters()
    }

    pub fn as_ptr(&self) -> *const ffi::webrtc_RtpCodecCapability {
        self.raw.as_ptr()
    }
}

/// RtpCodecCapability の可変借用ラッパー。
pub struct RtpCodecCapabilityRefMut<'a> {
    raw: NonNull<ffi::webrtc_RtpCodecCapability>,
    _marker: PhantomData<&'a mut ffi::webrtc_RtpCodecCapability>,
    cref: RtpCodecCapabilityRef<'a>,
}

unsafe impl<'a> Send for RtpCodecCapabilityRefMut<'a> {}

impl<'a> RtpCodecCapabilityRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_RtpCodecCapability>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: RtpCodecCapabilityRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_RtpCodecCapability {
        self.raw.as_ptr()
    }

    /// 書き換え用に webrtc::RtpCodec へキャストした可変借用を返す。
    pub fn cast_to_codec_mut(&mut self) -> RtpCodecRefMut<'_> {
        let raw =
            unsafe { ffi::webrtc_RtpCodecCapability_cast_to_webrtc_RtpCodec(self.raw.as_ptr()) };
        let raw = expect_non_null(raw, "webrtc_RtpCodecCapability_cast_to_webrtc_RtpCodec");
        RtpCodecRefMut::from_raw(raw)
    }

    pub fn set_kind(&mut self, media_type: MediaType) {
        self.cast_to_codec_mut().set_kind(media_type);
    }

    pub fn set_name(&mut self, name: &str) {
        self.cast_to_codec_mut().set_name(name);
    }

    pub fn set_clock_rate(&mut self, value: Option<i32>) {
        self.cast_to_codec_mut().set_clock_rate(value);
    }

    pub fn set_num_channels(&mut self, value: Option<i32>) {
        self.cast_to_codec_mut().set_num_channels(value);
    }

    /// コーデックパラメータへの可変参照を返す。
    pub fn parameters_mut(&mut self) -> CodecParameterMapRefMut<'_> {
        let raw =
            unsafe { ffi::webrtc_RtpCodecCapability_cast_to_webrtc_RtpCodec(self.raw.as_ptr()) };
        let raw = expect_non_null(raw, "webrtc_RtpCodecCapability_cast_to_webrtc_RtpCodec");
        let ptr = unsafe { ffi::webrtc_RtpCodec_get_parameters(raw.as_ptr()) };
        CodecParameterMapRefMut::from_raw(expect_non_null(ptr, "webrtc_RtpCodec_get_parameters"))
    }
    pub fn as_ref(&self) -> RtpCodecCapabilityRef<'_> {
        self.cref
    }

    pub fn cast_to_codec(&self) -> RtpCodecRef<'_> {
        self.cref.cast_to_codec()
    }

    pub fn name(&self) -> Result<String> {
        self.cref.name()
    }

    pub fn clock_rate(&self) -> Option<i32> {
        self.cref.clock_rate()
    }

    pub fn num_channels(&self) -> Option<i32> {
        self.cref.num_channels()
    }

    pub fn parameters(&self) -> CodecParameterMapRef<'_> {
        self.cref.parameters()
    }
}

/// `std::vector<RtpCodecCapability>` の所有ラッパー。
pub struct RtpCodecCapabilityVector {
    raw: NonNull<ffi::webrtc_RtpCodecCapability_vector>,
}

unsafe impl Send for RtpCodecCapabilityVector {}

impl RtpCodecCapabilityVector {
    pub fn new(size: usize) -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpCodecCapability_vector_new(size) },
            "webrtc_RtpCodecCapability_vector_new",
        );
        Self { raw }
    }

    pub fn len(&self) -> usize {
        self.as_ref().len()
    }

    pub fn is_empty(&self) -> bool {
        self.as_ref().is_empty()
    }

    pub fn get(&self, index: usize) -> Option<RtpCodecCapabilityRef<'_>> {
        self.as_ref().get(index)
    }

    /// index の要素を書き換えるための可変ハンドルを返す。
    /// 範囲外の index では `None` を返す。
    pub fn get_mut(&mut self, index: usize) -> Option<RtpCodecCapabilityRefMut<'_>> {
        if index >= self.len() {
            return None;
        }
        // 返すハンドルのライフタイムを self の可変借用に縛るため、
        // as_mut() の戻り値 (一時値) には委譲せず、ここでハンドルを組み立てる。
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpCodecCapability_vector_get(self.raw.as_ptr(), index as i32) },
            "webrtc_RtpCodecCapability_vector_get",
        );
        Some(RtpCodecCapabilityRefMut::from_raw(raw))
    }

    pub fn push(&mut self, cap: &RtpCodecCapabilityRef<'_>) {
        self.as_mut().push(cap);
    }

    pub fn resize(&mut self, len: usize) {
        self.as_mut().resize(len);
    }

    pub fn set(&mut self, index: usize, cap: &RtpCodecCapabilityRef<'_>) -> bool {
        self.as_mut().set(index, cap)
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpCodecCapability_vector {
        self.raw.as_ptr()
    }

    pub fn as_ref(&self) -> RtpCodecCapabilityVectorRef<'_> {
        RtpCodecCapabilityVectorRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> RtpCodecCapabilityVectorRefMut<'_> {
        RtpCodecCapabilityVectorRefMut::from_raw(self.raw)
    }
}

impl Drop for RtpCodecCapabilityVector {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpCodecCapability_vector_delete(self.raw.as_ptr()) };
    }
}

/// `std::vector<RtpCodecCapability>` の借用ラッパー。
#[derive(Clone, Copy)]
pub struct RtpCodecCapabilityVectorRef<'a> {
    raw: ConstNonNull<ffi::webrtc_RtpCodecCapability_vector>,
    _marker: PhantomData<&'a ffi::webrtc_RtpCodecCapability_vector>,
}

unsafe impl<'a> Send for RtpCodecCapabilityVectorRef<'a> {}

impl<'a> RtpCodecCapabilityVectorRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_RtpCodecCapability_vector>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn len(&self) -> usize {
        let len = unsafe { ffi::webrtc_RtpCodecCapability_vector_size(self.raw.as_ptr()) };
        len.max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Option<RtpCodecCapabilityRef<'a>> {
        if index >= self.len() {
            return None;
        }
        let raw = expect_non_null_const(
            unsafe {
                ffi::webrtc_RtpCodecCapability_vector_get_const(self.raw.as_ptr(), index as i32)
            },
            "webrtc_RtpCodecCapability_vector_get_const",
        );
        Some(RtpCodecCapabilityRef::from_raw(raw))
    }
}

/// `std::vector<RtpCodecCapability>` の可変借用ラッパー。
pub struct RtpCodecCapabilityVectorRefMut<'a> {
    raw: NonNull<ffi::webrtc_RtpCodecCapability_vector>,
    _marker: PhantomData<&'a mut ffi::webrtc_RtpCodecCapability_vector>,
    cref: RtpCodecCapabilityVectorRef<'a>,
}

unsafe impl<'a> Send for RtpCodecCapabilityVectorRefMut<'a> {}

impl<'a> RtpCodecCapabilityVectorRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_RtpCodecCapability_vector>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: RtpCodecCapabilityVectorRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_RtpCodecCapability_vector {
        self.raw.as_ptr()
    }

    pub fn push(&mut self, cap: &RtpCodecCapabilityRef<'_>) {
        unsafe {
            ffi::webrtc_RtpCodecCapability_vector_push_back(self.raw.as_ptr(), cap.as_ptr());
        }
    }

    pub fn resize(&mut self, len: usize) {
        unsafe { ffi::webrtc_RtpCodecCapability_vector_resize(self.raw.as_ptr(), len) };
    }

    pub fn set(&mut self, index: usize, cap: &RtpCodecCapabilityRef<'_>) -> bool {
        if index >= self.len() {
            return false;
        }
        unsafe {
            ffi::webrtc_RtpCodecCapability_vector_set(
                self.raw.as_ptr(),
                index as i32,
                cap.as_ptr(),
            );
        }
        true
    }
    pub fn as_ref(&self) -> RtpCodecCapabilityVectorRef<'_> {
        self.cref
    }

    pub fn len(&self) -> usize {
        self.cref.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cref.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<RtpCodecCapabilityRef<'_>> {
        self.cref.get(index)
    }

    /// index の要素を書き換えるための可変ハンドルを返す。
    /// 範囲外の index では `None` を返す。
    pub fn get_mut(&mut self, index: usize) -> Option<RtpCodecCapabilityRefMut<'_>> {
        if index >= self.len() {
            return None;
        }
        // 書き換え用のハンドルを返すため、可変参照を返す非 const 版の get を使う。
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpCodecCapability_vector_get(self.raw.as_ptr(), index as i32) },
            "webrtc_RtpCodecCapability_vector_get",
        );
        Some(RtpCodecCapabilityRefMut::from_raw(raw))
    }
}

pub struct Resolution {
    raw: NonNull<ffi::webrtc_Resolution>,
}

unsafe impl Send for Resolution {}

impl Resolution {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_Resolution_new() },
            "webrtc_Resolution_new",
        );
        Self { raw }
    }

    pub fn width(&self) -> i32 {
        unsafe { ffi::webrtc_Resolution_get_width(self.raw.as_ptr()) }
    }

    pub fn set_width(&mut self, width: i32) {
        unsafe { ffi::webrtc_Resolution_set_width(self.raw.as_ptr(), width) };
    }

    pub fn height(&self) -> i32 {
        unsafe { ffi::webrtc_Resolution_get_height(self.raw.as_ptr()) }
    }

    pub fn set_height(&mut self, height: i32) {
        unsafe { ffi::webrtc_Resolution_set_height(self.raw.as_ptr(), height) };
    }

    fn as_ptr(&self) -> *mut ffi::webrtc_Resolution {
        self.raw.as_ptr()
    }
}

impl Default for Resolution {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Resolution {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_Resolution_delete(self.raw.as_ptr()) };
    }
}

/// RtpEncodingParameters のラッパー。
pub struct RtpEncodingParameters {
    raw: NonNull<ffi::webrtc_RtpEncodingParameters>,
}

unsafe impl Send for RtpEncodingParameters {}

impl RtpEncodingParameters {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpEncodingParameters_new() },
            "webrtc_RtpEncodingParameters_new",
        );
        Self { raw }
    }

    pub fn as_ref(&self) -> RtpEncodingParametersRef<'_> {
        RtpEncodingParametersRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> RtpEncodingParametersRefMut<'_> {
        RtpEncodingParametersRefMut::from_raw(self.raw)
    }

    pub fn set_rid(&mut self, rid: &str) {
        self.as_mut().set_rid(rid);
    }

    pub fn rid(&self) -> Result<String> {
        self.as_ref().rid()
    }

    pub fn ssrc(&self) -> Option<u32> {
        self.as_ref().ssrc()
    }

    pub fn set_ssrc(&mut self, value: Option<u32>) {
        self.as_mut().set_ssrc(value);
    }

    pub fn max_bitrate_bps(&self) -> Option<i32> {
        self.as_ref().max_bitrate_bps()
    }

    pub fn set_max_bitrate_bps(&mut self, value: Option<i32>) {
        self.as_mut().set_max_bitrate_bps(value);
    }

    pub fn min_bitrate_bps(&self) -> Option<i32> {
        self.as_ref().min_bitrate_bps()
    }

    pub fn set_min_bitrate_bps(&mut self, value: Option<i32>) {
        self.as_mut().set_min_bitrate_bps(value);
    }

    pub fn max_framerate(&self) -> Option<f64> {
        self.as_ref().max_framerate()
    }

    pub fn set_max_framerate(&mut self, value: Option<f64>) {
        self.as_mut().set_max_framerate(value);
    }

    pub fn scale_resolution_down_by(&self) -> Option<f64> {
        self.as_ref().scale_resolution_down_by()
    }

    pub fn set_scale_resolution_down_by(&mut self, value: Option<f64>) {
        self.as_mut().set_scale_resolution_down_by(value);
    }

    pub fn scale_resolution_down_to(&self) -> Option<Resolution> {
        self.as_ref().scale_resolution_down_to()
    }

    pub fn set_scale_resolution_down_to(&mut self, value: Option<&Resolution>) {
        self.as_mut().set_scale_resolution_down_to(value);
    }

    pub fn active(&self) -> bool {
        self.as_ref().active()
    }

    pub fn set_active(&mut self, active: bool) {
        self.as_mut().set_active(active);
    }

    pub fn adaptive_ptime(&self) -> bool {
        self.as_ref().adaptive_ptime()
    }

    pub fn set_adaptive_ptime(&mut self, adaptive_ptime: bool) {
        self.as_mut().set_adaptive_ptime(adaptive_ptime);
    }

    pub fn scalability_mode(&self) -> Result<Option<String>> {
        self.as_ref().scalability_mode()
    }

    pub fn set_scalability_mode(&mut self, value: Option<&str>) {
        self.as_mut().set_scalability_mode(value);
    }

    pub fn codec(&self) -> Option<RtpCodecRef<'_>> {
        self.as_ref().codec()
    }

    pub fn set_codec(&mut self, codec: Option<&RtpCodec>) {
        self.as_mut().set_codec(codec);
    }

    pub fn bitrate_priority(&self) -> f64 {
        self.as_ref().bitrate_priority()
    }

    pub fn set_bitrate_priority(&mut self, value: f64) {
        self.as_mut().set_bitrate_priority(value);
    }

    pub fn network_priority(&self) -> Priority {
        self.as_ref().network_priority()
    }

    pub fn set_network_priority(&mut self, value: Priority) {
        self.as_mut().set_network_priority(value);
    }

    pub fn request_key_frame(&self) -> bool {
        self.as_ref().request_key_frame()
    }

    pub fn set_request_key_frame(&mut self, value: bool) {
        self.as_mut().set_request_key_frame(value);
    }

    pub fn num_temporal_layers(&self) -> Option<i32> {
        self.as_ref().num_temporal_layers()
    }

    pub fn set_num_temporal_layers(&mut self, value: Option<i32>) {
        self.as_mut().set_num_temporal_layers(value);
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpEncodingParameters {
        self.raw.as_ptr()
    }
}

impl Default for RtpEncodingParameters {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RtpEncodingParameters {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpEncodingParameters_delete(self.raw.as_ptr()) };
    }
}

/// RtpEncodingParameters の借用ラッパー。
#[derive(Clone, Copy)]
pub struct RtpEncodingParametersRef<'a> {
    raw: ConstNonNull<ffi::webrtc_RtpEncodingParameters>,
    _marker: PhantomData<&'a ffi::webrtc_RtpEncodingParameters>,
}

unsafe impl<'a> Send for RtpEncodingParametersRef<'a> {}

impl<'a> RtpEncodingParametersRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_RtpEncodingParameters>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn rid(&self) -> Result<String> {
        let ptr = unsafe { ffi::webrtc_RtpEncodingParameters_get_rid_const(self.raw.as_ptr()) };
        CxxStringRef::from_ptr(expect_non_null_const(
            ptr,
            "webrtc_RtpEncodingParameters_get_rid_const",
        ))
        .to_string()
    }

    pub fn ssrc(&self) -> Option<u32> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpEncodingParameters_get_ssrc(self.raw.as_ptr(), has, value)
        })
    }

    pub fn max_bitrate_bps(&self) -> Option<i32> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpEncodingParameters_get_max_bitrate_bps(self.raw.as_ptr(), has, value)
        })
    }

    pub fn min_bitrate_bps(&self) -> Option<i32> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpEncodingParameters_get_min_bitrate_bps(self.raw.as_ptr(), has, value)
        })
    }

    pub fn max_framerate(&self) -> Option<f64> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpEncodingParameters_get_max_framerate(self.raw.as_ptr(), has, value)
        })
    }

    pub fn scale_resolution_down_by(&self) -> Option<f64> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpEncodingParameters_get_scale_resolution_down_by(
                self.raw.as_ptr(),
                has,
                value,
            )
        })
    }

    pub fn scale_resolution_down_to(&self) -> Option<Resolution> {
        get_optional_object(
            Resolution::new(),
            |resolution| resolution.as_ptr(),
            |has, resolution| unsafe {
                ffi::webrtc_RtpEncodingParameters_get_scale_resolution_down_to(
                    self.raw.as_ptr(),
                    has,
                    resolution,
                )
            },
        )
    }

    pub fn active(&self) -> bool {
        unsafe { ffi::webrtc_RtpEncodingParameters_get_active(self.raw.as_ptr()) != 0 }
    }

    pub fn adaptive_ptime(&self) -> bool {
        unsafe { ffi::webrtc_RtpEncodingParameters_get_adaptive_ptime(self.raw.as_ptr()) != 0 }
    }

    pub fn scalability_mode(&self) -> Result<Option<String>> {
        get_optional_ptr_const(
            "webrtc_RtpEncodingParameters_get_scalability_mode_const",
            |has, value| unsafe {
                ffi::webrtc_RtpEncodingParameters_get_scalability_mode_const(
                    self.raw.as_ptr(),
                    has,
                    value,
                )
            },
        )
        .map(|raw| CxxStringRef::from_ptr(raw).to_string())
        .transpose()
    }

    pub fn codec(&self) -> Option<RtpCodecRef<'a>> {
        get_optional_ptr_const(
            "webrtc_RtpEncodingParameters_get_codec_const",
            |has, value| unsafe {
                ffi::webrtc_RtpEncodingParameters_get_codec_const(self.raw.as_ptr(), has, value)
            },
        )
        .map(RtpCodecRef::from_raw)
    }

    pub fn bitrate_priority(&self) -> f64 {
        unsafe { ffi::webrtc_RtpEncodingParameters_get_bitrate_priority(self.raw.as_ptr()) }
    }

    pub fn network_priority(&self) -> Priority {
        let v =
            unsafe { ffi::webrtc_RtpEncodingParameters_get_network_priority(self.raw.as_ptr()) };
        Priority::from_raw(v)
    }

    pub fn request_key_frame(&self) -> bool {
        unsafe { ffi::webrtc_RtpEncodingParameters_get_request_key_frame(self.raw.as_ptr()) != 0 }
    }

    pub fn num_temporal_layers(&self) -> Option<i32> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpEncodingParameters_get_num_temporal_layers(self.raw.as_ptr(), has, value)
        })
    }
}

/// RtpEncodingParameters の可変借用ラッパー。
pub struct RtpEncodingParametersRefMut<'a> {
    raw: NonNull<ffi::webrtc_RtpEncodingParameters>,
    _marker: PhantomData<&'a mut ffi::webrtc_RtpEncodingParameters>,
    cref: RtpEncodingParametersRef<'a>,
}

unsafe impl<'a> Send for RtpEncodingParametersRefMut<'a> {}

impl<'a> RtpEncodingParametersRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_RtpEncodingParameters>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: RtpEncodingParametersRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_RtpEncodingParameters {
        self.raw.as_ptr()
    }

    pub fn set_rid(&mut self, rid: &str) {
        unsafe {
            ffi::webrtc_RtpEncodingParameters_set_rid(
                self.raw.as_ptr(),
                rid.as_ptr() as *const _,
                rid.len(),
            );
        }
    }

    pub fn set_ssrc(&mut self, value: Option<u32>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpEncodingParameters_set_ssrc(self.raw.as_ptr(), has, value_ptr)
        });
    }

    pub fn set_max_bitrate_bps(&mut self, value: Option<i32>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpEncodingParameters_set_max_bitrate_bps(self.raw.as_ptr(), has, value_ptr)
        });
    }

    pub fn set_min_bitrate_bps(&mut self, value: Option<i32>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpEncodingParameters_set_min_bitrate_bps(self.raw.as_ptr(), has, value_ptr)
        });
    }

    pub fn set_max_framerate(&mut self, value: Option<f64>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpEncodingParameters_set_max_framerate(self.raw.as_ptr(), has, value_ptr)
        });
    }

    pub fn set_scale_resolution_down_by(&mut self, value: Option<f64>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpEncodingParameters_set_scale_resolution_down_by(
                self.raw.as_ptr(),
                has,
                value_ptr,
            )
        });
    }

    pub fn set_scale_resolution_down_to(&mut self, value: Option<&Resolution>) {
        set_optional_object(
            value,
            |resolution| resolution.as_ptr(),
            |has, resolution| unsafe {
                ffi::webrtc_RtpEncodingParameters_set_scale_resolution_down_to(
                    self.raw.as_ptr(),
                    has,
                    resolution,
                )
            },
        );
    }

    pub fn set_active(&mut self, active: bool) {
        unsafe {
            ffi::webrtc_RtpEncodingParameters_set_active(
                self.raw.as_ptr(),
                if active { 1 } else { 0 },
            )
        };
    }

    pub fn set_adaptive_ptime(&mut self, adaptive_ptime: bool) {
        unsafe {
            ffi::webrtc_RtpEncodingParameters_set_adaptive_ptime(
                self.raw.as_ptr(),
                if adaptive_ptime { 1 } else { 0 },
            )
        };
    }

    pub fn set_scalability_mode(&mut self, value: Option<&str>) {
        set_optional_slice(value.map(str::as_bytes), |has, value, value_len| unsafe {
            ffi::webrtc_RtpEncodingParameters_set_scalability_mode(
                self.raw.as_ptr(),
                has,
                value as *const _,
                value_len,
            )
        });
    }

    /// 書き換え用に codec への可変参照を返す。
    pub fn codec_mut(&mut self) -> Option<RtpCodecRefMut<'_>> {
        let raw = get_optional_ptr(
            "webrtc_RtpEncodingParameters_get_codec",
            |has, value| unsafe {
                ffi::webrtc_RtpEncodingParameters_get_codec(self.raw.as_ptr(), has, value)
            },
        );
        raw.map(RtpCodecRefMut::from_raw)
    }

    pub fn set_codec(&mut self, codec: Option<&RtpCodec>) {
        set_optional_object(
            codec,
            |codec| codec.as_ptr(),
            |has, codec| unsafe {
                ffi::webrtc_RtpEncodingParameters_set_codec(self.raw.as_ptr(), has, codec)
            },
        );
    }

    pub fn set_bitrate_priority(&mut self, value: f64) {
        unsafe {
            ffi::webrtc_RtpEncodingParameters_set_bitrate_priority(self.raw.as_ptr(), value);
        }
    }

    pub fn set_network_priority(&mut self, value: Priority) {
        unsafe {
            ffi::webrtc_RtpEncodingParameters_set_network_priority(
                self.raw.as_ptr(),
                value.to_raw(),
            );
        }
    }

    pub fn set_request_key_frame(&mut self, value: bool) {
        unsafe {
            ffi::webrtc_RtpEncodingParameters_set_request_key_frame(
                self.raw.as_ptr(),
                if value { 1 } else { 0 },
            );
        }
    }

    pub fn set_num_temporal_layers(&mut self, value: Option<i32>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpEncodingParameters_set_num_temporal_layers(
                self.raw.as_ptr(),
                has,
                value_ptr,
            )
        });
    }
    pub fn as_ref(&self) -> RtpEncodingParametersRef<'_> {
        self.cref
    }

    pub fn rid(&self) -> Result<String> {
        self.cref.rid()
    }

    pub fn ssrc(&self) -> Option<u32> {
        self.cref.ssrc()
    }

    pub fn max_bitrate_bps(&self) -> Option<i32> {
        self.cref.max_bitrate_bps()
    }

    pub fn min_bitrate_bps(&self) -> Option<i32> {
        self.cref.min_bitrate_bps()
    }

    pub fn max_framerate(&self) -> Option<f64> {
        self.cref.max_framerate()
    }

    pub fn scale_resolution_down_by(&self) -> Option<f64> {
        self.cref.scale_resolution_down_by()
    }

    pub fn scale_resolution_down_to(&self) -> Option<Resolution> {
        self.cref.scale_resolution_down_to()
    }

    pub fn active(&self) -> bool {
        self.cref.active()
    }

    pub fn adaptive_ptime(&self) -> bool {
        self.cref.adaptive_ptime()
    }

    pub fn scalability_mode(&self) -> Result<Option<String>> {
        self.cref.scalability_mode()
    }

    pub fn codec(&self) -> Option<RtpCodecRef<'_>> {
        self.cref.codec()
    }

    pub fn bitrate_priority(&self) -> f64 {
        self.cref.bitrate_priority()
    }

    pub fn network_priority(&self) -> Priority {
        self.cref.network_priority()
    }

    pub fn request_key_frame(&self) -> bool {
        self.cref.request_key_frame()
    }

    pub fn num_temporal_layers(&self) -> Option<i32> {
        self.cref.num_temporal_layers()
    }
}

/// `std::vector<RtpEncodingParameters>` の所有ラッパー。
pub struct RtpEncodingParametersVector {
    raw: NonNull<ffi::webrtc_RtpEncodingParameters_vector>,
}

unsafe impl Send for RtpEncodingParametersVector {}

impl RtpEncodingParametersVector {
    pub fn new(size: usize) -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpEncodingParameters_vector_new(size) },
            "webrtc_RtpEncodingParameters_vector_new",
        );
        Self { raw }
    }

    pub fn len(&self) -> usize {
        let len = unsafe { ffi::webrtc_RtpEncodingParameters_vector_size(self.raw.as_ptr()) };
        len.max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Option<RtpEncodingParametersRef<'_>> {
        if index >= self.len() {
            return None;
        }

        let raw = expect_non_null_const(
            unsafe {
                ffi::webrtc_RtpEncodingParameters_vector_get_const(self.raw.as_ptr(), index as i32)
            },
            "webrtc_RtpEncodingParameters_vector_get_const",
        );
        Some(RtpEncodingParametersRef::from_raw(raw))
    }

    /// index の要素を書き換えるための可変ハンドルを返す。
    /// 範囲外の index では `None` を返す。
    pub fn get_mut(&mut self, index: usize) -> Option<RtpEncodingParametersRefMut<'_>> {
        if index >= self.len() {
            return None;
        }
        // 書き換え用のハンドルを返すため、可変参照を返す非 const 版の get を使う。
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_RtpEncodingParameters_vector_get(self.raw.as_ptr(), index as i32)
            },
            "webrtc_RtpEncodingParameters_vector_get",
        );
        Some(RtpEncodingParametersRefMut::from_raw(raw))
    }

    pub fn push(&mut self, enc: &RtpEncodingParameters) {
        unsafe {
            ffi::webrtc_RtpEncodingParameters_vector_push_back(self.raw.as_ptr(), enc.as_ptr());
        }
    }

    pub fn resize(&mut self, len: usize) {
        unsafe { ffi::webrtc_RtpEncodingParameters_vector_resize(self.raw.as_ptr(), len) };
    }

    pub fn set(&mut self, index: usize, enc: &RtpEncodingParameters) -> bool {
        if index >= self.len() {
            return false;
        }
        unsafe {
            ffi::webrtc_RtpEncodingParameters_vector_set(
                self.raw.as_ptr(),
                index as i32,
                enc.as_ptr(),
            );
        }
        true
    }

    pub(crate) fn clone_from_raw(src: NonNull<ffi::webrtc_RtpEncodingParameters_vector>) -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpEncodingParameters_vector_clone(src.as_ptr()) },
            "webrtc_RtpEncodingParameters_vector_clone",
        );
        Self { raw }
    }

    pub fn clone_self(&self) -> Self {
        Self::clone_from_raw(self.raw)
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpEncodingParameters_vector {
        self.raw.as_ptr()
    }
}

impl Clone for RtpEncodingParametersVector {
    fn clone(&self) -> Self {
        self.clone_self()
    }
}

impl Drop for RtpEncodingParametersVector {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpEncodingParameters_vector_delete(self.raw.as_ptr()) };
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    VeryLow,
    Low,
    Medium,
    High,
    Unknown(i32),
}

impl Priority {
    pub fn from_raw(v: i32) -> Self {
        match v {
            x if x == unsafe { ffi::webrtc_Priority_kVeryLow } => Priority::VeryLow,
            x if x == unsafe { ffi::webrtc_Priority_kLow } => Priority::Low,
            x if x == unsafe { ffi::webrtc_Priority_kMedium } => Priority::Medium,
            x if x == unsafe { ffi::webrtc_Priority_kHigh } => Priority::High,
            _ => Priority::Unknown(v),
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            Priority::VeryLow => unsafe { ffi::webrtc_Priority_kVeryLow },
            Priority::Low => unsafe { ffi::webrtc_Priority_kLow },
            Priority::Medium => unsafe { ffi::webrtc_Priority_kMedium },
            Priority::High => unsafe { ffi::webrtc_Priority_kHigh },
            Priority::Unknown(v) => v,
        }
    }
}

unsafe impl Send for Priority {}

pub fn default_bitrate_priority() -> f64 {
    unsafe { ffi::webrtc_kDefaultBitratePriority }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DegradationPreference {
    MaintainFramerateAndResolution,
    MaintainFramerate,
    MaintainResolution,
    Balanced,
    Unknown(i32),
}

impl DegradationPreference {
    pub fn from_raw(v: i32) -> Self {
        match v {
            x if x
                == unsafe {
                    ffi::webrtc_DegradationPreference_MAINTAIN_FRAMERATE_AND_RESOLUTION
                } =>
            {
                DegradationPreference::MaintainFramerateAndResolution
            }
            x if x == unsafe { ffi::webrtc_DegradationPreference_MAINTAIN_FRAMERATE } => {
                DegradationPreference::MaintainFramerate
            }
            x if x == unsafe { ffi::webrtc_DegradationPreference_MAINTAIN_RESOLUTION } => {
                DegradationPreference::MaintainResolution
            }
            x if x == unsafe { ffi::webrtc_DegradationPreference_BALANCED } => {
                DegradationPreference::Balanced
            }
            _ => DegradationPreference::Unknown(v),
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            DegradationPreference::MaintainFramerateAndResolution => unsafe {
                ffi::webrtc_DegradationPreference_MAINTAIN_FRAMERATE_AND_RESOLUTION
            },
            DegradationPreference::MaintainFramerate => unsafe {
                ffi::webrtc_DegradationPreference_MAINTAIN_FRAMERATE
            },
            DegradationPreference::MaintainResolution => unsafe {
                ffi::webrtc_DegradationPreference_MAINTAIN_RESOLUTION
            },
            DegradationPreference::Balanced => unsafe {
                ffi::webrtc_DegradationPreference_BALANCED
            },
            DegradationPreference::Unknown(v) => v,
        }
    }
}

unsafe impl Send for DegradationPreference {}

/// webrtc::RtpParameters のラッパー。
pub struct RtpParameters {
    raw: NonNull<ffi::webrtc_RtpParameters>,
}

unsafe impl Send for RtpParameters {}

impl RtpParameters {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpParameters_new() },
            "webrtc_RtpParameters_new",
        );
        Self { raw }
    }

    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_RtpParameters>) -> Self {
        Self { raw }
    }

    pub fn transaction_id(&self) -> Result<String> {
        let ptr = unsafe { ffi::webrtc_RtpParameters_get_transaction_id(self.raw.as_ptr()) };
        CxxStringRef::from_ptr(expect_non_null_const(
            ptr,
            "webrtc_RtpParameters_get_transaction_id",
        ))
        .to_string()
    }

    pub fn set_transaction_id(&mut self, value: &str) {
        unsafe {
            ffi::webrtc_RtpParameters_set_transaction_id(
                self.raw.as_ptr(),
                value.as_ptr() as *const _,
                value.len(),
            );
        }
    }

    pub fn mid(&self) -> Result<String> {
        let ptr = unsafe { ffi::webrtc_RtpParameters_get_mid(self.raw.as_ptr()) };
        CxxStringRef::from_ptr(expect_non_null_const(ptr, "webrtc_RtpParameters_get_mid"))
            .to_string()
    }

    pub fn set_mid(&mut self, value: &str) {
        unsafe {
            ffi::webrtc_RtpParameters_set_mid(
                self.raw.as_ptr(),
                value.as_ptr() as *const _,
                value.len(),
            );
        }
    }

    pub fn encodings(&self) -> RtpEncodingParametersVector {
        let ptr = unsafe { ffi::webrtc_RtpParameters_get_encodings(self.raw.as_ptr()) };
        let raw = expect_non_null(ptr, "webrtc_RtpParameters_get_encodings");
        RtpEncodingParametersVector::clone_from_raw(raw)
    }

    pub fn set_encodings(&mut self, encodings: &RtpEncodingParametersVector) {
        unsafe { ffi::webrtc_RtpParameters_set_encodings(self.raw.as_ptr(), encodings.as_ptr()) };
    }

    pub fn degradation_preference(&self) -> Option<DegradationPreference> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_RtpParameters_get_degradation_preference(self.raw.as_ptr(), has, value)
        })
        .map(DegradationPreference::from_raw)
    }

    pub fn set_degradation_preference(&mut self, value: Option<DegradationPreference>) {
        set_optional_scalar(
            value.map(DegradationPreference::to_raw),
            |has, value| unsafe {
                ffi::webrtc_RtpParameters_set_degradation_preference(self.raw.as_ptr(), has, value)
            },
        );
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpParameters {
        self.raw.as_ptr()
    }
}

impl Default for RtpParameters {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RtpParameters {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpParameters_delete(self.raw.as_ptr()) };
    }
}

/// webrtc::AbsoluteCaptureTime のラッパー。
///
/// パケットに含まれる最初の音声または映像フレームをキャプチャした時刻を保持する。
pub struct AbsoluteCaptureTime {
    raw: NonNull<ffi::webrtc_AbsoluteCaptureTime>,
}

unsafe impl Send for AbsoluteCaptureTime {}

impl AbsoluteCaptureTime {
    /// `absolute_capture_timestamp()` が 0、`estimated_capture_clock_offset()` が
    /// `None` の状態で生成する。
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_AbsoluteCaptureTime_new() },
            "webrtc_AbsoluteCaptureTime_new",
        );
        Self { raw }
    }

    /// 借用した値をコピーして生成する。
    fn copy_from(raw: ConstNonNull<ffi::webrtc_AbsoluteCaptureTime>) -> Self {
        let mut value = Self::new();
        value.set_absolute_capture_timestamp(unsafe {
            ffi::webrtc_AbsoluteCaptureTime_get_absolute_capture_timestamp(raw.as_ptr())
        });
        let offset = get_optional_scalar(|has, out_value| unsafe {
            ffi::webrtc_AbsoluteCaptureTime_get_estimated_capture_clock_offset(
                raw.as_ptr(),
                has,
                out_value,
            )
        });
        value.set_estimated_capture_clock_offset(offset);
        value
    }

    /// パケットに含まれる最初の音声または映像フレームをキャプチャした NTP 時刻
    /// (UQ32.32) を返す。
    pub fn absolute_capture_timestamp(&self) -> u64 {
        unsafe { ffi::webrtc_AbsoluteCaptureTime_get_absolute_capture_timestamp(self.raw.as_ptr()) }
    }

    /// パケットに含まれる最初の音声または映像フレームをキャプチャした NTP 時刻
    /// (UQ32.32) を設定する。
    pub fn set_absolute_capture_timestamp(&mut self, absolute_capture_timestamp: u64) {
        unsafe {
            ffi::webrtc_AbsoluteCaptureTime_set_absolute_capture_timestamp(
                self.raw.as_ptr(),
                absolute_capture_timestamp,
            )
        };
    }

    /// 送信側が推定した、送信側の NTP クロックとキャプチャ側の NTP クロックの差を
    /// 返す。符号付き 2 の補数の Q32.32 (上位 32 bit が秒、下位 32 bit が小数) で、
    /// キャプチャ側の NTP クロック = 送信側の NTP クロック + この値 の関係になる。
    ///
    /// 送信側がオフセットを推定していない場合は `None` を返す。
    pub fn estimated_capture_clock_offset(&self) -> Option<i64> {
        get_optional_scalar(|has, out_value| unsafe {
            ffi::webrtc_AbsoluteCaptureTime_get_estimated_capture_clock_offset(
                self.raw.as_ptr(),
                has,
                out_value,
            )
        })
    }

    /// 送信側が推定した、送信側の NTP クロックとキャプチャ側の NTP クロックの差を
    /// 設定する。符号付き 2 の補数の Q32.32 (上位 32 bit が秒、下位 32 bit が小数) で、
    /// キャプチャ側の NTP クロック = 送信側の NTP クロック + この値 の関係になる。
    ///
    /// `None` を指定すると未設定にする。
    pub fn set_estimated_capture_clock_offset(
        &mut self,
        estimated_capture_clock_offset: Option<i64>,
    ) {
        set_optional_scalar(estimated_capture_clock_offset, |has, value| unsafe {
            ffi::webrtc_AbsoluteCaptureTime_set_estimated_capture_clock_offset(
                self.raw.as_ptr(),
                has,
                value,
            )
        });
    }
}

impl Default for AbsoluteCaptureTime {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AbsoluteCaptureTime {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_AbsoluteCaptureTime_delete(self.raw.as_ptr()) };
    }
}

/// webrtc::RtpPacketInfo のラッパー。
///
/// 音声・映像フレームを組み立てるのに使った RTP パケット 1 個分の情報を保持する。
pub struct RtpPacketInfo {
    raw: NonNull<ffi::webrtc_RtpPacketInfo>,
}

unsafe impl Send for RtpPacketInfo {}

impl RtpPacketInfo {
    /// 各フィールドを初期値にしたパケット情報を生成する。
    ///
    /// `ssrc()` / `sequence_number()` / `rtp_timestamp()` は 0、`csrcs()` は空、
    /// `audio_level()` / `absolute_capture_time()` / `local_capture_clock_offset()`
    /// は `None` になる。
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpPacketInfo_new() },
            "webrtc_RtpPacketInfo_new",
        );
        Self { raw }
    }

    /// 借用ハンドルを返す。
    pub fn as_ref(&self) -> RtpPacketInfoRef<'_> {
        RtpPacketInfoRef::from_raw(ConstNonNull::from(self.raw))
    }

    /// SSRC を返す。
    pub fn ssrc(&self) -> u32 {
        self.as_ref().ssrc()
    }

    /// SSRC を設定する。
    pub fn set_ssrc(&mut self, value: u32) {
        unsafe { ffi::webrtc_RtpPacketInfo_set_ssrc(self.raw.as_ptr(), value) };
    }

    /// シーケンス番号を返す。
    pub fn sequence_number(&self) -> u16 {
        self.as_ref().sequence_number()
    }

    /// シーケンス番号を設定する。
    pub fn set_sequence_number(&mut self, value: u16) {
        unsafe { ffi::webrtc_RtpPacketInfo_set_sequence_number(self.raw.as_ptr(), value) };
    }

    /// CSRC の一覧を返す。
    ///
    /// 値はコピーして返す。
    pub fn csrcs(&self) -> Vec<u32> {
        self.as_ref().csrcs()
    }

    /// CSRC の一覧を設定する。
    pub fn set_csrcs(&mut self, value: &[u32]) {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_uint32_vector_new(0) },
            "webrtc_uint32_vector_new",
        );
        for csrc in value {
            unsafe { ffi::webrtc_uint32_vector_push_back_value(raw.as_ptr(), *csrc) };
        }
        unsafe { ffi::webrtc_RtpPacketInfo_set_csrcs(self.raw.as_ptr(), raw.as_ptr()) };
        unsafe { ffi::webrtc_uint32_vector_delete(raw.as_ptr()) };
    }

    /// RTP タイムスタンプを返す。
    pub fn rtp_timestamp(&self) -> u32 {
        self.as_ref().rtp_timestamp()
    }

    /// RTP タイムスタンプを設定する。
    pub fn set_rtp_timestamp(&mut self, value: u32) {
        unsafe { ffi::webrtc_RtpPacketInfo_set_rtp_timestamp(self.raw.as_ptr(), value) };
    }

    /// パケットを受信した時刻 (マイクロ秒) を返す。
    pub fn receive_time(&self) -> i64 {
        self.as_ref().receive_time()
    }

    /// パケットを受信した時刻 (マイクロ秒) を設定する。
    pub fn set_receive_time(&mut self, value: i64) {
        unsafe { ffi::webrtc_RtpPacketInfo_set_receive_time(self.raw.as_ptr(), value) };
    }

    /// audio level ヘッダー拡張の値 (dBov) を返す。
    ///
    /// ヘッダー拡張が無い場合は `None` を返す。
    pub fn audio_level(&self) -> Option<u8> {
        self.as_ref().audio_level()
    }

    /// audio level ヘッダー拡張の値 (dBov) を設定する。
    ///
    /// 値は 0 から 127 の範囲で指定する。`None` を指定すると未設定にする。
    pub fn set_audio_level(&mut self, value: Option<u8>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpPacketInfo_set_audio_level(self.raw.as_ptr(), has, value_ptr)
        });
    }

    /// absolute capture time ヘッダー拡張の値を返す。
    ///
    /// ヘッダー拡張が無い場合は `None` を返す。
    pub fn absolute_capture_time(&self) -> Option<AbsoluteCaptureTime> {
        self.as_ref().absolute_capture_time()
    }

    /// absolute capture time ヘッダー拡張の値を設定する。
    ///
    /// `None` を指定すると未設定にする。値をコピーして保持するため、呼び出し後に
    /// `value` を破棄してよい。
    pub fn set_absolute_capture_time(&mut self, value: Option<&AbsoluteCaptureTime>) {
        set_optional_object(
            value,
            |capture_time| capture_time.raw.as_ptr(),
            |has, capture_time| unsafe {
                ffi::webrtc_RtpPacketInfo_set_absolute_capture_time(
                    self.raw.as_ptr(),
                    has,
                    capture_time,
                )
            },
        );
    }

    /// ローカルクロックとキャプチャ側クロックの差 (マイクロ秒) を返す。
    ///
    /// [AbsoluteCaptureTime::estimated_capture_clock_offset] がリモートの送信側と
    /// キャプチャ側の差を表すのに対し、こちらはローカルとキャプチャ側の差を表し、
    /// キャプチャ側のクロック = ローカルのクロック + この値 の関係になる。
    /// 値が無い場合は `None` を返す。
    pub fn local_capture_clock_offset(&self) -> Option<i64> {
        self.as_ref().local_capture_clock_offset()
    }

    /// ローカルクロックとキャプチャ側クロックの差 (マイクロ秒) を設定する。
    ///
    /// `None` を指定すると未設定にする。
    pub fn set_local_capture_clock_offset(&mut self, value: Option<i64>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_RtpPacketInfo_set_local_capture_clock_offset(
                self.raw.as_ptr(),
                has,
                value_ptr,
            )
        });
    }

    fn as_ptr(&self) -> *mut ffi::webrtc_RtpPacketInfo {
        self.raw.as_ptr()
    }
}

impl Default for RtpPacketInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RtpPacketInfo {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpPacketInfo_delete(self.raw.as_ptr()) };
    }
}

/// webrtc::RtpPacketInfo の借用ラッパー。
#[derive(Clone, Copy)]
pub struct RtpPacketInfoRef<'a> {
    raw: ConstNonNull<ffi::webrtc_RtpPacketInfo>,
    _marker: PhantomData<&'a ffi::webrtc_RtpPacketInfo>,
}

unsafe impl<'a> Send for RtpPacketInfoRef<'a> {}

impl<'a> RtpPacketInfoRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_RtpPacketInfo>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    /// SSRC を返す。
    pub fn ssrc(&self) -> u32 {
        unsafe { ffi::webrtc_RtpPacketInfo_ssrc(self.raw.as_ptr()) }
    }

    /// シーケンス番号を返す。
    pub fn sequence_number(&self) -> u16 {
        unsafe { ffi::webrtc_RtpPacketInfo_sequence_number(self.raw.as_ptr()) }
    }

    /// CSRC の一覧を返す。
    ///
    /// 値はコピーして返す。
    pub fn csrcs(&self) -> Vec<u32> {
        let raw = expect_non_null_const(
            unsafe { ffi::webrtc_RtpPacketInfo_csrcs(self.raw.as_ptr()) },
            "webrtc_RtpPacketInfo_csrcs",
        );
        let len = unsafe { ffi::webrtc_uint32_vector_size(raw.as_ptr()) }.max(0);
        let mut csrcs = Vec::new();
        for index in 0..len {
            let value = expect_non_null_const(
                unsafe { ffi::webrtc_uint32_vector_get_const(raw.as_ptr(), index) },
                "webrtc_uint32_vector_get_const",
            );
            csrcs.push(unsafe { ffi::webrtc_uint32_value(value.as_ptr()) });
        }
        csrcs
    }

    /// RTP タイムスタンプを返す。
    pub fn rtp_timestamp(&self) -> u32 {
        unsafe { ffi::webrtc_RtpPacketInfo_rtp_timestamp(self.raw.as_ptr()) }
    }

    /// パケットを受信した時刻 (マイクロ秒) を返す。
    pub fn receive_time(&self) -> i64 {
        unsafe { ffi::webrtc_RtpPacketInfo_receive_time(self.raw.as_ptr()) }
    }

    /// audio level ヘッダー拡張の値 (dBov) を返す。
    ///
    /// ヘッダー拡張が無い場合は `None` を返す。
    pub fn audio_level(&self) -> Option<u8> {
        get_optional_scalar(|has, out_value| unsafe {
            ffi::webrtc_RtpPacketInfo_audio_level(self.raw.as_ptr(), has, out_value)
        })
    }

    /// absolute capture time ヘッダー拡張の値のコピーを返す。
    ///
    /// ヘッダー拡張が無い場合は `None` を返す。
    pub fn absolute_capture_time(&self) -> Option<AbsoluteCaptureTime> {
        get_optional_ptr_const(
            "webrtc_RtpPacketInfo_absolute_capture_time",
            |has, out_value| unsafe {
                ffi::webrtc_RtpPacketInfo_absolute_capture_time(self.raw.as_ptr(), has, out_value)
            },
        )
        .map(AbsoluteCaptureTime::copy_from)
    }

    /// ローカルクロックとキャプチャ側クロックの差 (マイクロ秒) を返す。
    ///
    /// [AbsoluteCaptureTime::estimated_capture_clock_offset] がリモートの送信側と
    /// キャプチャ側の差を表すのに対し、こちらはローカルとキャプチャ側の差を表し、
    /// キャプチャ側のクロック = ローカルのクロック + この値 の関係になる。
    /// 値が無い場合は `None` を返す。
    pub fn local_capture_clock_offset(&self) -> Option<i64> {
        get_optional_scalar(|has, out_value| unsafe {
            ffi::webrtc_RtpPacketInfo_local_capture_clock_offset(self.raw.as_ptr(), has, out_value)
        })
    }
}

/// webrtc::RtpPacketInfos のラッパー。
///
/// フレームを組み立てた RTP パケットの [RtpPacketInfo] を保持する。
pub struct RtpPacketInfos {
    raw: NonNull<ffi::webrtc_RtpPacketInfos>,
}

unsafe impl Send for RtpPacketInfos {}

impl RtpPacketInfos {
    /// パケット情報の一覧から生成する。
    ///
    /// `entries` の内容をコピーして保持する。`entries` の所有権はこの関数へ移り、
    /// 関数の終了時に破棄される。
    pub fn new(entries: Vec<RtpPacketInfo>) -> Self {
        let vector = expect_non_null(
            unsafe { ffi::webrtc_RtpPacketInfo_vector_new(0) },
            "webrtc_RtpPacketInfo_vector_new",
        );
        for entry in &entries {
            unsafe { ffi::webrtc_RtpPacketInfo_vector_push_back(vector.as_ptr(), entry.as_ptr()) };
        }
        let raw = unsafe { ffi::webrtc_RtpPacketInfos_new(vector.as_ptr()) };
        // webrtc_RtpPacketInfos_new は entries の内容をコピーするため、作業用の vector
        // はこの時点で不要になる。
        unsafe { ffi::webrtc_RtpPacketInfo_vector_delete(vector.as_ptr()) };
        Self {
            raw: expect_non_null(raw, "webrtc_RtpPacketInfos_new"),
        }
    }

    /// 借用ハンドルを返す。
    pub fn as_ref(&self) -> RtpPacketInfosRef<'_> {
        RtpPacketInfosRef::from_raw(ConstNonNull::from(self.raw))
    }

    /// パケット情報の個数を返す。
    pub fn len(&self) -> usize {
        self.as_ref().len()
    }

    /// パケット情報が 1 個も無い場合は `true` を返す。
    pub fn is_empty(&self) -> bool {
        self.as_ref().is_empty()
    }

    /// `index` 番目のパケット情報を返す。
    ///
    /// 範囲外の `index` を指定した場合は `None` を返す。
    pub fn get(&self, index: usize) -> Option<RtpPacketInfoRef<'_>> {
        self.as_ref().get(index)
    }
}

impl Drop for RtpPacketInfos {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpPacketInfos_delete(self.raw.as_ptr()) };
    }
}

/// webrtc::RtpPacketInfos の借用ラッパー。
#[derive(Clone, Copy)]
pub struct RtpPacketInfosRef<'a> {
    raw: ConstNonNull<ffi::webrtc_RtpPacketInfos>,
    _marker: PhantomData<&'a ffi::webrtc_RtpPacketInfos>,
}

unsafe impl<'a> Send for RtpPacketInfosRef<'a> {}

impl<'a> RtpPacketInfosRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_RtpPacketInfos>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    /// パケット情報の個数を返す。
    pub fn len(&self) -> usize {
        let len = unsafe { ffi::webrtc_RtpPacketInfos_size(self.raw.as_ptr()) };
        len.max(0) as usize
    }

    /// パケット情報が 1 個も無い場合は `true` を返す。
    pub fn is_empty(&self) -> bool {
        unsafe { ffi::webrtc_RtpPacketInfos_empty(self.raw.as_ptr()) != 0 }
    }

    /// `index` 番目のパケット情報を返す。
    ///
    /// 範囲外の `index` を指定した場合は `None` を返す。
    pub fn get(&self, index: usize) -> Option<RtpPacketInfoRef<'a>> {
        if index >= self.len() {
            return None;
        }
        let raw = unsafe { ffi::webrtc_RtpPacketInfos_get(self.raw.as_ptr(), index as i32) };
        Some(RtpPacketInfoRef::from_raw(expect_non_null_const(
            raw,
            "webrtc_RtpPacketInfos_get",
        )))
    }

    /// FFI に渡す生ポインタを返す。
    ///
    /// 返したポインタは `self` の生存中のみ有効である。呼び出し側が解放しては
    /// ならない。
    pub fn as_ptr(&self) -> *const ffi::webrtc_RtpPacketInfos {
        self.raw.as_ptr()
    }
}

// 安全性: 所有ポインタは drop 時に解放されるだけで共有状態を持たない。
/// RtpTransceiverDirection のラッパー。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RtpTransceiverDirection {
    SendRecv,
    SendOnly,
    RecvOnly,
    Inactive,
    Stopped,
    Unknown(i32),
}

impl RtpTransceiverDirection {
    pub fn from_raw(value: i32) -> Self {
        unsafe {
            if value == ffi::webrtc_RtpTransceiverDirection_kSendRecv {
                RtpTransceiverDirection::SendRecv
            } else if value == ffi::webrtc_RtpTransceiverDirection_kSendOnly {
                RtpTransceiverDirection::SendOnly
            } else if value == ffi::webrtc_RtpTransceiverDirection_kRecvOnly {
                RtpTransceiverDirection::RecvOnly
            } else if value == ffi::webrtc_RtpTransceiverDirection_kInactive {
                RtpTransceiverDirection::Inactive
            } else if value == ffi::webrtc_RtpTransceiverDirection_kStopped {
                RtpTransceiverDirection::Stopped
            } else {
                RtpTransceiverDirection::Unknown(value)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            RtpTransceiverDirection::SendRecv => unsafe {
                ffi::webrtc_RtpTransceiverDirection_kSendRecv
            },
            RtpTransceiverDirection::SendOnly => unsafe {
                ffi::webrtc_RtpTransceiverDirection_kSendOnly
            },
            RtpTransceiverDirection::RecvOnly => unsafe {
                ffi::webrtc_RtpTransceiverDirection_kRecvOnly
            },
            RtpTransceiverDirection::Inactive => unsafe {
                ffi::webrtc_RtpTransceiverDirection_kInactive
            },
            RtpTransceiverDirection::Stopped => unsafe {
                ffi::webrtc_RtpTransceiverDirection_kStopped
            },
            RtpTransceiverDirection::Unknown(v) => v,
        }
    }
}

/// RtpTransceiverInit のラッパー。
pub struct RtpTransceiverInit {
    raw: NonNull<ffi::webrtc_RtpTransceiverInit>,
}

unsafe impl Send for RtpTransceiverInit {}

impl RtpTransceiverInit {
    pub fn new() -> Self {
        let raw = unsafe { ffi::webrtc_RtpTransceiverInit_new() };
        Self {
            raw: expect_non_null(raw, "webrtc_RtpTransceiverInit_new"),
        }
    }

    pub fn set_direction(&mut self, direction: RtpTransceiverDirection) {
        unsafe {
            ffi::webrtc_RtpTransceiverInit_set_direction(self.raw.as_ptr(), direction.to_raw());
        }
    }

    /// stream_ids の読み取り専用の借用を返す。
    pub fn stream_ids(&self) -> StringVectorRef<'_> {
        let raw = unsafe { ffi::webrtc_RtpTransceiverInit_get_stream_ids(self.raw.as_ptr()) };
        StringVectorRef::from_raw(expect_non_null_const(
            raw,
            "webrtc_RtpTransceiverInit_get_stream_ids",
        ))
    }

    /// stream_ids の書き換え用の借用を返す。
    pub fn stream_ids_mut(&mut self) -> StringVectorRefMut<'_> {
        let raw = unsafe { ffi::webrtc_RtpTransceiverInit_get_stream_ids(self.raw.as_ptr()) };
        let raw = expect_non_null(raw, "webrtc_RtpTransceiverInit_get_stream_ids");
        StringVectorRefMut::from_raw(raw)
    }

    pub fn set_send_encodings(&mut self, encodings: &RtpEncodingParametersVector) {
        unsafe {
            ffi::webrtc_RtpTransceiverInit_set_send_encodings(
                self.raw.as_ptr(),
                encodings.as_ptr(),
            );
        }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpTransceiverInit {
        self.raw.as_ptr()
    }
}

impl Default for RtpTransceiverInit {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for RtpTransceiverInit {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_RtpTransceiverInit_delete(self.raw.as_ptr()) };
    }
}

/// RtpTransceiverInterface のラッパー。
pub struct RtpTransceiver {
    raw_ref: ScopedRef<RtpTransceiverHandle>,
}

unsafe impl Send for RtpTransceiver {}

impl RtpTransceiver {
    pub(crate) fn from_scoped_ref(raw_ref: ScopedRef<RtpTransceiverHandle>) -> Self {
        Self { raw_ref }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpTransceiverInterface {
        self.raw_ref.as_ptr()
    }

    pub fn receiver(&self) -> RtpReceiver {
        let raw = unsafe { ffi::webrtc_RtpTransceiverInterface_receiver(self.raw_ref.as_ptr()) };
        let raw_ref = ScopedRef::<RtpReceiverHandle>::from_raw(expect_non_null(
            raw,
            "webrtc_RtpTransceiverInterface_receiver",
        ));
        RtpReceiver::from_scoped_ref(raw_ref)
    }

    pub fn set_codec_preferences(&mut self, codecs: &RtpCodecCapabilityVector) -> Result<()> {
        call_with_void_and_error(
            |out_error| unsafe {
                ffi::webrtc_RtpTransceiverInterface_SetCodecPreferences(
                    self.raw_ref.as_ptr(),
                    codecs.as_ptr(),
                    out_error,
                )
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )
    }
}

impl Clone for RtpTransceiver {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}

// 安全性: libwebrtc 側で参照カウント管理されたポインタのみを保持する。
/// webrtc::RtpReceiverInterface のラッパー。
pub struct RtpReceiver {
    raw_ref: ScopedRef<RtpReceiverHandle>,
}

unsafe impl Send for RtpReceiver {}

impl RtpReceiver {
    pub(crate) fn from_scoped_ref(raw_ref: ScopedRef<RtpReceiverHandle>) -> Self {
        Self { raw_ref }
    }

    pub fn track(&self) -> MediaStreamTrack {
        let raw = unsafe { ffi::webrtc_RtpReceiverInterface_track(self.raw_ref.as_ptr()) };
        let raw_ref = ScopedRef::<MediaStreamTrackHandle>::from_raw(expect_non_null(
            raw,
            "webrtc_RtpReceiverInterface_track",
        ));
        MediaStreamTrack::from_scoped_ref(raw_ref)
    }

    /// 受信器に関連付けられた Stream ID 群を返す。
    ///
    /// 呼び出し時点の複製を返すため、後の状態変化は反映されない。
    pub fn stream_ids(&self) -> StringVector {
        let raw = unsafe { ffi::webrtc_RtpReceiverInterface_stream_ids(self.raw_ref.as_ptr()) };
        StringVector::from_raw(expect_non_null(
            raw,
            "webrtc_RtpReceiverInterface_stream_ids",
        ))
    }

    /// フレーム変換を設定する。
    ///
    /// 設定後は受信したエンコード済みフレームが `frame_transformer` で変換され、
    /// デコーダーへ渡される。
    pub fn set_frame_transformer(&mut self, frame_transformer: FrameTransformer) {
        unsafe {
            ffi::webrtc_RtpReceiverInterface_SetFrameTransformer(
                self.raw_ref.as_ptr(),
                frame_transformer.as_refcounted_ptr(),
            )
        };
    }
}

impl Clone for RtpReceiver {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}

// 安全性: libwebrtc 側で参照カウント管理されたポインタのみを保持する。
/// webrtc::RtpSenderInterface のラッパー。
pub struct RtpSender {
    raw_ref: ScopedRef<RtpSenderHandle>,
}

unsafe impl Send for RtpSender {}

impl RtpSender {
    pub(crate) fn from_scoped_ref(raw_ref: ScopedRef<RtpSenderHandle>) -> Self {
        Self { raw_ref }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_RtpSenderInterface {
        self.raw_ref.as_ptr()
    }

    pub fn as_refcounted_ptr(&self) -> *mut ffi::webrtc_RtpSenderInterface_refcounted {
        self.raw_ref.as_refcounted_ptr()
    }

    pub fn get_parameters(&self) -> RtpParameters {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_RtpSenderInterface_GetParameters(self.as_ptr()) },
            "webrtc_RtpSenderInterface_GetParameters",
        );
        RtpParameters::from_raw(raw)
    }

    pub fn set_track(&mut self, track: Option<&MediaStreamTrack>) -> bool {
        let track_ptr = match track {
            Some(t) => t.raw_ref.as_ptr(),
            None => std::ptr::null_mut(),
        };
        unsafe { ffi::webrtc_RtpSenderInterface_SetTrack(self.as_ptr(), track_ptr) != 0 }
    }

    pub fn set_parameters(&mut self, parameters: &RtpParameters) -> Result<()> {
        call_with_void_and_error(
            |out_error| unsafe {
                ffi::webrtc_RtpSenderInterface_SetParameters(
                    self.as_ptr(),
                    parameters.as_ptr(),
                    out_error,
                )
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )
    }

    /// フレーム変換を設定する。
    ///
    /// 設定後はエンコード済みフレームが `frame_transformer` で変換されてから
    /// パケタイザーへ渡される。
    pub fn set_frame_transformer(&mut self, frame_transformer: FrameTransformer) {
        unsafe {
            ffi::webrtc_RtpSenderInterface_SetFrameTransformer(
                self.as_ptr(),
                frame_transformer.as_refcounted_ptr(),
            )
        };
    }
}

impl Clone for RtpSender {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}

/// トラックの生死。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaStreamTrackState {
    Live,
    Ended,
    Unknown(i32),
}

impl MediaStreamTrackState {
    pub fn from_raw(value: i32) -> Self {
        unsafe {
            if value == ffi::webrtc_MediaStreamTrackInterface_TrackState_kLive {
                MediaStreamTrackState::Live
            } else if value == ffi::webrtc_MediaStreamTrackInterface_TrackState_kEnded {
                MediaStreamTrackState::Ended
            } else {
                MediaStreamTrackState::Unknown(value)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        unsafe {
            match self {
                MediaStreamTrackState::Live => {
                    ffi::webrtc_MediaStreamTrackInterface_TrackState_kLive
                }
                MediaStreamTrackState::Ended => {
                    ffi::webrtc_MediaStreamTrackInterface_TrackState_kEnded
                }
                MediaStreamTrackState::Unknown(value) => value,
            }
        }
    }
}

// 安全性: libwebrtc 側で参照カウント管理されたポインタのみを保持する。
/// webrtc::MediaStreamTrackInterface のラッパー。
pub struct MediaStreamTrack {
    raw_ref: ScopedRef<MediaStreamTrackHandle>,
}

unsafe impl Send for MediaStreamTrack {}

impl MediaStreamTrack {
    pub(crate) fn from_scoped_ref(raw_ref: ScopedRef<MediaStreamTrackHandle>) -> Self {
        Self { raw_ref }
    }

    pub fn as_refcounted_ptr(&self) -> *mut ffi::webrtc_MediaStreamTrackInterface_refcounted {
        self.raw_ref.as_refcounted_ptr()
    }

    pub fn kind(&self) -> Result<String> {
        let raw = self.raw_ref.as_ptr();
        let ptr = unsafe { ffi::webrtc_MediaStreamTrackInterface_kind(raw) };
        let kind = CxxString::from_unique(expect_non_null(
            ptr,
            "webrtc_MediaStreamTrackInterface_kind",
        ));
        kind.to_string()
    }

    pub fn id(&self) -> Result<String> {
        let raw = self.raw_ref.as_ptr();
        let ptr = unsafe { ffi::webrtc_MediaStreamTrackInterface_id(raw) };
        let id =
            CxxString::from_unique(expect_non_null(ptr, "webrtc_MediaStreamTrackInterface_id"));
        id.to_string()
    }

    /// トラックが有効かどうかを返す。
    /// 無効なトラックは音声なら無音、映像なら黒フレームを生成する。
    pub fn enabled(&self) -> bool {
        let raw = self.raw_ref.as_ptr();
        unsafe { ffi::webrtc_MediaStreamTrackInterface_enabled(raw) != 0 }
    }

    /// トラックの有効/無効を設定する。
    /// 設定が成功した場合は true を返す。
    pub fn set_enabled(&self, enable: bool) -> bool {
        let raw = self.raw_ref.as_ptr();
        unsafe {
            ffi::webrtc_MediaStreamTrackInterface_set_enabled(raw, if enable { 1 } else { 0 }) != 0
        }
    }

    /// トラックの生死を返す。
    ///
    /// 一度 `Ended` になったトラックが再び `Live` になることはない。
    pub fn state(&self) -> MediaStreamTrackState {
        let raw = self.raw_ref.as_ptr();
        let state = unsafe { ffi::webrtc_MediaStreamTrackInterface_state(raw) };
        MediaStreamTrackState::from_raw(state)
    }

    pub fn cast_to_video_track(&self) -> VideoTrack {
        let raw_ref = unsafe {
            ffi::webrtc_MediaStreamTrackInterface_refcounted_cast_to_webrtc_VideoTrackInterface(
                self.raw_ref.as_refcounted_ptr(),
            )
        };
        assert!(!raw_ref.is_null());
        let raw_ref = ScopedRef::<VideoTrackHandle>::from_raw(NonNull::new(raw_ref).unwrap());
        VideoTrack::from_scoped_ref(raw_ref)
    }

    pub fn cast_to_audio_track(&self) -> AudioTrack {
        let raw_ref = unsafe {
            ffi::webrtc_MediaStreamTrackInterface_refcounted_cast_to_webrtc_AudioTrackInterface(
                self.raw_ref.as_refcounted_ptr(),
            )
        };
        let raw_ref = expect_non_null(
            raw_ref,
            "webrtc_MediaStreamTrackInterface_refcounted_cast_to_webrtc_AudioTrackInterface",
        );
        let raw_ref = ScopedRef::<AudioTrackHandle>::from_raw(raw_ref);
        AudioTrack::from_scoped_ref(raw_ref)
    }
}

impl Clone for MediaStreamTrack {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}
