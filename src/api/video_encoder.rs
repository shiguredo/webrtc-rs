use super::video_codec_common::{
    EncodedImageRef, SdpVideoFormat, SdpVideoFormatRef, VideoCodecRef, VideoCodecStatus,
    VideoCodecType, VideoFrameBufferKind, VideoFrameRef, VideoFrameTypeVectorRef,
};
use super::video_codec_specifics::H264PacketizationMode;
use crate::const_non_null::ConstNonNull;
use crate::helper::handler::{HandlerState, create_with_handler, destroy_handler};
use crate::helper::non_null::{expect_non_null, expect_non_null_const};
use crate::helper::optional::{
    get_optional_bool, get_optional_object, get_optional_scalar, set_optional_bool,
    set_optional_object, set_optional_scalar,
};
use crate::{CxxString, EnvironmentRef, Result, ffi};
use std::marker::PhantomData;
use std::os::raw::c_void;
use std::ptr::NonNull;

#[derive(Clone, Copy)]
pub struct VideoEncoderFramerateFractionInlinedVectorRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_EncoderInfo>,
}

unsafe impl<'a> Send for VideoEncoderFramerateFractionInlinedVectorRef<'a> {}

impl<'a> VideoEncoderFramerateFractionInlinedVectorRef<'a> {
    pub(crate) fn from_raw(
        raw: ConstNonNull<ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn len(&self) -> usize {
        let len = unsafe {
            ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector_size(self.raw.as_ptr())
        };
        len.max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Option<u8> {
        if index >= self.len() {
            return None;
        }
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector_get_const(
                self.raw.as_ptr(),
                index as i32,
            )
        };
        if raw.is_null() {
            return None;
        }
        let value = unsafe { ffi::webrtc_VideoEncoder_FramerateFraction_value(raw) };
        Some(value.clamp(0, u8::MAX as i32) as u8)
    }
}

/// webrtc_VideoEncoder_FramerateFraction_inlined_vector の可変借用ラッパー。
pub struct VideoEncoderFramerateFractionInlinedVectorRefMut<'a> {
    raw: NonNull<ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector>,
    _marker: PhantomData<&'a mut ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector>,
    cref: VideoEncoderFramerateFractionInlinedVectorRef<'a>,
}

unsafe impl<'a> Send for VideoEncoderFramerateFractionInlinedVectorRefMut<'a> {}

impl<'a> VideoEncoderFramerateFractionInlinedVectorRefMut<'a> {
    pub(crate) fn from_raw(
        raw: NonNull<ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: VideoEncoderFramerateFractionInlinedVectorRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector {
        self.raw.as_ptr()
    }

    pub fn push(&mut self, value: u8) {
        unsafe {
            ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector_push_back_value(
                self.raw.as_ptr(),
                value as i32,
            )
        };
    }

    pub fn set(&mut self, index: usize, value: u8) -> bool {
        if index >= self.len() {
            return false;
        }
        unsafe {
            ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector_set_value(
                self.raw.as_ptr(),
                index as i32,
                value as i32,
            )
        };
        true
    }

    pub fn resize(&mut self, len: usize) {
        unsafe {
            ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector_resize(self.raw.as_ptr(), len)
        };
    }

    pub fn clear(&mut self) {
        unsafe {
            ffi::webrtc_VideoEncoder_FramerateFraction_inlined_vector_clear(self.raw.as_ptr())
        };
    }
    pub fn as_ref(&self) -> VideoEncoderFramerateFractionInlinedVectorRef<'_> {
        self.cref
    }

    pub fn len(&self) -> usize {
        self.cref.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cref.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<u8> {
        self.cref.get(index)
    }
}

#[derive(Clone, Copy)]
pub struct VideoFrameBufferKindInlinedVectorRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoFrameBuffer_Type_inlined_vector>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_EncoderInfo>,
}

unsafe impl<'a> Send for VideoFrameBufferKindInlinedVectorRef<'a> {}

impl<'a> VideoFrameBufferKindInlinedVectorRef<'a> {
    pub(crate) fn from_raw(
        raw: ConstNonNull<ffi::webrtc_VideoFrameBuffer_Type_inlined_vector>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn len(&self) -> usize {
        let len =
            unsafe { ffi::webrtc_VideoFrameBuffer_Type_inlined_vector_size(self.raw.as_ptr()) };
        len.max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Option<VideoFrameBufferKind> {
        if index >= self.len() {
            return None;
        }
        let raw = unsafe {
            ffi::webrtc_VideoFrameBuffer_Type_inlined_vector_get_const(
                self.raw.as_ptr(),
                index as i32,
            )
        };
        if raw.is_null() {
            return None;
        }
        let value = unsafe { ffi::webrtc_VideoFrameBuffer_Type_value(raw) };
        Some(VideoFrameBufferKind::from_raw(value))
    }
}

/// webrtc_VideoFrameBuffer_Type_inlined_vector の可変借用ラッパー。
pub struct VideoFrameBufferKindInlinedVectorRefMut<'a> {
    raw: NonNull<ffi::webrtc_VideoFrameBuffer_Type_inlined_vector>,
    _marker: PhantomData<&'a mut ffi::webrtc_VideoFrameBuffer_Type_inlined_vector>,
    cref: VideoFrameBufferKindInlinedVectorRef<'a>,
}

unsafe impl<'a> Send for VideoFrameBufferKindInlinedVectorRefMut<'a> {}

impl<'a> VideoFrameBufferKindInlinedVectorRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_VideoFrameBuffer_Type_inlined_vector>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: VideoFrameBufferKindInlinedVectorRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_VideoFrameBuffer_Type_inlined_vector {
        self.raw.as_ptr()
    }

    pub fn push(&mut self, value: VideoFrameBufferKind) {
        unsafe {
            ffi::webrtc_VideoFrameBuffer_Type_inlined_vector_push_back_value(
                self.raw.as_ptr(),
                value.to_raw(),
            )
        };
    }

    pub fn set(&mut self, index: usize, value: VideoFrameBufferKind) -> bool {
        if index >= self.len() {
            return false;
        }
        unsafe {
            ffi::webrtc_VideoFrameBuffer_Type_inlined_vector_set_value(
                self.raw.as_ptr(),
                index as i32,
                value.to_raw(),
            )
        };
        true
    }

    pub fn resize(&mut self, len: usize) {
        unsafe { ffi::webrtc_VideoFrameBuffer_Type_inlined_vector_resize(self.raw.as_ptr(), len) };
    }

    pub fn clear(&mut self) {
        unsafe { ffi::webrtc_VideoFrameBuffer_Type_inlined_vector_clear(self.raw.as_ptr()) };
    }
    pub fn as_ref(&self) -> VideoFrameBufferKindInlinedVectorRef<'_> {
        self.cref
    }

    pub fn len(&self) -> usize {
        self.cref.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cref.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<VideoFrameBufferKind> {
        self.cref.get(index)
    }
}

#[derive(Clone, Copy)]
pub struct VideoEncoderQpThresholdsRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_QpThresholds>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_QpThresholds>,
}

unsafe impl<'a> Send for VideoEncoderQpThresholdsRef<'a> {}

impl<'a> VideoEncoderQpThresholdsRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_VideoEncoder_QpThresholds>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn low(&self) -> i32 {
        unsafe { ffi::webrtc_VideoEncoder_QpThresholds_get_low(self.raw.as_ptr()) }
    }

    pub fn high(&self) -> i32 {
        unsafe { ffi::webrtc_VideoEncoder_QpThresholds_get_high(self.raw.as_ptr()) }
    }
}

/// webrtc_VideoEncoder_QpThresholds の可変借用ラッパー。
pub struct VideoEncoderQpThresholdsRefMut<'a> {
    raw: NonNull<ffi::webrtc_VideoEncoder_QpThresholds>,
    _marker: PhantomData<&'a mut ffi::webrtc_VideoEncoder_QpThresholds>,
    cref: VideoEncoderQpThresholdsRef<'a>,
}

unsafe impl<'a> Send for VideoEncoderQpThresholdsRefMut<'a> {}

impl<'a> VideoEncoderQpThresholdsRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_VideoEncoder_QpThresholds>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: VideoEncoderQpThresholdsRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_QpThresholds {
        self.raw.as_ptr()
    }

    pub fn set_low(&mut self, value: i32) {
        unsafe { ffi::webrtc_VideoEncoder_QpThresholds_set_low(self.raw.as_ptr(), value) };
    }

    pub fn set_high(&mut self, value: i32) {
        unsafe { ffi::webrtc_VideoEncoder_QpThresholds_set_high(self.raw.as_ptr(), value) };
    }
    pub fn as_ref(&self) -> VideoEncoderQpThresholdsRef<'_> {
        self.cref
    }

    pub fn low(&self) -> i32 {
        self.cref.low()
    }

    pub fn high(&self) -> i32 {
        self.cref.high()
    }
}

pub struct VideoEncoderQpThresholds {
    raw: NonNull<ffi::webrtc_VideoEncoder_QpThresholds>,
}

unsafe impl Send for VideoEncoderQpThresholds {}

impl VideoEncoderQpThresholds {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_VideoEncoder_QpThresholds_new() },
            "webrtc_VideoEncoder_QpThresholds_new",
        );
        Self { raw }
    }

    pub fn low(&self) -> i32 {
        self.as_ref().low()
    }

    pub fn set_low(&mut self, value: i32) {
        self.as_mut().set_low(value);
    }

    pub fn high(&self) -> i32 {
        self.as_ref().high()
    }

    pub fn set_high(&mut self, value: i32) {
        self.as_mut().set_high(value);
    }

    pub fn as_ref(&self) -> VideoEncoderQpThresholdsRef<'_> {
        VideoEncoderQpThresholdsRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> VideoEncoderQpThresholdsRefMut<'_> {
        VideoEncoderQpThresholdsRefMut::from_raw(self.raw)
    }

    pub(crate) fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_QpThresholds {
        self.raw.as_ptr()
    }
}

impl Default for VideoEncoderQpThresholds {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for VideoEncoderQpThresholds {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoEncoder_QpThresholds_delete(self.raw.as_ptr()) };
    }
}

#[derive(Clone, Copy)]
pub struct VideoEncoderScalingSettingsRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_ScalingSettings>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_ScalingSettings>,
}

unsafe impl<'a> Send for VideoEncoderScalingSettingsRef<'a> {}

impl<'a> VideoEncoderScalingSettingsRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_VideoEncoder_ScalingSettings>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn thresholds(&self) -> Option<VideoEncoderQpThresholds> {
        get_optional_object(
            VideoEncoderQpThresholds::new(),
            |thresholds| thresholds.as_ptr(),
            |has, thresholds| unsafe {
                ffi::webrtc_VideoEncoder_ScalingSettings_get_thresholds(
                    self.raw.as_ptr(),
                    has,
                    thresholds,
                )
            },
        )
    }

    pub fn min_pixels_per_frame(&self) -> i32 {
        unsafe {
            ffi::webrtc_VideoEncoder_ScalingSettings_get_min_pixels_per_frame(self.raw.as_ptr())
        }
    }
}

/// webrtc_VideoEncoder_ScalingSettings の可変借用ラッパー。
pub struct VideoEncoderScalingSettingsRefMut<'a> {
    raw: NonNull<ffi::webrtc_VideoEncoder_ScalingSettings>,
    _marker: PhantomData<&'a mut ffi::webrtc_VideoEncoder_ScalingSettings>,
    cref: VideoEncoderScalingSettingsRef<'a>,
}

unsafe impl<'a> Send for VideoEncoderScalingSettingsRefMut<'a> {}

impl<'a> VideoEncoderScalingSettingsRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_VideoEncoder_ScalingSettings>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: VideoEncoderScalingSettingsRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_ScalingSettings {
        self.raw.as_ptr()
    }

    pub fn set_thresholds(&mut self, value: Option<&VideoEncoderQpThresholds>) {
        set_optional_object(
            value,
            |thresholds| thresholds.as_ptr(),
            |has, thresholds| unsafe {
                ffi::webrtc_VideoEncoder_ScalingSettings_set_thresholds(
                    self.raw.as_ptr(),
                    has,
                    thresholds,
                )
            },
        );
    }

    pub fn set_min_pixels_per_frame(&mut self, value: i32) {
        unsafe {
            ffi::webrtc_VideoEncoder_ScalingSettings_set_min_pixels_per_frame(
                self.raw.as_ptr(),
                value,
            )
        };
    }
    pub fn as_ref(&self) -> VideoEncoderScalingSettingsRef<'_> {
        self.cref
    }

    pub fn thresholds(&self) -> Option<VideoEncoderQpThresholds> {
        self.cref.thresholds()
    }

    pub fn min_pixels_per_frame(&self) -> i32 {
        self.cref.min_pixels_per_frame()
    }
}

pub struct VideoEncoderScalingSettings {
    raw: NonNull<ffi::webrtc_VideoEncoder_ScalingSettings>,
}

unsafe impl Send for VideoEncoderScalingSettings {}

impl VideoEncoderScalingSettings {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_VideoEncoder_ScalingSettings_new() },
            "webrtc_VideoEncoder_ScalingSettings_new",
        );
        Self { raw }
    }

    pub fn thresholds(&self) -> Option<VideoEncoderQpThresholds> {
        self.as_ref().thresholds()
    }

    pub fn set_thresholds(&mut self, value: Option<&VideoEncoderQpThresholds>) {
        self.as_mut().set_thresholds(value);
    }

    pub fn min_pixels_per_frame(&self) -> i32 {
        self.as_ref().min_pixels_per_frame()
    }

    pub fn set_min_pixels_per_frame(&mut self, value: i32) {
        self.as_mut().set_min_pixels_per_frame(value);
    }

    pub fn as_ref(&self) -> VideoEncoderScalingSettingsRef<'_> {
        VideoEncoderScalingSettingsRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> VideoEncoderScalingSettingsRefMut<'_> {
        VideoEncoderScalingSettingsRefMut::from_raw(self.raw)
    }

    pub(crate) fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_ScalingSettings {
        self.raw.as_ptr()
    }
}

impl Default for VideoEncoderScalingSettings {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for VideoEncoderScalingSettings {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoEncoder_ScalingSettings_delete(self.raw.as_ptr()) };
    }
}

#[derive(Clone, Copy)]
pub struct VideoEncoderResolutionBitrateLimitsRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_ResolutionBitrateLimits>,
}

unsafe impl<'a> Send for VideoEncoderResolutionBitrateLimitsRef<'a> {}

impl<'a> VideoEncoderResolutionBitrateLimitsRef<'a> {
    pub(crate) fn from_raw(
        raw: ConstNonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn frame_size_pixels(&self) -> i32 {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_get_frame_size_pixels(
                self.raw.as_ptr(),
            )
        }
    }

    pub fn min_start_bitrate_bps(&self) -> i32 {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_get_min_start_bitrate_bps(
                self.raw.as_ptr(),
            )
        }
    }

    pub fn min_bitrate_bps(&self) -> i32 {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_get_min_bitrate_bps(self.raw.as_ptr())
        }
    }

    pub fn max_bitrate_bps(&self) -> i32 {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_get_max_bitrate_bps(self.raw.as_ptr())
        }
    }
}

/// webrtc_VideoEncoder_ResolutionBitrateLimits の可変借用ラッパー。
pub struct VideoEncoderResolutionBitrateLimitsRefMut<'a> {
    raw: NonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits>,
    _marker: PhantomData<&'a mut ffi::webrtc_VideoEncoder_ResolutionBitrateLimits>,
    cref: VideoEncoderResolutionBitrateLimitsRef<'a>,
}

unsafe impl<'a> Send for VideoEncoderResolutionBitrateLimitsRefMut<'a> {}

impl<'a> VideoEncoderResolutionBitrateLimitsRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: VideoEncoderResolutionBitrateLimitsRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_ResolutionBitrateLimits {
        self.raw.as_ptr()
    }

    pub fn set_frame_size_pixels(&mut self, value: i32) {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_set_frame_size_pixels(
                self.raw.as_ptr(),
                value,
            )
        };
    }

    pub fn set_min_start_bitrate_bps(&mut self, value: i32) {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_set_min_start_bitrate_bps(
                self.raw.as_ptr(),
                value,
            )
        };
    }

    pub fn set_min_bitrate_bps(&mut self, value: i32) {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_set_min_bitrate_bps(
                self.raw.as_ptr(),
                value,
            )
        };
    }

    pub fn set_max_bitrate_bps(&mut self, value: i32) {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_set_max_bitrate_bps(
                self.raw.as_ptr(),
                value,
            )
        };
    }
    pub fn as_ref(&self) -> VideoEncoderResolutionBitrateLimitsRef<'_> {
        self.cref
    }

    pub fn frame_size_pixels(&self) -> i32 {
        self.cref.frame_size_pixels()
    }

    pub fn min_start_bitrate_bps(&self) -> i32 {
        self.cref.min_start_bitrate_bps()
    }

    pub fn min_bitrate_bps(&self) -> i32 {
        self.cref.min_bitrate_bps()
    }

    pub fn max_bitrate_bps(&self) -> i32 {
        self.cref.max_bitrate_bps()
    }
}

pub struct VideoEncoderResolutionBitrateLimits {
    raw: NonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits>,
}

unsafe impl Send for VideoEncoderResolutionBitrateLimits {}

impl VideoEncoderResolutionBitrateLimits {
    pub fn new(
        frame_size_pixels: i32,
        min_start_bitrate_bps: i32,
        min_bitrate_bps: i32,
        max_bitrate_bps: i32,
    ) -> Self {
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_new(
                frame_size_pixels,
                min_start_bitrate_bps,
                min_bitrate_bps,
                max_bitrate_bps,
            )
        };
        let raw = expect_non_null(raw, "webrtc_VideoEncoder_ResolutionBitrateLimits_new");
        Self { raw }
    }

    pub fn frame_size_pixels(&self) -> i32 {
        self.as_ref().frame_size_pixels()
    }

    pub fn set_frame_size_pixels(&mut self, value: i32) {
        self.as_mut().set_frame_size_pixels(value);
    }

    pub fn min_start_bitrate_bps(&self) -> i32 {
        self.as_ref().min_start_bitrate_bps()
    }

    pub fn set_min_start_bitrate_bps(&mut self, value: i32) {
        self.as_mut().set_min_start_bitrate_bps(value);
    }

    pub fn min_bitrate_bps(&self) -> i32 {
        self.as_ref().min_bitrate_bps()
    }

    pub fn set_min_bitrate_bps(&mut self, value: i32) {
        self.as_mut().set_min_bitrate_bps(value);
    }

    pub fn max_bitrate_bps(&self) -> i32 {
        self.as_ref().max_bitrate_bps()
    }

    pub fn set_max_bitrate_bps(&mut self, value: i32) {
        self.as_mut().set_max_bitrate_bps(value);
    }

    pub fn as_ref(&self) -> VideoEncoderResolutionBitrateLimitsRef<'_> {
        VideoEncoderResolutionBitrateLimitsRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> VideoEncoderResolutionBitrateLimitsRefMut<'_> {
        VideoEncoderResolutionBitrateLimitsRefMut::from_raw(self.raw)
    }

    pub(crate) fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_ResolutionBitrateLimits {
        self.raw.as_ptr()
    }
}

impl Drop for VideoEncoderResolutionBitrateLimits {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_delete(self.raw.as_ptr()) };
    }
}

#[derive(Clone, Copy)]
pub struct VideoEncoderResolutionBitrateLimitsVectorRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_EncoderInfo>,
}

unsafe impl<'a> Send for VideoEncoderResolutionBitrateLimitsVectorRef<'a> {}

impl<'a> VideoEncoderResolutionBitrateLimitsVectorRef<'a> {
    pub(crate) fn from_raw(
        raw: ConstNonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn len(&self) -> usize {
        let len = unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector_size(self.raw.as_ptr())
        };
        len.max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Option<VideoEncoderResolutionBitrateLimitsRef<'_>> {
        if index >= self.len() {
            return None;
        }
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector_get_const(
                self.raw.as_ptr(),
                index as i32,
            )
        };
        let raw = ConstNonNull::new(raw)?;
        Some(VideoEncoderResolutionBitrateLimitsRef::from_raw(raw))
    }
}

/// webrtc_VideoEncoder_ResolutionBitrateLimits_vector の可変借用ラッパー。
pub struct VideoEncoderResolutionBitrateLimitsVectorRefMut<'a> {
    raw: NonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector>,
    _marker: PhantomData<&'a mut ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector>,
    cref: VideoEncoderResolutionBitrateLimitsVectorRef<'a>,
}

unsafe impl<'a> Send for VideoEncoderResolutionBitrateLimitsVectorRefMut<'a> {}

impl<'a> VideoEncoderResolutionBitrateLimitsVectorRefMut<'a> {
    pub(crate) fn from_raw(
        raw: NonNull<ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: VideoEncoderResolutionBitrateLimitsVectorRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector {
        self.raw.as_ptr()
    }

    pub fn set(&mut self, index: usize, value: &VideoEncoderResolutionBitrateLimits) -> bool {
        if index >= self.len() {
            return false;
        }
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector_set(
                self.raw.as_ptr(),
                index as i32,
                value.as_ptr(),
            )
        };
        true
    }

    pub fn push(&mut self, value: &VideoEncoderResolutionBitrateLimits) {
        unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector_push_back(
                self.raw.as_ptr(),
                value.as_ptr(),
            )
        };
    }

    pub fn clear(&mut self) {
        unsafe { ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector_clear(self.raw.as_ptr()) };
    }
    pub fn as_ref(&self) -> VideoEncoderResolutionBitrateLimitsVectorRef<'_> {
        self.cref
    }

    pub fn len(&self) -> usize {
        self.cref.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cref.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<VideoEncoderResolutionBitrateLimitsRef<'_>> {
        self.cref.get(index)
    }

    /// index の要素を書き換えるための可変ハンドルを返す。
    /// 範囲外の index では `None` を返す。
    pub fn get_mut(
        &mut self,
        index: usize,
    ) -> Option<VideoEncoderResolutionBitrateLimitsRefMut<'_>> {
        if index >= self.len() {
            return None;
        }
        // 書き換え用のハンドルを返すため、可変参照を返す非 const 版の get を使う。
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_ResolutionBitrateLimits_vector_get(
                self.raw.as_ptr(),
                index as i32,
            )
        };
        let raw = NonNull::new(raw)?;
        Some(VideoEncoderResolutionBitrateLimitsRefMut::from_raw(raw))
    }
}

#[derive(Clone, Copy)]
pub struct VideoEncoderResolutionRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_Resolution>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_Resolution>,
}

unsafe impl<'a> Send for VideoEncoderResolutionRef<'a> {}

impl<'a> VideoEncoderResolutionRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_VideoEncoder_Resolution>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn width(&self) -> i32 {
        unsafe { ffi::webrtc_VideoEncoder_Resolution_get_width(self.raw.as_ptr()) }
    }

    pub fn height(&self) -> i32 {
        unsafe { ffi::webrtc_VideoEncoder_Resolution_get_height(self.raw.as_ptr()) }
    }
}

/// webrtc_VideoEncoder_Resolution の可変借用ラッパー。
pub struct VideoEncoderResolutionRefMut<'a> {
    raw: NonNull<ffi::webrtc_VideoEncoder_Resolution>,
    _marker: PhantomData<&'a mut ffi::webrtc_VideoEncoder_Resolution>,
    cref: VideoEncoderResolutionRef<'a>,
}

unsafe impl<'a> Send for VideoEncoderResolutionRefMut<'a> {}

impl<'a> VideoEncoderResolutionRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_VideoEncoder_Resolution>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: VideoEncoderResolutionRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_Resolution {
        self.raw.as_ptr()
    }

    pub fn set_width(&mut self, value: i32) {
        unsafe { ffi::webrtc_VideoEncoder_Resolution_set_width(self.raw.as_ptr(), value) };
    }

    pub fn set_height(&mut self, value: i32) {
        unsafe { ffi::webrtc_VideoEncoder_Resolution_set_height(self.raw.as_ptr(), value) };
    }
    pub fn as_ref(&self) -> VideoEncoderResolutionRef<'_> {
        self.cref
    }

    pub fn width(&self) -> i32 {
        self.cref.width()
    }

    pub fn height(&self) -> i32 {
        self.cref.height()
    }
}

pub struct VideoEncoderResolution {
    raw: NonNull<ffi::webrtc_VideoEncoder_Resolution>,
}

unsafe impl Send for VideoEncoderResolution {}

impl VideoEncoderResolution {
    pub fn new(width: i32, height: i32) -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_VideoEncoder_Resolution_new(width, height) },
            "webrtc_VideoEncoder_Resolution_new",
        );
        Self { raw }
    }

    pub fn width(&self) -> i32 {
        self.as_ref().width()
    }

    pub fn set_width(&mut self, value: i32) {
        self.as_mut().set_width(value);
    }

    pub fn height(&self) -> i32 {
        self.as_ref().height()
    }

    pub fn set_height(&mut self, value: i32) {
        self.as_mut().set_height(value);
    }

    pub fn as_ref(&self) -> VideoEncoderResolutionRef<'_> {
        VideoEncoderResolutionRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> VideoEncoderResolutionRefMut<'_> {
        VideoEncoderResolutionRefMut::from_raw(self.raw)
    }

    pub(crate) fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_Resolution {
        self.raw.as_ptr()
    }
}

impl Default for VideoEncoderResolution {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

impl Drop for VideoEncoderResolution {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoEncoder_Resolution_delete(self.raw.as_ptr()) };
    }
}

pub struct VideoEncoderEncoderInfo {
    raw_unique: NonNull<ffi::webrtc_VideoEncoder_EncoderInfo_unique>,
}

unsafe impl Send for VideoEncoderEncoderInfo {}

impl VideoEncoderEncoderInfo {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_VideoEncoder_EncoderInfo_new() },
            "webrtc_VideoEncoder_EncoderInfo_new",
        );
        Self { raw_unique: raw }
    }

    pub fn max_framerate_fraction() -> u8 {
        unsafe { ffi::webrtc_VideoEncoder_EncoderInfo_MaxFramerateFraction.clamp(0, 255) as u8 }
    }

    pub fn implementation_name(&self) -> Result<String> {
        let raw =
            unsafe { ffi::webrtc_VideoEncoder_EncoderInfo_get_implementation_name(self.as_ptr()) };
        let raw = expect_non_null(
            raw,
            "webrtc_VideoEncoder_EncoderInfo_get_implementation_name",
        );
        CxxString::from_unique(raw).to_string()
    }

    pub fn set_implementation_name(&mut self, name: &str) {
        let name = CxxString::from_str(name);
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_implementation_name(
                self.as_ptr(),
                name.as_ptr(),
            );
        }
    }

    pub fn scaling_settings(&self) -> VideoEncoderScalingSettingsRef<'_> {
        let raw =
            unsafe { ffi::webrtc_VideoEncoder_EncoderInfo_get_scaling_settings(self.as_ptr()) };
        let raw = expect_non_null(raw, "webrtc_VideoEncoder_EncoderInfo_get_scaling_settings");
        VideoEncoderScalingSettingsRef::from_raw(ConstNonNull::from(raw))
    }

    pub fn set_scaling_settings(&mut self, value: &VideoEncoderScalingSettings) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_scaling_settings(self.as_ptr(), value.as_ptr())
        };
    }

    pub fn requested_resolution_alignment(&self) -> u32 {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_requested_resolution_alignment(self.as_ptr())
        }
    }

    pub fn set_requested_resolution_alignment(&mut self, value: u32) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_requested_resolution_alignment(
                self.as_ptr(),
                value,
            );
        }
    }

    pub fn apply_alignment_to_all_simulcast_layers(&self) -> bool {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_apply_alignment_to_all_simulcast_layers(
                self.as_ptr(),
            ) != 0
        }
    }

    pub fn set_apply_alignment_to_all_simulcast_layers(&mut self, value: bool) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_apply_alignment_to_all_simulcast_layers(
                self.as_ptr(),
                if value { 1 } else { 0 },
            )
        };
    }

    pub fn supports_native_handle(&self) -> bool {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_supports_native_handle(self.as_ptr()) != 0
        }
    }

    pub fn set_supports_native_handle(&mut self, value: bool) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_supports_native_handle(
                self.as_ptr(),
                if value { 1 } else { 0 },
            )
        };
    }

    pub fn has_trusted_rate_controller(&self) -> bool {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_has_trusted_rate_controller(self.as_ptr()) != 0
        }
    }

    pub fn set_has_trusted_rate_controller(&mut self, value: bool) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_has_trusted_rate_controller(
                self.as_ptr(),
                if value { 1 } else { 0 },
            )
        };
    }

    pub fn is_hardware_accelerated(&self) -> bool {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_is_hardware_accelerated(self.as_ptr()) != 0
        }
    }

    pub fn set_is_hardware_accelerated(&mut self, value: bool) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_is_hardware_accelerated(
                self.as_ptr(),
                if value { 1 } else { 0 },
            );
        }
    }

    /// fps_allocation の読み取り専用の借用を返す。
    pub fn fps_allocation(
        &self,
        spatial_index: usize,
    ) -> Option<VideoEncoderFramerateFractionInlinedVectorRef<'_>> {
        if spatial_index >= crate::constants::max_spatial_layers() {
            return None;
        }
        let spatial_index = i32::try_from(spatial_index).ok()?;
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_fps_allocation(self.as_ptr(), spatial_index)
        };
        let raw = ConstNonNull::new(raw)?;
        Some(VideoEncoderFramerateFractionInlinedVectorRef::from_raw(raw))
    }

    /// fps_allocation の書き換え用の借用を返す。
    pub fn fps_allocation_mut(
        &mut self,
        spatial_index: usize,
    ) -> Option<VideoEncoderFramerateFractionInlinedVectorRefMut<'_>> {
        if spatial_index >= crate::constants::max_spatial_layers() {
            return None;
        }
        let spatial_index = i32::try_from(spatial_index).ok()?;
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_fps_allocation(self.as_ptr(), spatial_index)
        };
        let raw = NonNull::new(raw)?;
        Some(VideoEncoderFramerateFractionInlinedVectorRefMut::from_raw(
            raw,
        ))
    }

    /// resolution_bitrate_limits の読み取り専用の借用を返す。
    pub fn resolution_bitrate_limits(&self) -> VideoEncoderResolutionBitrateLimitsVectorRef<'_> {
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_resolution_bitrate_limits(self.as_ptr())
        };
        let raw = expect_non_null(
            raw,
            "webrtc_VideoEncoder_EncoderInfo_get_resolution_bitrate_limits",
        );
        VideoEncoderResolutionBitrateLimitsVectorRef::from_raw(ConstNonNull::from(raw))
    }

    /// resolution_bitrate_limits の書き換え用の借用を返す。
    pub fn resolution_bitrate_limits_mut(
        &mut self,
    ) -> VideoEncoderResolutionBitrateLimitsVectorRefMut<'_> {
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_resolution_bitrate_limits(self.as_ptr())
        };
        let raw = expect_non_null(
            raw,
            "webrtc_VideoEncoder_EncoderInfo_get_resolution_bitrate_limits",
        );
        VideoEncoderResolutionBitrateLimitsVectorRefMut::from_raw(raw)
    }

    pub fn get_encoder_bitrate_limits_for_resolution(
        &self,
        frame_size_pixels: i32,
    ) -> Option<VideoEncoderResolutionBitrateLimits> {
        get_optional_object(
            VideoEncoderResolutionBitrateLimits::new(0, 0, 0, 0),
            |limits| limits.as_ptr(),
            |has, limits| unsafe {
                ffi::webrtc_VideoEncoder_EncoderInfo_GetEncoderBitrateLimitsForResolution(
                    self.as_ptr(),
                    frame_size_pixels,
                    has,
                    limits,
                )
            },
        )
    }

    pub fn supports_simulcast(&self) -> bool {
        unsafe { ffi::webrtc_VideoEncoder_EncoderInfo_get_supports_simulcast(self.as_ptr()) != 0 }
    }

    pub fn set_supports_simulcast(&mut self, value: bool) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_supports_simulcast(
                self.as_ptr(),
                if value { 1 } else { 0 },
            )
        };
    }

    /// preferred_pixel_formats の読み取り専用の借用を返す。
    pub fn preferred_pixel_formats(&self) -> VideoFrameBufferKindInlinedVectorRef<'_> {
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_preferred_pixel_formats(self.as_ptr())
        };
        let raw = expect_non_null(
            raw,
            "webrtc_VideoEncoder_EncoderInfo_get_preferred_pixel_formats",
        );
        VideoFrameBufferKindInlinedVectorRef::from_raw(ConstNonNull::from(raw))
    }

    /// preferred_pixel_formats の書き換え用の借用を返す。
    pub fn preferred_pixel_formats_mut(&mut self) -> VideoFrameBufferKindInlinedVectorRefMut<'_> {
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_preferred_pixel_formats(self.as_ptr())
        };
        let raw = expect_non_null(
            raw,
            "webrtc_VideoEncoder_EncoderInfo_get_preferred_pixel_formats",
        );
        VideoFrameBufferKindInlinedVectorRefMut::from_raw(raw)
    }

    pub fn is_qp_trusted(&self) -> Option<bool> {
        get_optional_bool(|has, value| unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_is_qp_trusted(self.as_ptr(), has, value)
        })
    }

    pub fn set_is_qp_trusted(&mut self, value: Option<bool>) {
        set_optional_bool(value, |has, value_ptr| unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_is_qp_trusted(self.as_ptr(), has, value_ptr)
        });
    }

    pub fn min_qp(&self) -> Option<i32> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_get_min_qp(self.as_ptr(), has, value)
        })
    }

    pub fn set_min_qp(&mut self, value: Option<i32>) {
        set_optional_scalar(value, |has, value_ptr| unsafe {
            ffi::webrtc_VideoEncoder_EncoderInfo_set_min_qp(self.as_ptr(), has, value_ptr)
        });
    }

    pub fn mapped_resolution(&self) -> Option<VideoEncoderResolution> {
        get_optional_object(
            VideoEncoderResolution::new(0, 0),
            |resolution| resolution.as_ptr(),
            |has, resolution| unsafe {
                ffi::webrtc_VideoEncoder_EncoderInfo_get_mapped_resolution(
                    self.as_ptr(),
                    has,
                    resolution,
                )
            },
        )
    }

    pub fn set_mapped_resolution(&mut self, value: Option<&VideoEncoderResolution>) {
        set_optional_object(
            value,
            |resolution| resolution.as_ptr(),
            |has, resolution| unsafe {
                ffi::webrtc_VideoEncoder_EncoderInfo_set_mapped_resolution(
                    self.as_ptr(),
                    has,
                    resolution,
                )
            },
        );
    }

    pub fn to_string(&self) -> Result<String> {
        let raw = unsafe { ffi::webrtc_VideoEncoder_EncoderInfo_ToString(self.as_ptr()) };
        let raw = expect_non_null(raw, "webrtc_VideoEncoder_EncoderInfo_ToString");
        CxxString::from_unique(raw).to_string()
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_EncoderInfo {
        unsafe { ffi::webrtc_VideoEncoder_EncoderInfo_unique_get(self.raw_unique.as_ptr()) }
    }

    pub fn into_raw(self) -> *mut ffi::webrtc_VideoEncoder_EncoderInfo_unique {
        std::mem::ManuallyDrop::new(self).raw_unique.as_ptr()
    }
}

impl Default for VideoEncoderEncoderInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for VideoEncoderEncoderInfo {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoEncoder_EncoderInfo_unique_delete(self.raw_unique.as_ptr()) };
    }
}

#[derive(Clone, Copy)]
pub struct VideoEncoderSettingsRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_Settings>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_Settings>,
}

unsafe impl<'a> Send for VideoEncoderSettingsRef<'a> {}

impl<'a> VideoEncoderSettingsRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_VideoEncoder_Settings>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn number_of_cores(&self) -> i32 {
        unsafe { ffi::webrtc_VideoEncoder_Settings_number_of_cores(self.raw.as_ptr()) }
    }

    pub fn max_payload_size(&self) -> usize {
        unsafe { ffi::webrtc_VideoEncoder_Settings_max_payload_size(self.raw.as_ptr()) }
    }

    pub fn loss_notification(&self) -> bool {
        unsafe { ffi::webrtc_VideoEncoder_Settings_loss_notification(self.raw.as_ptr()) != 0 }
    }

    pub fn encoder_thread_limit(&self) -> Option<i32> {
        if unsafe { ffi::webrtc_VideoEncoder_Settings_has_encoder_thread_limit(self.raw.as_ptr()) }
            == 0
        {
            return None;
        }
        Some(unsafe { ffi::webrtc_VideoEncoder_Settings_encoder_thread_limit(self.raw.as_ptr()) })
    }

    pub(crate) fn as_ptr(&self) -> *const ffi::webrtc_VideoEncoder_Settings {
        self.raw.as_ptr()
    }
}

#[derive(Clone, Copy)]
pub struct VideoEncoderRateControlParametersRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_RateControlParameters>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_RateControlParameters>,
}

unsafe impl<'a> Send for VideoEncoderRateControlParametersRef<'a> {}

impl<'a> VideoEncoderRateControlParametersRef<'a> {
    pub(crate) fn from_raw(
        raw: ConstNonNull<ffi::webrtc_VideoEncoder_RateControlParameters>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn framerate_fps(&self) -> f64 {
        unsafe { ffi::webrtc_VideoEncoder_RateControlParameters_framerate_fps(self.raw.as_ptr()) }
    }

    pub fn target_bitrate_sum_bps(&self) -> u32 {
        unsafe {
            ffi::webrtc_VideoEncoder_RateControlParameters_target_bitrate_sum_bps(self.raw.as_ptr())
        }
    }

    pub fn bitrate_sum_bps(&self) -> u32 {
        unsafe { ffi::webrtc_VideoEncoder_RateControlParameters_bitrate_sum_bps(self.raw.as_ptr()) }
    }

    pub fn bandwidth_allocation_bps(&self) -> i64 {
        unsafe {
            ffi::webrtc_VideoEncoder_RateControlParameters_bandwidth_allocation_bps(
                self.raw.as_ptr(),
            )
        }
    }

    pub(crate) fn as_ptr(&self) -> *const ffi::webrtc_VideoEncoder_RateControlParameters {
        self.raw.as_ptr()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VideoEncoderEncodedImageCallbackResultError {
    Ok,
    ErrorSendFailed,
}

// bindgen が生成する enum 定数の型はターゲットによって i32 と u32 で異なるため、i64 を経由して i32 に揃える。
fn encoded_image_callback_result_error_raw(value: impl Into<i64>) -> i32 {
    value.into() as i32
}

impl VideoEncoderEncodedImageCallbackResultError {
    pub fn from_raw(value: i32) -> Option<Self> {
        let ok = encoded_image_callback_result_error_raw(
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_Error_webrtc_VideoEncoder_EncodedImageCallback_Result_Error_OK,
        );
        let error_send_failed = encoded_image_callback_result_error_raw(
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_Error_webrtc_VideoEncoder_EncodedImageCallback_Result_Error_ERROR_SEND_FAILED,
        );
        if value == ok {
            Some(Self::Ok)
        } else if value == error_send_failed {
            Some(Self::ErrorSendFailed)
        } else {
            None
        }
    }

    pub fn to_raw(self) -> i32 {
        let ok = encoded_image_callback_result_error_raw(
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_Error_webrtc_VideoEncoder_EncodedImageCallback_Result_Error_OK,
        );
        let error_send_failed = encoded_image_callback_result_error_raw(
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_Error_webrtc_VideoEncoder_EncodedImageCallback_Result_Error_ERROR_SEND_FAILED,
        );
        match self {
            Self::Ok => ok,
            Self::ErrorSendFailed => error_send_failed,
        }
    }
}

pub struct VideoEncoderEncodedImageCallbackResult {
    raw_unique: NonNull<ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_unique>,
}

unsafe impl Send for VideoEncoderEncodedImageCallbackResult {}

impl VideoEncoderEncodedImageCallbackResult {
    pub fn new(error: VideoEncoderEncodedImageCallbackResultError) -> Self {
        let raw_unique =
            unsafe { ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_new(error.to_raw()) };
        let raw_unique = expect_non_null(
            raw_unique,
            "webrtc_VideoEncoder_EncodedImageCallback_Result_new",
        );
        Self { raw_unique }
    }

    pub fn new_with_frame_id(
        error: VideoEncoderEncodedImageCallbackResultError,
        frame_id: u32,
    ) -> Self {
        let raw_unique = unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_new_with_frame_id(
                error.to_raw(),
                frame_id,
            )
        };
        let raw_unique = expect_non_null(
            raw_unique,
            "webrtc_VideoEncoder_EncodedImageCallback_Result_new_with_frame_id",
        );
        Self { raw_unique }
    }

    /// # Safety
    /// `raw_unique` は有効な `webrtc_VideoEncoder_EncodedImageCallback_Result_unique` を
    /// 指している必要があります。
    unsafe fn from_raw_unique(
        raw_unique: NonNull<ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_unique>,
    ) -> Self {
        Self { raw_unique }
    }

    fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_EncodedImageCallback_Result {
        let raw = unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_unique_get(
                self.raw_unique.as_ptr(),
            )
        };
        expect_non_null(
            raw,
            "webrtc_VideoEncoder_EncodedImageCallback_Result_unique_get",
        )
        .as_ptr()
    }

    fn into_raw_unique(self) -> *mut ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_unique {
        let ptr = self.raw_unique.as_ptr();
        std::mem::forget(self);
        ptr
    }

    pub fn error(&self) -> VideoEncoderEncodedImageCallbackResultError {
        let value =
            unsafe { ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_error(self.as_ptr()) };
        match VideoEncoderEncodedImageCallbackResultError::from_raw(value) {
            Some(error) => error,
            None => panic!(
                "BUG: unknown EncodedImageCallback::Result::Error value: {}",
                value
            ),
        }
    }

    pub fn set_error(&mut self, error: VideoEncoderEncodedImageCallbackResultError) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_set_error(
                self.as_ptr(),
                error.to_raw(),
            )
        };
    }

    pub fn frame_id(&self) -> u32 {
        unsafe { ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_frame_id(self.as_ptr()) }
    }

    pub fn set_frame_id(&mut self, frame_id: u32) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_set_frame_id(
                self.as_ptr(),
                frame_id,
            )
        };
    }

    pub fn drop_next_frame(&self) -> bool {
        unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_drop_next_frame(self.as_ptr()) != 0
        }
    }

    pub fn set_drop_next_frame(&mut self, drop_next_frame: bool) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_set_drop_next_frame(
                self.as_ptr(),
                if drop_next_frame { 1 } else { 0 },
            )
        };
    }
}

impl Drop for VideoEncoderEncodedImageCallbackResult {
    fn drop(&mut self) {
        unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_unique_delete(
                self.raw_unique.as_ptr(),
            )
        };
    }
}

/// webrtc::VideoEncoder::EncodedImageCallback へのライフタイムを持たないポインタ。
///
/// [VideoEncoderHandler::register_encode_complete_callback] が受け取る借用型は C 側の callback の
/// 寿命に縛られてハンドラの状態として保持できないため、保持したい場合は
/// [VideoEncoderEncodedImageCallbackPtr::from_mut] でこの型に変換する。生存していることの保証は
/// unsafe として呼び出し側に求める。
#[derive(Clone, Copy)]
pub struct VideoEncoderEncodedImageCallbackPtr {
    raw: NonNull<ffi::webrtc_VideoEncoder_EncodedImageCallback>,
}

unsafe impl Send for VideoEncoderEncodedImageCallbackPtr {}

impl VideoEncoderEncodedImageCallbackPtr {
    /// # Safety
    /// `callback` が指すオブジェクトは有効であり続ける必要があります。
    pub unsafe fn from_mut(callback: &VideoEncoderEncodedImageCallbackRefMut<'_>) -> Self {
        Self {
            raw: expect_non_null(
                callback.as_mut_ptr(),
                "VideoEncoderEncodedImageCallbackPtr::from_mut",
            ),
        }
    }

    /// # Safety
    /// `self` が保持するポインタは有効である必要があります。
    /// `register` の再呼び出しや `release` 後に使ってはいけません。
    pub unsafe fn on_encoded_image(
        &self,
        image: EncodedImageRef<'_>,
        codec_specific_info: Option<CodecSpecificInfoRef<'_>>,
    ) -> VideoEncoderEncodedImageCallbackResult {
        let image = image.as_ptr();
        let codec_specific_info = codec_specific_info.map_or(std::ptr::null(), |v| v.as_ptr());
        let raw_unique = unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_OnEncodedImage(
                self.raw.as_ptr(),
                image,
                codec_specific_info,
            )
        };
        let raw_unique = expect_non_null(
            raw_unique,
            "webrtc_VideoEncoder_EncodedImageCallback_OnEncodedImage",
        );
        unsafe { VideoEncoderEncodedImageCallbackResult::from_raw_unique(raw_unique) }
    }
}

#[derive(Clone, Copy)]
pub struct CodecSpecificInfoRef<'a> {
    raw: ConstNonNull<ffi::webrtc_CodecSpecificInfo>,
    _marker: PhantomData<&'a ffi::webrtc_CodecSpecificInfo>,
}

unsafe impl<'a> Send for CodecSpecificInfoRef<'a> {}

impl<'a> CodecSpecificInfoRef<'a> {
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_CodecSpecificInfo>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn codec_type(&self) -> VideoCodecType {
        let value = unsafe { ffi::webrtc_CodecSpecificInfo_codec_type(self.raw.as_ptr()) };
        VideoCodecType::from_raw(value)
    }

    pub fn end_of_picture(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_end_of_picture(self.raw.as_ptr()) != 0 }
    }

    pub fn vp8_non_reference(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp8_non_reference(self.raw.as_ptr()) != 0 }
    }

    pub fn vp8_temporal_idx(&self) -> i32 {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp8_temporal_idx(self.raw.as_ptr()) }
    }

    pub fn vp8_layer_sync(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp8_layer_sync(self.raw.as_ptr()) != 0 }
    }

    pub fn vp8_key_idx(&self) -> i32 {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp8_key_idx(self.raw.as_ptr()) }
    }

    pub fn vp9_temporal_idx(&self) -> i32 {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp9_temporal_idx(self.raw.as_ptr()) }
    }

    pub fn vp9_inter_pic_predicted(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp9_inter_pic_predicted(self.raw.as_ptr()) != 0 }
    }

    pub fn vp9_flexible_mode(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp9_flexible_mode(self.raw.as_ptr()) != 0 }
    }

    pub fn vp9_inter_layer_predicted(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp9_inter_layer_predicted(self.raw.as_ptr()) != 0 }
    }

    pub fn vp9_ss_data_available(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp9_ss_data_available(self.raw.as_ptr()) != 0 }
    }

    pub fn vp9_temporal_up_switch(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp9_temporal_up_switch(self.raw.as_ptr()) != 0 }
    }

    pub fn vp9_num_spatial_layers(&self) -> i32 {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp9_num_spatial_layers(self.raw.as_ptr()) }
    }

    pub fn vp9_first_frame_in_picture(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_vp9_first_frame_in_picture(self.raw.as_ptr()) != 0 }
    }

    pub fn vp9_spatial_layer_resolution_present(&self) -> bool {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_vp9_spatial_layer_resolution_present(self.raw.as_ptr())
                != 0
        }
    }

    pub fn h264_packetization_mode(&self) -> H264PacketizationMode {
        let value =
            unsafe { ffi::webrtc_CodecSpecificInfo_h264_packetization_mode(self.raw.as_ptr()) };
        H264PacketizationMode::from_raw(value)
    }

    pub fn h264_temporal_idx(&self) -> i32 {
        unsafe { ffi::webrtc_CodecSpecificInfo_h264_temporal_idx(self.raw.as_ptr()) }
    }

    pub fn h264_base_layer_sync(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_h264_base_layer_sync(self.raw.as_ptr()) != 0 }
    }

    pub fn h264_idr_frame(&self) -> bool {
        unsafe { ffi::webrtc_CodecSpecificInfo_h264_idr_frame(self.raw.as_ptr()) != 0 }
    }

    pub(crate) fn as_ptr(&self) -> *const ffi::webrtc_CodecSpecificInfo {
        self.raw.as_ptr()
    }
}

/// webrtc_CodecSpecificInfo の可変借用ラッパー。
pub struct CodecSpecificInfoRefMut<'a> {
    raw: NonNull<ffi::webrtc_CodecSpecificInfo>,
    _marker: PhantomData<&'a mut ffi::webrtc_CodecSpecificInfo>,
    cref: CodecSpecificInfoRef<'a>,
}

unsafe impl<'a> Send for CodecSpecificInfoRefMut<'a> {}

impl<'a> CodecSpecificInfoRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_CodecSpecificInfo>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: CodecSpecificInfoRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_CodecSpecificInfo {
        self.raw.as_ptr()
    }

    pub fn set_codec_type(&mut self, codec_type: VideoCodecType) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_codec_type(self.raw.as_ptr(), codec_type.to_raw())
        };
    }

    pub fn set_end_of_picture(&mut self, end_of_picture: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_end_of_picture(
                self.raw.as_ptr(),
                if end_of_picture { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp8_non_reference(&mut self, non_reference: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp8_non_reference(
                self.raw.as_ptr(),
                if non_reference { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp8_temporal_idx(&mut self, temporal_idx: i32) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp8_temporal_idx(self.raw.as_ptr(), temporal_idx)
        };
    }

    pub fn set_vp8_layer_sync(&mut self, layer_sync: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp8_layer_sync(
                self.raw.as_ptr(),
                if layer_sync { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp8_key_idx(&mut self, key_idx: i32) {
        unsafe { ffi::webrtc_CodecSpecificInfo_set_vp8_key_idx(self.raw.as_ptr(), key_idx) };
    }

    pub fn set_vp9_temporal_idx(&mut self, temporal_idx: i32) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_temporal_idx(self.raw.as_ptr(), temporal_idx)
        };
    }

    pub fn set_vp9_inter_pic_predicted(&mut self, inter_pic_predicted: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_inter_pic_predicted(
                self.raw.as_ptr(),
                if inter_pic_predicted { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp9_flexible_mode(&mut self, flexible_mode: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_flexible_mode(
                self.raw.as_ptr(),
                if flexible_mode { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp9_inter_layer_predicted(&mut self, inter_layer_predicted: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_inter_layer_predicted(
                self.raw.as_ptr(),
                if inter_layer_predicted { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp9_ss_data_available(&mut self, ss_data_available: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_ss_data_available(
                self.raw.as_ptr(),
                if ss_data_available { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp9_temporal_up_switch(&mut self, temporal_up_switch: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_temporal_up_switch(
                self.raw.as_ptr(),
                if temporal_up_switch { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp9_num_spatial_layers(&mut self, num_spatial_layers: i32) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_num_spatial_layers(
                self.raw.as_ptr(),
                num_spatial_layers,
            )
        };
    }

    pub fn set_vp9_first_frame_in_picture(&mut self, first_frame_in_picture: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_first_frame_in_picture(
                self.raw.as_ptr(),
                if first_frame_in_picture { 1 } else { 0 },
            )
        };
    }

    pub fn set_vp9_spatial_layer_resolution_present(
        &mut self,
        spatial_layer_resolution_present: bool,
    ) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_vp9_spatial_layer_resolution_present(
                self.raw.as_ptr(),
                if spatial_layer_resolution_present {
                    1
                } else {
                    0
                },
            )
        };
    }

    pub fn set_h264_packetization_mode(&mut self, packetization_mode: H264PacketizationMode) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_h264_packetization_mode(
                self.raw.as_ptr(),
                packetization_mode.to_raw(),
            )
        };
    }

    pub fn set_h264_temporal_idx(&mut self, temporal_idx: i32) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_h264_temporal_idx(self.raw.as_ptr(), temporal_idx)
        };
    }

    pub fn set_h264_base_layer_sync(&mut self, base_layer_sync: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_h264_base_layer_sync(
                self.raw.as_ptr(),
                if base_layer_sync { 1 } else { 0 },
            )
        };
    }

    pub fn set_h264_idr_frame(&mut self, idr_frame: bool) {
        unsafe {
            ffi::webrtc_CodecSpecificInfo_set_h264_idr_frame(
                self.raw.as_ptr(),
                if idr_frame { 1 } else { 0 },
            )
        };
    }
    pub fn as_ref(&self) -> CodecSpecificInfoRef<'_> {
        self.cref
    }

    pub fn codec_type(&self) -> VideoCodecType {
        self.cref.codec_type()
    }

    pub fn end_of_picture(&self) -> bool {
        self.cref.end_of_picture()
    }

    pub fn vp8_non_reference(&self) -> bool {
        self.cref.vp8_non_reference()
    }

    pub fn vp8_temporal_idx(&self) -> i32 {
        self.cref.vp8_temporal_idx()
    }

    pub fn vp8_layer_sync(&self) -> bool {
        self.cref.vp8_layer_sync()
    }

    pub fn vp8_key_idx(&self) -> i32 {
        self.cref.vp8_key_idx()
    }

    pub fn vp9_temporal_idx(&self) -> i32 {
        self.cref.vp9_temporal_idx()
    }

    pub fn vp9_inter_pic_predicted(&self) -> bool {
        self.cref.vp9_inter_pic_predicted()
    }

    pub fn vp9_flexible_mode(&self) -> bool {
        self.cref.vp9_flexible_mode()
    }

    pub fn vp9_inter_layer_predicted(&self) -> bool {
        self.cref.vp9_inter_layer_predicted()
    }

    pub fn vp9_ss_data_available(&self) -> bool {
        self.cref.vp9_ss_data_available()
    }

    pub fn vp9_temporal_up_switch(&self) -> bool {
        self.cref.vp9_temporal_up_switch()
    }

    pub fn vp9_num_spatial_layers(&self) -> i32 {
        self.cref.vp9_num_spatial_layers()
    }

    pub fn vp9_first_frame_in_picture(&self) -> bool {
        self.cref.vp9_first_frame_in_picture()
    }

    pub fn vp9_spatial_layer_resolution_present(&self) -> bool {
        self.cref.vp9_spatial_layer_resolution_present()
    }

    pub fn h264_packetization_mode(&self) -> H264PacketizationMode {
        self.cref.h264_packetization_mode()
    }

    pub fn h264_temporal_idx(&self) -> i32 {
        self.cref.h264_temporal_idx()
    }

    pub fn h264_base_layer_sync(&self) -> bool {
        self.cref.h264_base_layer_sync()
    }

    pub fn h264_idr_frame(&self) -> bool {
        self.cref.h264_idr_frame()
    }
}

pub struct CodecSpecificInfo {
    raw_unique: NonNull<ffi::webrtc_CodecSpecificInfo_unique>,
}

unsafe impl Send for CodecSpecificInfo {}

impl CodecSpecificInfo {
    pub fn new() -> Self {
        let raw_unique = expect_non_null(
            unsafe { ffi::webrtc_CodecSpecificInfo_new() },
            "webrtc_CodecSpecificInfo_new",
        );
        Self { raw_unique }
    }

    pub fn codec_type(&self) -> VideoCodecType {
        self.as_ref().codec_type()
    }

    pub fn end_of_picture(&self) -> bool {
        self.as_ref().end_of_picture()
    }

    pub fn vp8_non_reference(&self) -> bool {
        self.as_ref().vp8_non_reference()
    }

    pub fn vp8_temporal_idx(&self) -> i32 {
        self.as_ref().vp8_temporal_idx()
    }

    pub fn vp8_layer_sync(&self) -> bool {
        self.as_ref().vp8_layer_sync()
    }

    pub fn vp8_key_idx(&self) -> i32 {
        self.as_ref().vp8_key_idx()
    }

    pub fn vp9_temporal_idx(&self) -> i32 {
        self.as_ref().vp9_temporal_idx()
    }

    pub fn vp9_inter_pic_predicted(&self) -> bool {
        self.as_ref().vp9_inter_pic_predicted()
    }

    pub fn vp9_flexible_mode(&self) -> bool {
        self.as_ref().vp9_flexible_mode()
    }

    pub fn vp9_inter_layer_predicted(&self) -> bool {
        self.as_ref().vp9_inter_layer_predicted()
    }

    pub fn vp9_ss_data_available(&self) -> bool {
        self.as_ref().vp9_ss_data_available()
    }

    pub fn vp9_temporal_up_switch(&self) -> bool {
        self.as_ref().vp9_temporal_up_switch()
    }

    pub fn vp9_num_spatial_layers(&self) -> i32 {
        self.as_ref().vp9_num_spatial_layers()
    }

    pub fn vp9_first_frame_in_picture(&self) -> bool {
        self.as_ref().vp9_first_frame_in_picture()
    }

    pub fn vp9_spatial_layer_resolution_present(&self) -> bool {
        self.as_ref().vp9_spatial_layer_resolution_present()
    }

    pub fn h264_packetization_mode(&self) -> H264PacketizationMode {
        self.as_ref().h264_packetization_mode()
    }

    pub fn h264_temporal_idx(&self) -> i32 {
        self.as_ref().h264_temporal_idx()
    }

    pub fn h264_base_layer_sync(&self) -> bool {
        self.as_ref().h264_base_layer_sync()
    }

    pub fn h264_idr_frame(&self) -> bool {
        self.as_ref().h264_idr_frame()
    }

    pub fn set_codec_type(&mut self, codec_type: VideoCodecType) {
        self.as_mut().set_codec_type(codec_type);
    }

    pub fn set_end_of_picture(&mut self, end_of_picture: bool) {
        self.as_mut().set_end_of_picture(end_of_picture);
    }

    pub fn set_vp8_non_reference(&mut self, non_reference: bool) {
        self.as_mut().set_vp8_non_reference(non_reference);
    }

    pub fn set_vp8_temporal_idx(&mut self, temporal_idx: i32) {
        self.as_mut().set_vp8_temporal_idx(temporal_idx);
    }

    pub fn set_vp8_layer_sync(&mut self, layer_sync: bool) {
        self.as_mut().set_vp8_layer_sync(layer_sync);
    }

    pub fn set_vp8_key_idx(&mut self, key_idx: i32) {
        self.as_mut().set_vp8_key_idx(key_idx);
    }

    pub fn set_vp9_temporal_idx(&mut self, temporal_idx: i32) {
        self.as_mut().set_vp9_temporal_idx(temporal_idx);
    }

    pub fn set_vp9_inter_pic_predicted(&mut self, inter_pic_predicted: bool) {
        self.as_mut()
            .set_vp9_inter_pic_predicted(inter_pic_predicted);
    }

    pub fn set_vp9_flexible_mode(&mut self, flexible_mode: bool) {
        self.as_mut().set_vp9_flexible_mode(flexible_mode);
    }

    pub fn set_vp9_inter_layer_predicted(&mut self, inter_layer_predicted: bool) {
        self.as_mut()
            .set_vp9_inter_layer_predicted(inter_layer_predicted);
    }

    pub fn set_vp9_ss_data_available(&mut self, ss_data_available: bool) {
        self.as_mut().set_vp9_ss_data_available(ss_data_available);
    }

    pub fn set_vp9_temporal_up_switch(&mut self, temporal_up_switch: bool) {
        self.as_mut().set_vp9_temporal_up_switch(temporal_up_switch);
    }

    pub fn set_vp9_num_spatial_layers(&mut self, num_spatial_layers: i32) {
        self.as_mut().set_vp9_num_spatial_layers(num_spatial_layers);
    }

    pub fn set_vp9_first_frame_in_picture(&mut self, first_frame_in_picture: bool) {
        self.as_mut()
            .set_vp9_first_frame_in_picture(first_frame_in_picture);
    }

    pub fn set_vp9_spatial_layer_resolution_present(
        &mut self,
        spatial_layer_resolution_present: bool,
    ) {
        self.as_mut()
            .set_vp9_spatial_layer_resolution_present(spatial_layer_resolution_present);
    }

    pub fn set_h264_packetization_mode(&mut self, packetization_mode: H264PacketizationMode) {
        self.as_mut()
            .set_h264_packetization_mode(packetization_mode);
    }

    pub fn set_h264_temporal_idx(&mut self, temporal_idx: i32) {
        self.as_mut().set_h264_temporal_idx(temporal_idx);
    }

    pub fn set_h264_base_layer_sync(&mut self, base_layer_sync: bool) {
        self.as_mut().set_h264_base_layer_sync(base_layer_sync);
    }

    pub fn set_h264_idr_frame(&mut self, idr_frame: bool) {
        self.as_mut().set_h264_idr_frame(idr_frame);
    }

    pub fn as_ref(&self) -> CodecSpecificInfoRef<'_> {
        CodecSpecificInfoRef::from_raw(ConstNonNull::from(self.raw()))
    }

    pub fn as_mut(&mut self) -> CodecSpecificInfoRefMut<'_> {
        CodecSpecificInfoRefMut::from_raw(self.raw())
    }

    fn raw(&self) -> NonNull<ffi::webrtc_CodecSpecificInfo> {
        let raw = unsafe { ffi::webrtc_CodecSpecificInfo_unique_get(self.raw_unique.as_ptr()) };
        expect_non_null(raw, "webrtc_CodecSpecificInfo_unique_get")
    }
}

impl Default for CodecSpecificInfo {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CodecSpecificInfo {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_CodecSpecificInfo_unique_delete(self.raw_unique.as_ptr()) };
    }
}

pub trait VideoEncoderEncodedImageCallbackHandler: Send {
    #[expect(unused_variables)]
    fn on_encoded_image(
        &mut self,
        encoded_image: EncodedImageRef<'_>,
        codec_specific_info: Option<CodecSpecificInfoRef<'_>>,
    ) -> VideoEncoderEncodedImageCallbackResult {
        VideoEncoderEncodedImageCallbackResult::new(VideoEncoderEncodedImageCallbackResultError::Ok)
    }
}

pub struct VideoEncoderEncodedImageCallback {
    raw: NonNull<ffi::webrtc_VideoEncoder_EncodedImageCallback>,
}

unsafe impl Send for VideoEncoderEncodedImageCallback {}

impl VideoEncoderEncodedImageCallback {
    pub fn new_with_handler(handler: Box<dyn VideoEncoderEncodedImageCallbackHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_VideoEncoder_EncodedImageCallback_cbs {
            OnEncodedImage: Some(video_encoder_encoded_image_callback_on_encoded_image),
            OnDestroy: Some(video_encoder_encoded_image_callback_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<VideoEncoderEncodedImageHandlerState, _>(
                "webrtc_VideoEncoder_EncodedImageCallback_new",
                user_data,
                |user_data| ffi::webrtc_VideoEncoder_EncodedImageCallback_new(&cbs, user_data),
            )
        };
        Self { raw }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_EncodedImageCallback {
        self.raw.as_ptr()
    }

    pub fn as_ref(&self) -> VideoEncoderEncodedImageCallbackRef<'_> {
        VideoEncoderEncodedImageCallbackRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> VideoEncoderEncodedImageCallbackRefMut<'_> {
        VideoEncoderEncodedImageCallbackRefMut::from_raw(self.raw)
    }

    pub fn on_encoded_image(
        &mut self,
        image: EncodedImageRef<'_>,
        codec_specific_info: Option<CodecSpecificInfoRef<'_>>,
    ) -> VideoEncoderEncodedImageCallbackResult {
        self.as_mut().on_encoded_image(image, codec_specific_info)
    }
}

impl Drop for VideoEncoderEncodedImageCallback {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoEncoder_EncodedImageCallback_delete(self.raw.as_ptr()) };
    }
}

#[derive(Clone, Copy)]
pub struct VideoEncoderEncodedImageCallbackRef<'a> {
    raw: ConstNonNull<ffi::webrtc_VideoEncoder_EncodedImageCallback>,
    _marker: PhantomData<&'a ffi::webrtc_VideoEncoder_EncodedImageCallback>,
}

unsafe impl<'a> Send for VideoEncoderEncodedImageCallbackRef<'a> {}

impl<'a> VideoEncoderEncodedImageCallbackRef<'a> {
    pub(crate) fn from_raw(
        raw: ConstNonNull<ffi::webrtc_VideoEncoder_EncodedImageCallback>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    // この型は読み取りアクセサを持たず、ポインタを読む経路が無い。
    #[expect(dead_code)]
    pub(crate) fn as_ptr(&self) -> *const ffi::webrtc_VideoEncoder_EncodedImageCallback {
        self.raw.as_ptr()
    }
}

/// webrtc_VideoEncoder_EncodedImageCallback の可変借用ラッパー。
pub struct VideoEncoderEncodedImageCallbackRefMut<'a> {
    raw: NonNull<ffi::webrtc_VideoEncoder_EncodedImageCallback>,
    _marker: PhantomData<&'a mut ffi::webrtc_VideoEncoder_EncodedImageCallback>,
    cref: VideoEncoderEncodedImageCallbackRef<'a>,
}

unsafe impl<'a> Send for VideoEncoderEncodedImageCallbackRefMut<'a> {}

impl<'a> VideoEncoderEncodedImageCallbackRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_VideoEncoder_EncodedImageCallback>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: VideoEncoderEncodedImageCallbackRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_VideoEncoder_EncodedImageCallback {
        self.raw.as_ptr()
    }

    /// エンコード済みフレームを通知する。
    pub fn on_encoded_image(
        &mut self,
        image: EncodedImageRef<'_>,
        codec_specific_info: Option<CodecSpecificInfoRef<'_>>,
    ) -> VideoEncoderEncodedImageCallbackResult {
        let image = image.as_ptr();
        let codec_specific_info = codec_specific_info.map_or(std::ptr::null(), |v| v.as_ptr());
        let raw_unique = unsafe {
            ffi::webrtc_VideoEncoder_EncodedImageCallback_OnEncodedImage(
                self.raw.as_ptr(),
                image,
                codec_specific_info,
            )
        };
        let raw_unique = expect_non_null(
            raw_unique,
            "webrtc_VideoEncoder_EncodedImageCallback_OnEncodedImage",
        );
        unsafe { VideoEncoderEncodedImageCallbackResult::from_raw_unique(raw_unique) }
    }
    pub fn as_ref(&self) -> VideoEncoderEncodedImageCallbackRef<'_> {
        self.cref
    }
}

pub trait VideoEncoderHandler: Send {
    #[expect(unused_variables)]
    fn init_encode(
        &mut self,
        codec_settings: VideoCodecRef<'_>,
        settings: VideoEncoderSettingsRef<'_>,
    ) -> VideoCodecStatus {
        VideoCodecStatus::Ok
    }

    #[expect(unused_variables)]
    fn encode(
        &mut self,
        frame: VideoFrameRef<'_>,
        frame_types: Option<VideoFrameTypeVectorRef<'_>>,
    ) -> VideoCodecStatus {
        VideoCodecStatus::Ok
    }

    #[expect(unused_variables)]
    fn register_encode_complete_callback(
        &mut self,
        callback: Option<VideoEncoderEncodedImageCallbackRefMut<'_>>,
    ) -> VideoCodecStatus {
        VideoCodecStatus::Ok
    }

    fn release(&mut self) -> VideoCodecStatus {
        VideoCodecStatus::Ok
    }

    #[expect(unused_variables)]
    fn set_rates(&mut self, parameters: VideoEncoderRateControlParametersRef<'_>) {}

    fn get_encoder_info(&mut self) -> VideoEncoderEncoderInfo {
        VideoEncoderEncoderInfo::new()
    }
}

pub trait VideoEncoderFactoryHandler: Send {
    fn get_supported_formats(&mut self) -> Vec<SdpVideoFormat>;

    fn create(
        &mut self,
        env: EnvironmentRef<'_>,
        format: SdpVideoFormatRef<'_>,
    ) -> Option<VideoEncoder>;
}

type VideoEncoderHandlerState = HandlerState<dyn VideoEncoderHandler>;
type VideoEncoderEncodedImageHandlerState =
    HandlerState<dyn VideoEncoderEncodedImageCallbackHandler>;
type VideoEncoderFactoryHandlerState = HandlerState<dyn VideoEncoderFactoryHandler>;

unsafe extern "C" fn video_encoder_on_destroy(user_data: *mut c_void) {
    unsafe { destroy_handler::<VideoEncoderHandlerState>("video_encoder_on_destroy", user_data) };
}

unsafe extern "C" fn video_encoder_encoded_image_callback_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<VideoEncoderEncodedImageHandlerState>(
            "video_encoder_encoded_image_callback_on_destroy",
            user_data,
        )
    };
}

unsafe extern "C" fn video_encoder_encoded_image_callback_on_encoded_image(
    encoded_image: *const ffi::webrtc_EncodedImage,
    codec_specific_info: *const ffi::webrtc_CodecSpecificInfo,
    user_data: *mut c_void,
) -> *mut ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_unique {
    assert!(
        !user_data.is_null(),
        "video_encoder_encoded_image_callback_on_encoded_image: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderEncodedImageHandlerState) };
    let encoded_image = expect_non_null_const(
        encoded_image,
        "video_encoder_encoded_image_callback_on_encoded_image (encoded_image)",
    );
    let encoded_image = EncodedImageRef::from_raw(encoded_image);
    let codec_specific_info =
        ConstNonNull::new(codec_specific_info).map(CodecSpecificInfoRef::from_raw);
    let result = state
        .handler
        .on_encoded_image(encoded_image, codec_specific_info);
    result.into_raw_unique()
}

unsafe extern "C" fn video_encoder_init_encode(
    codec_settings: *const ffi::webrtc_VideoCodec,
    settings: *const ffi::webrtc_VideoEncoder_Settings,
    user_data: *mut c_void,
) -> i32 {
    assert!(
        !user_data.is_null(),
        "video_encoder_init_encode: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderHandlerState) };
    let codec_settings =
        expect_non_null_const(codec_settings, "video_encoder_init_encode (codec_settings)");
    let settings = expect_non_null_const(settings, "video_encoder_init_encode (settings)");
    let codec_settings = VideoCodecRef::from_raw(codec_settings);
    let settings = VideoEncoderSettingsRef::from_raw(settings);
    state.handler.init_encode(codec_settings, settings).to_raw()
}

unsafe extern "C" fn video_encoder_encode(
    frame: *const ffi::webrtc_VideoFrame,
    frame_types: *const ffi::webrtc_VideoFrameType_vector,
    user_data: *mut c_void,
) -> i32 {
    assert!(
        !user_data.is_null(),
        "video_encoder_encode: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderHandlerState) };
    let frame = expect_non_null_const(frame, "video_encoder_encode (frame)");
    let frame = VideoFrameRef::from_raw(frame);
    let frame_types = ConstNonNull::new(frame_types).map(VideoFrameTypeVectorRef::from_raw);
    state.handler.encode(frame, frame_types).to_raw()
}

unsafe extern "C" fn video_encoder_register_encode_complete_callback(
    callback: *mut ffi::webrtc_VideoEncoder_EncodedImageCallback,
    user_data: *mut c_void,
) -> i32 {
    assert!(
        !user_data.is_null(),
        "video_encoder_register_encode_complete_callback: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderHandlerState) };
    let callback = NonNull::new(callback).map(VideoEncoderEncodedImageCallbackRefMut::from_raw);
    state
        .handler
        .register_encode_complete_callback(callback)
        .to_raw()
}

unsafe extern "C" fn video_encoder_release(user_data: *mut c_void) -> i32 {
    assert!(
        !user_data.is_null(),
        "video_encoder_release: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderHandlerState) };
    state.handler.release().to_raw()
}

unsafe extern "C" fn video_encoder_set_rates(
    parameters: *const ffi::webrtc_VideoEncoder_RateControlParameters,
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "video_encoder_set_rates: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderHandlerState) };
    let parameters = expect_non_null_const(parameters, "video_encoder_set_rates (parameters)");
    let parameters = VideoEncoderRateControlParametersRef::from_raw(parameters);
    state.handler.set_rates(parameters);
}

unsafe extern "C" fn video_encoder_get_encoder_info(
    user_data: *mut c_void,
) -> *mut ffi::webrtc_VideoEncoder_EncoderInfo_unique {
    assert!(
        !user_data.is_null(),
        "video_encoder_get_encoder_info: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderHandlerState) };
    state.handler.get_encoder_info().into_raw()
}

unsafe extern "C" fn video_encoder_factory_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<VideoEncoderFactoryHandlerState>(
            "video_encoder_factory_on_destroy",
            user_data,
        )
    };
}

unsafe extern "C" fn video_encoder_factory_get_supported_formats(
    user_data: *mut c_void,
) -> *mut ffi::webrtc_SdpVideoFormat_vector {
    assert!(
        !user_data.is_null(),
        "video_encoder_factory_get_supported_formats: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderFactoryHandlerState) };
    let formats = state.handler.get_supported_formats();
    let vec = expect_non_null(
        unsafe { ffi::webrtc_SdpVideoFormat_vector_new() },
        "webrtc_SdpVideoFormat_vector_new",
    )
    .as_ptr();
    for format in &formats {
        unsafe { ffi::webrtc_SdpVideoFormat_vector_push_back(vec, format.raw().as_ptr()) };
    }
    vec
}

unsafe extern "C" fn video_encoder_factory_create(
    env: *const ffi::webrtc_Environment,
    format: *const ffi::webrtc_SdpVideoFormat,
    user_data: *mut c_void,
) -> *mut ffi::webrtc_VideoEncoder_unique {
    assert!(
        !user_data.is_null(),
        "video_encoder_factory_create: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut VideoEncoderFactoryHandlerState) };
    let env = expect_non_null_const(env, "video_encoder_factory_create (env)");
    let format = expect_non_null_const(format, "video_encoder_factory_create (format)");
    let env = EnvironmentRef::from_raw(env);
    let format = SdpVideoFormatRef::from_raw(format);
    match state.handler.create(env, format) {
        Some(encoder) => encoder.into_raw(),
        None => std::ptr::null_mut(),
    }
}

/// webrtc::VideoEncoder のラッパー。
pub struct VideoEncoder {
    raw_unique: NonNull<ffi::webrtc_VideoEncoder_unique>,
}

unsafe impl Send for VideoEncoder {}

impl VideoEncoder {
    pub fn new_with_handler(handler: Box<dyn VideoEncoderHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_VideoEncoder_cbs {
            InitEncode: Some(video_encoder_init_encode),
            Encode: Some(video_encoder_encode),
            RegisterEncodeCompleteCallback: Some(video_encoder_register_encode_complete_callback),
            Release: Some(video_encoder_release),
            SetRates: Some(video_encoder_set_rates),
            GetEncoderInfo: Some(video_encoder_get_encoder_info),
            OnDestroy: Some(video_encoder_on_destroy),
        };
        let raw_unique = unsafe {
            create_with_handler::<VideoEncoderHandlerState, _>(
                "webrtc_VideoEncoder_new",
                user_data,
                |user_data| ffi::webrtc_VideoEncoder_new(&cbs, user_data),
            )
        };
        Self { raw_unique }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoder {
        unsafe { ffi::webrtc_VideoEncoder_unique_get(self.raw_unique.as_ptr()) }
    }

    pub fn into_raw(self) -> *mut ffi::webrtc_VideoEncoder_unique {
        std::mem::ManuallyDrop::new(self).raw_unique.as_ptr()
    }

    pub fn init_encode(
        &mut self,
        codec_settings: VideoCodecRef<'_>,
        settings: VideoEncoderSettingsRef<'_>,
    ) -> VideoCodecStatus {
        let value = unsafe {
            ffi::webrtc_VideoEncoder_InitEncode(
                self.as_ptr(),
                codec_settings.as_ptr(),
                settings.as_ptr(),
            )
        };
        VideoCodecStatus::from_raw(value)
    }

    pub fn encode(
        &mut self,
        frame: VideoFrameRef<'_>,
        frame_types: Option<VideoFrameTypeVectorRef<'_>>,
    ) -> VideoCodecStatus {
        let frame_types = frame_types.map_or(std::ptr::null(), |frame_types| frame_types.as_ptr());
        let value =
            unsafe { ffi::webrtc_VideoEncoder_Encode(self.as_ptr(), frame.as_ptr(), frame_types) };
        VideoCodecStatus::from_raw(value)
    }

    pub fn register_encode_complete_callback(
        &mut self,
        callback: Option<VideoEncoderEncodedImageCallbackRefMut<'_>>,
    ) -> VideoCodecStatus {
        let callback = callback.map_or(std::ptr::null_mut(), |callback| callback.as_mut_ptr());
        let value = unsafe {
            ffi::webrtc_VideoEncoder_RegisterEncodeCompleteCallback(self.as_ptr(), callback)
        };
        VideoCodecStatus::from_raw(value)
    }

    pub fn set_rates(&mut self, parameters: VideoEncoderRateControlParametersRef<'_>) {
        unsafe { ffi::webrtc_VideoEncoder_SetRates(self.as_ptr(), parameters.as_ptr()) };
    }

    pub fn release(&mut self) -> VideoCodecStatus {
        let value = unsafe { ffi::webrtc_VideoEncoder_Release(self.as_ptr()) };
        VideoCodecStatus::from_raw(value)
    }

    pub fn get_encoder_info(&self) -> VideoEncoderEncoderInfo {
        let raw = unsafe { ffi::webrtc_VideoEncoder_GetEncoderInfo(self.as_ptr()) };
        let raw_unique = expect_non_null(raw, "webrtc_VideoEncoder_GetEncoderInfo");
        VideoEncoderEncoderInfo { raw_unique }
    }
}

impl Drop for VideoEncoder {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoEncoder_unique_delete(self.raw_unique.as_ptr()) };
    }
}

/// webrtc::SimulcastEncoderAdapter のラッパー。
pub struct SimulcastEncoderAdapter {
    raw_unique: NonNull<ffi::webrtc_SimulcastEncoderAdapter_unique>,
}

unsafe impl Send for SimulcastEncoderAdapter {}

impl SimulcastEncoderAdapter {
    pub fn new(
        env: EnvironmentRef<'_>,
        primary_factory: &VideoEncoderFactory,
        fallback_factory: Option<&VideoEncoderFactory>,
        format: SdpVideoFormatRef<'_>,
    ) -> Self {
        let fallback_factory =
            fallback_factory.map_or(std::ptr::null_mut(), |factory| factory.as_ptr());
        let raw_unique = unsafe {
            ffi::webrtc_SimulcastEncoderAdapter_new(
                env.as_ptr(),
                primary_factory.as_ptr(),
                fallback_factory,
                format.as_ptr(),
            )
        };
        let raw_unique = expect_non_null(raw_unique, "webrtc_SimulcastEncoderAdapter_new");
        Self { raw_unique }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_SimulcastEncoderAdapter {
        unsafe { ffi::webrtc_SimulcastEncoderAdapter_unique_get(self.raw_unique.as_ptr()) }
    }

    pub fn cast_to_video_encoder(self) -> VideoEncoder {
        let raw = expect_non_null(self.as_ptr(), "webrtc_SimulcastEncoderAdapter_unique_get");
        let casted = expect_non_null(
            unsafe {
                ffi::webrtc_SimulcastEncoderAdapter_cast_to_webrtc_VideoEncoder(raw.as_ptr())
            },
            "webrtc_SimulcastEncoderAdapter_cast_to_webrtc_VideoEncoder",
        );
        debug_assert_eq!(casted.as_ptr() as usize, raw.as_ptr() as usize);

        let raw_unique = std::mem::ManuallyDrop::new(self)
            .raw_unique
            .as_ptr()
            .cast::<ffi::webrtc_VideoEncoder_unique>();
        VideoEncoder {
            raw_unique: expect_non_null(raw_unique, "webrtc_SimulcastEncoderAdapter_unique"),
        }
    }
}

impl Drop for SimulcastEncoderAdapter {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_SimulcastEncoderAdapter_unique_delete(self.raw_unique.as_ptr()) };
    }
}

/// webrtc::VideoEncoderFactory のラッパー。
pub struct VideoEncoderFactory {
    raw_unique: NonNull<ffi::webrtc_VideoEncoderFactory_unique>,
}

unsafe impl Send for VideoEncoderFactory {}

impl VideoEncoderFactory {
    pub fn builtin() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_CreateBuiltinVideoEncoderFactory() },
            "webrtc_CreateBuiltinVideoEncoderFactory",
        );
        Self { raw_unique: raw }
    }

    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub fn from_objc_default() -> Option<Self> {
        let objc_factory = unsafe { ffi::webrtc_objc_RTCDefaultVideoEncoderFactory_new() };
        if objc_factory.is_null() {
            return None;
        }

        let raw_unique = unsafe { ffi::webrtc_ObjCToNativeVideoEncoderFactory(objc_factory) };
        unsafe { ffi::webrtc_objc_RTCVideoEncoderFactory_release(objc_factory) };
        let raw_unique = NonNull::new(raw_unique)?;
        Some(Self { raw_unique })
    }

    #[cfg(target_os = "android")]
    pub fn from_android_default() -> Option<Self> {
        let env = unsafe { ffi::webrtc_jni_AttachCurrentThreadIfNeeded() };
        if env.is_null() {
            return None;
        }

        let class = unsafe {
            ffi::webrtc_GetClass(
                env,
                b"org/webrtc/DefaultVideoEncoderFactory\0".as_ptr().cast(),
            )
        };
        if class.is_null() {
            if unsafe { ffi::jni_JNIEnv_ExceptionCheck(env) != 0 } {
                unsafe { ffi::jni_JNIEnv_ExceptionClear(env) };
            }
            return None;
        }

        let ctor = unsafe {
            ffi::jni_JNIEnv_GetMethodID(
                env,
                class,
                b"<init>\0".as_ptr().cast(),
                b"(Lorg/webrtc/EglBase$Context;ZZ)V\0".as_ptr().cast(),
            )
        };
        if ctor.is_null() {
            unsafe { ffi::jni_JNIEnv_DeleteLocalRef(env, class) };
            if unsafe { ffi::jni_JNIEnv_ExceptionCheck(env) != 0 } {
                unsafe { ffi::jni_JNIEnv_ExceptionClear(env) };
            }
            return None;
        }

        let mut args: [ffi::jvalue; 3] = unsafe { std::mem::zeroed() };
        args[0].l = std::ptr::null_mut();
        args[1].z = 1;
        args[2].z = 0;
        let encoder_factory =
            unsafe { ffi::jni_JNIEnv_NewObjectA(env, class, ctor, args.as_ptr()) };
        if encoder_factory.is_null() {
            unsafe { ffi::jni_JNIEnv_DeleteLocalRef(env, class) };
            if unsafe { ffi::jni_JNIEnv_ExceptionCheck(env) != 0 } {
                unsafe { ffi::jni_JNIEnv_ExceptionClear(env) };
            }
            return None;
        }

        let raw_unique =
            unsafe { ffi::webrtc_JavaToNativeVideoEncoderFactory(env, encoder_factory) };
        unsafe {
            ffi::jni_JNIEnv_DeleteLocalRef(env, encoder_factory);
            ffi::jni_JNIEnv_DeleteLocalRef(env, class);
        }
        if unsafe { ffi::jni_JNIEnv_ExceptionCheck(env) != 0 } {
            unsafe { ffi::jni_JNIEnv_ExceptionClear(env) };
            return None;
        }

        let raw_unique = NonNull::new(raw_unique)?;
        Some(Self { raw_unique })
    }

    pub fn new_with_handler(handler: Box<dyn VideoEncoderFactoryHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_VideoEncoderFactory_cbs {
            GetSupportedFormats: Some(video_encoder_factory_get_supported_formats),
            Create: Some(video_encoder_factory_create),
            OnDestroy: Some(video_encoder_factory_on_destroy),
        };
        let raw_unique = unsafe {
            create_with_handler::<VideoEncoderFactoryHandlerState, _>(
                "webrtc_VideoEncoderFactory_new",
                user_data,
                |user_data| ffi::webrtc_VideoEncoderFactory_new(&cbs, user_data),
            )
        };
        Self { raw_unique }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_VideoEncoderFactory {
        unsafe { ffi::webrtc_VideoEncoderFactory_unique_get(self.raw_unique.as_ptr()) }
    }

    pub fn into_raw(self) -> *mut ffi::webrtc_VideoEncoderFactory_unique {
        std::mem::ManuallyDrop::new(self).raw_unique.as_ptr()
    }

    pub fn create(
        &self,
        env: EnvironmentRef<'_>,
        format: SdpVideoFormatRef<'_>,
    ) -> Option<VideoEncoder> {
        let raw = unsafe {
            ffi::webrtc_VideoEncoderFactory_Create(self.as_ptr(), env.as_ptr(), format.as_ptr())
        };
        Some(VideoEncoder {
            raw_unique: NonNull::new(raw)?,
        })
    }

    pub fn get_supported_formats(&self) -> Vec<SdpVideoFormat> {
        let raw_vec = unsafe { ffi::webrtc_VideoEncoderFactory_GetSupportedFormats(self.as_ptr()) };
        let raw_vec = expect_non_null(raw_vec, "webrtc_VideoEncoderFactory_GetSupportedFormats");
        let size = unsafe { ffi::webrtc_SdpVideoFormat_vector_size(raw_vec.as_ptr()) };
        let mut formats = Vec::with_capacity(size.max(0) as usize);
        for i in 0..size {
            let raw_format =
                unsafe { ffi::webrtc_SdpVideoFormat_vector_get_const(raw_vec.as_ptr(), i) };
            let raw_format =
                expect_non_null_const(raw_format, "webrtc_SdpVideoFormat_vector_get_const");
            let format_ref = SdpVideoFormatRef::from_raw(raw_format);
            formats.push(format_ref.to_owned());
        }
        unsafe { ffi::webrtc_SdpVideoFormat_vector_delete(raw_vec.as_ptr()) };
        formats
    }
}

impl Drop for VideoEncoderFactory {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoEncoderFactory_unique_delete(self.raw_unique.as_ptr()) };
    }
}
